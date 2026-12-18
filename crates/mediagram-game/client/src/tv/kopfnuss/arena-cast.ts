import * as THREE from "three";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import { MeshoptDecoder } from "three/addons/libs/meshopt_decoder.module.js";
import type { PowerPlay } from "../../protocol/PowerPlay";
import { avatarFigureUrl } from "../../ui/Token";
import { Performer, flatFigure, loadAvatar, loadFigure } from "../ceremony/ceremony-avatar";
import type { StudioLook } from "../ceremony/ceremony-studio-look";
import { ktx2Loader } from "../ktx2-loader";
import { standOf } from "./arena-answers";
import { beatOf, walkAt, type Vec3 } from "./arena-entrance";
import { blobShadow, shadowTexture } from "./arena-fx";
import { dropLook, liveLook, lookOf } from "./arena-looks";
import { throwsLayer } from "./arena-throws";
import { besidePlace, hillPlace, rowPlace, spotOf, type ArenaSet, type ArenaView } from "./arena-view";

type CastMember = {
  holder: THREE.Group; performer: Performer | null; avatar: string | null; stage: THREE.Object3D | null;
  /** The power plays this character shows, by kind. */
  looks: Map<PowerPlay, THREE.Group>;
};

/** Frees a subtree's geometry and materials; with `textures` their pictures too, for when nothing will draw them again. */
export function disposeTree(root: THREE.Object3D, textures = false) {
  root.traverse((o) => {
    if ((o as THREE.Sprite).isSprite) {
      const sprite = o as THREE.Sprite;
      sprite.material.map?.dispose();
      sprite.material.dispose();
      return;
    }
    const mesh = o as THREE.Mesh;
    if (!mesh.isMesh) return;
    mesh.geometry.dispose();
    for (const mat of Array.isArray(mesh.material) ? mesh.material : [mesh.material]) {
      if (textures) {
        const pictured = mat as THREE.MeshMatcapMaterial;
        pictured.map?.dispose();
        pictured.normalMap?.dispose();
      }
      mat.dispose();
    }
  });
}

/** The players on stage: loads each one's avatar, keeps the cast in step with the view, and stands every
 *  member on their spot of the set. */
export function arenaCast(scene: THREE.Scene, renderer: THREE.WebGLRenderer, dress: StudioLook["dress"]) {
  const ktx2 = ktx2Loader(renderer);
  const avatars = new GLTFLoader().setKTX2Loader(ktx2).setMeshoptDecoder(MeshoptDecoder);
  const shade = shadowTexture();
  const cast = new Map<number, CastMember>();
  let castKey = "";
  let alive = true;
  const rows = new WeakMap<THREE.Object3D, THREE.Vector3[]>();
  const ways = new WeakMap<THREE.Object3D, Vec3[]>();
  const throws = throwsLayer(scene);

  /** A world's row of places, in seat order, read from it once: they never move. */
  const rowOf = (stage: THREE.Object3D, set: ArenaSet) => {
    let row = rows.get(stage);
    if (!row) {
      row = [];
      for (let spot; (spot = stage.getObjectByName(spotOf(set, row.length, 0))); ) row.push(spot.getWorldPosition(new THREE.Vector3()));
      rows.set(stage, row);
    }
    return row;
  };

  /** The staircase's way in, read from it once: out of the portal, to the top step, down to the foot. */
  const wayOf = (stage: THREE.Object3D): Vec3[] => {
    let way = ways.get(stage);
    if (!way) {
      const at = (name: string) => stage.getObjectByName(name)?.getWorldPosition(new THREE.Vector3()).toArray() as Vec3 | undefined;
      way = ["EntrancePortal", "EntranceTop", "EntranceFoot"].map(at).filter((p): p is Vec3 => p !== undefined);
      ways.set(stage, way);
    }
    return way;
  };

  const drop = (member: CastMember) => {
    for (const look of member.looks.values()) dropLook(look);
    member.performer?.dispose();
    member.holder.removeFromParent();
    disposeTree(member.holder);
  };

  /** Brings the cast in line with who the view shows; the fact shows the winner alone. */
  const sync = async (view: ArenaView) => {
    const desired = view.kind === "fact" ? view.players.filter((p) => p.id === view.winner) : view.players;
    const key = desired.map((p) => `${p.id}:${p.avatar}`).join(",");
    if (key === castKey) return;
    castKey = key;
    for (const [id, member] of cast) {
      if (!desired.some((p) => p.id === id)) {
        drop(member);
        cast.delete(id);
      }
    }
    await Promise.all(desired.map(async (p, i) => {
      const old = cast.get(p.id);
      if (old?.avatar === p.avatar) return;
      if (old) drop(old);
      const holder = new THREE.Group();
      holder.add(blobShadow(shade));
      const member: CastMember = { holder, performer: null, avatar: p.avatar, stage: null, looks: new Map() };
      cast.set(p.id, member);
      scene.add(holder);
      try {
        if (!p.avatar) throw new Error("no avatar");
        const asset = await loadAvatar(avatars, p.avatar, 1.9, dress);
        if (!alive || cast.get(p.id) !== member) {
          disposeTree(asset.holder);
          return;
        }
        holder.add(asset.holder);
        member.performer = new Performer(asset.root, asset.clips, i, 0);
      } catch {
        const map = p.avatar ? await loadFigure(avatarFigureUrl(p.avatar)) : null;
        if (!alive || cast.get(p.id) !== member) return;
        holder.add(flatFigure(map, p.color, 1.9));
      }
    }));
  };

  /** The place right of the last of `count` players in a world's row, where the host stands in a guest round;
   *  one step past the row's end when the row is full. Null in a world without a row. */
  const beside = (set: ArenaSet, stage: THREE.Object3D, count: number): THREE.Vector3 | null => {
    const row = rowOf(stage, set);
    if (row.length < 2) return null;
    const next = besidePlace(count, row.length);
    const last = row[row.length - 1];
    return next < row.length ? row[next].clone() : last.clone().add(last.clone().sub(row[row.length - 2]));
  };

  /** Stands every member on their spot of `stage`, the world `set`, turned to the camera, and moves them on by `dt`. */
  const place = (set: ArenaSet, view: ArenaView, stage: THREE.Object3D, camera: THREE.Camera, dt: number, seconds: number) => {
    // climbers who share a step stand on neighbouring cubes of its row: one cube is 1.2 wide
    const steps = new Map<number, number[]>();
    if (set === "Pyramid") for (const p of view.players) steps.set(p.step, [...(steps.get(p.step) ?? []), p.id]);
    for (const [id, member] of cast) {
      const index = view.players.findIndex((p) => p.id === id);
      const p = view.players[index];
      if (!p) continue;
      // the hill and the winner's place are named outright; everywhere else the players share the world's row
      const alone = set === "Pyramid" || set === "Winner";
      const row = alone ? [] : rowOf(stage, set);
      const at = rowPlace(index, view.players.length, row.length);
      const pos = alone
        ? stage.getObjectByName(spotOf(set, index, p.step))?.getWorldPosition(new THREE.Vector3())
        : row[Math.floor(at)]?.clone().lerp(row[Math.ceil(at)] ?? row[Math.floor(at)], at % 1);
      // on the Hot Seat one figure leaves the row for the place in the spotlight
      if (view.seat === id) pos?.copy(stage.getObjectByName("HotSeatPlace")?.getWorldPosition(new THREE.Vector3()) ?? pos);
      if (!pos) continue; // a world still without its places leaves the player where they stood
      pos.x += hillPlace((steps.get(p.step) ?? [id]).indexOf(id), p.step) * 1.2;
      // in the quiz studio a resolved question calls everyone onto the field of their answer
      const field = set === "Quiz" ? standOf(view, id) : null;
      if (field) pos.set(field[0], pos.y, field[1]);
      // after the intro film each walks in on their beat: nowhere before it, then out of the portal to their ring
      const way = view.entrance && set === "Entrance" ? wayOf(stage) : [];
      if (view.entrance && way.length === 3) {
        const walk = walkAt([...way, pos.toArray() as Vec3], beatOf(view.entrance, id, view.entrance.now()) ?? -1);
        member.holder.visible = walk !== null;
        if (!walk) continue;
        member.holder.position.set(...walk.at);
        member.stage = stage;
        const facing = Math.atan2(camera.position.x - walk.at[0], camera.position.z - walk.at[2]);
        member.holder.rotation.y = walk.phase === "run" ? walk.heading : facing;
        if (walk.phase === "run") member.performer?.perform("Run_03", true);
        if (walk.phase === "ring") member.performer?.perform("Cheer_With_One_Hand_Up", false);
        member.performer?.update(dt, seconds);
        continue;
      }
      member.holder.visible = true;
      member.performer?.rest();
      const here = member.holder.position;
      if (member.stage !== stage || dt === 0) {
        here.copy(pos); // a new world, or a viewer who asked for stillness: no travelling
        member.stage = stage;
      } else {
        // a walk within the world is a hop: up while the way is long, down as it ends
        const gap = Math.hypot(pos.x - here.x, pos.z - here.z);
        here.x += (pos.x - here.x) * (1 - Math.exp(-dt * 5));
        here.z += (pos.z - here.z) * (1 - Math.exp(-dt * 5));
        here.y = pos.y + Math.min(0.7, gap * 0.3);
      }
      member.holder.rotation.y = Math.atan2(camera.position.x - here.x, camera.position.z - here.z);
      member.performer?.update(dt, seconds);
    }
    // power plays fly from head to head; whoever one has hit, or answers under one, shows it
    const headOf = (id: number) => {
      const at = cast.get(id)?.holder.position;
      return at ? ([at.x, at.y + 1.75, at.z] as const) : null;
    };
    const worn = throws.fly(view, headOf, seconds);
    for (const [id, member] of cast) {
      const plays = worn.get(id) ?? [];
      for (const [play, look] of member.looks) {
        if (plays.includes(play)) continue;
        dropLook(look);
        member.looks.delete(play);
      }
      for (const play of plays) {
        if (!member.looks.has(play)) {
          const look = lookOf(play);
          member.holder.add(look);
          member.looks.set(play, look);
        }
        liveLook(member.looks.get(play)!, dt === 0 ? 0 : seconds);
      }
    }
  };

  /** Frees the cast and everything it put on the GPU. */
  const dispose = () => {
    alive = false;
    for (const member of cast.values()) {
      member.performer?.dispose();
      disposeTree(member.holder, true);
    }
    throws.dispose();
    shade.dispose();
    ktx2.dispose();
  };

  return { sync, place, beside, dispose };
}
