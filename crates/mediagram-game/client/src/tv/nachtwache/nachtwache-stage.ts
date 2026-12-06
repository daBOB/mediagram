// Three.js 3D TV stage for Nachtwache:
// - Loads both Cycles-baked WebP unlit GLBs (`board-teen.glb` & `board-adult.glb`)
// - Toggles `black_key_prop` dynamically when claimed
// - Animates Der Nachtwächter's progressive 4-stage portrait rising out of the central Gate portal
// - Draws 2–6 upright character medallion pawns hopping smoothly across the 86 exact stones
// - Renders glowing stone highlights & 1–2 tumbling 3D dice

import * as THREE from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import type { NachtwacheEdition } from "../../protocol/NachtwacheEdition";
import type { NachtwacheScene } from "../../protocol/NachtwacheScene";
import { BOARD_SOUNDS } from "../table/board-sounds";
import { disposeScene, startStage, type Live, type StageHandle } from "../table/stage-host";
import { buildStoneCoords, REALM_HEX, REALM_INDEX } from "./nachtwache-board-coords";
import { NachtwacheAmbience } from "./nachtwache-ambience";
import { NachtwacheHud } from "./nachtwache-hud";

const DIR = "/nachtwache/";

interface NachtwacheAssets {
  teenBoard: THREE.Group;
  adultBoard: THREE.Group;
  charTex: Record<NachtwacheEdition, (THREE.Texture | null)[]>;
  hostTex: { teen: THREE.Texture | null; adult: (THREE.Texture | null)[] };
}

function loadTex(loader: THREE.TextureLoader, url: string): Promise<THREE.Texture | null> {
  return new Promise((ok) => {
    loader.load(
      url,
      (t) => {
        t.colorSpace = THREE.SRGBColorSpace;
        ok(t);
      },
      undefined,
      () => ok(null),
    );
  });
}

async function loadAssets(): Promise<NachtwacheAssets> {
  const gltf = new GLTFLoader();
  const tex = new THREE.TextureLoader();

  const [teenG, adultG, teenChars, adultChars, hostTeen, ...hostAdult] = await Promise.all([
    gltf.loadAsync(`${DIR}board-teen.glb`),
    gltf.loadAsync(`${DIR}board-adult.glb`),
    Promise.all([0, 1, 2, 3, 4, 5].map((i) => loadTex(tex, `${DIR}char-teen-${i}.webp`))),
    Promise.all([0, 1, 2, 3, 4, 5].map((i) => loadTex(tex, `${DIR}char-adult-${i}.webp`))),
    loadTex(tex, `${DIR}host-teen-1.webp`),
    loadTex(tex, `${DIR}host-adult-1.webp`),
    loadTex(tex, `${DIR}host-adult-2.webp`),
    loadTex(tex, `${DIR}host-adult-3.webp`),
    loadTex(tex, `${DIR}host-adult-4.webp`),
  ]);

  return {
    teenBoard: teenG.scene,
    adultBoard: adultG.scene,
    charTex: { teen: teenChars, adult: adultChars },
    hostTex: { teen: hostTeen, adult: hostAdult },
  };
}

interface PawnRig {
  group: THREE.Group;
  baseMat: THREE.MeshBasicMaterial;
  faceMat: THREE.MeshBasicMaterial;
  auraMesh: THREE.Mesh;
  bhMesh: THREE.Mesh;
}

function makePawn(realmHex: string, tex: THREE.Texture | null): PawnRig {
  const group = new THREE.Group();

  // Dark carved plinth + realm color ring
  const plinth = new THREE.Mesh(
    new THREE.CylinderGeometry(0.42, 0.48, 0.18, 16),
    new THREE.MeshBasicMaterial({ color: 0x16141e }),
  );
  plinth.position.y = 0.09;
  group.add(plinth);

  const baseMat = new THREE.MeshBasicMaterial({ color: realmHex });
  const ring = new THREE.Mesh(new THREE.TorusGeometry(0.44, 0.055, 8, 24), baseMat);
  ring.rotation.x = Math.PI / 2;
  ring.position.y = 0.17;
  group.add(ring);

  // Upright circular character medallion facing the TV camera
  const faceMat = new THREE.MeshBasicMaterial({
    map: tex,
    color: tex ? 0xffffff : realmHex,
    side: THREE.DoubleSide,
  });
  const face = new THREE.Mesh(new THREE.CircleGeometry(0.54, 24), faceMat);
  face.position.y = 0.84;
  group.add(face);

  const frame = new THREE.Mesh(new THREE.TorusGeometry(0.56, 0.055, 8, 24), baseMat);
  frame.position.y = 0.84;
  group.add(frame);

  // Pulsing active-turn ground halo
  const auraMesh = new THREE.Mesh(
    new THREE.RingGeometry(0.52, 0.72, 24),
    new THREE.MeshBasicMaterial({ color: 0xfde047, side: THREE.DoubleSide, transparent: true, opacity: 0.85 }),
  );
  auraMesh.rotation.x = -Math.PI / 2;
  auraMesh.position.y = 0.05;
  auraMesh.visible = false;
  group.add(auraMesh);

  // Black Hole cage ring indicator
  const bhMesh = new THREE.Mesh(
    new THREE.TorusGeometry(0.58, 0.06, 8, 20),
    new THREE.MeshBasicMaterial({ color: 0xdc2626 }),
  );
  bhMesh.rotation.x = Math.PI / 2;
  bhMesh.position.y = 0.65;
  bhMesh.visible = false;
  group.add(bhMesh);

  return { group, baseMat, faceMat, auraMesh, bhMesh };
}

function makeDieMesh(): THREE.Mesh {
  const faces = [1, 2, 3, 4, 5, 6].map((n) => {
    const c = document.createElement("canvas");
    c.width = 128;
    c.height = 128;
    const ctx = c.getContext("2d")!;
    ctx.fillStyle = "#18141f";
    ctx.fillRect(0, 0, 128, 128);
    ctx.strokeStyle = "#f59e0b";
    ctx.lineWidth = 8;
    ctx.strokeRect(6, 6, 116, 116);
    ctx.fillStyle = "#fef3c7";
    const pips: Record<number, [number, number][]> = {
      1: [[64, 64]],
      2: [[36, 36], [92, 92]],
      3: [[36, 36], [64, 64], [92, 92]],
      4: [[36, 36], [92, 36], [36, 92], [92, 92]],
      5: [[36, 36], [92, 36], [64, 64], [36, 92], [92, 92]],
      6: [[36, 32], [92, 32], [36, 64], [92, 64], [36, 96], [92, 96]],
    };
    for (const [px, py] of pips[n]) {
      ctx.beginPath();
      ctx.arc(px, py, 11, 0, Math.PI * 2);
      ctx.fill();
    }
    const t = new THREE.CanvasTexture(c);
    t.colorSpace = THREE.SRGBColorSpace;
    return new THREE.MeshBasicMaterial({ map: t });
  });
  return new THREE.Mesh(new THREE.BoxGeometry(0.95, 0.95, 0.95), faces);
}

const DIE_ROT: Record<number, [number, number, number]> = {
  1: [0, 0, Math.PI / 2],
  2: [0, 0, -Math.PI / 2],
  3: [0, 0, 0],
  4: [Math.PI, 0, 0],
  5: [-Math.PI / 2, 0, 0],
  6: [Math.PI / 2, 0, 0],
};

export function startNachtwache(
  container: HTMLElement,
  live: Live<NachtwacheScene>,
  now: () => number,
): Promise<StageHandle> {
  return startStage(container, live, now, {
    name: "nachtwache",
    canvasClass: "tv-race-canvas",
    sounds: BOARD_SOUNDS,
    music: [], // replace cozy puzzle music with Nachtwache's own dark horror ambience!
    fontWeights: ["600", "700", "800"],
    figures: false,
    uploadTextures: true,
    load: () => loadAssets(),
    build({ renderer, scene: first, assets }) {
      const scene = new THREE.Scene();
      const stones = buildStoneCoords();

      // Match exact Blender overview camera (`(0, -19.2, 20.6)` Z-up -> `(0, 20.6, 19.2)` Y-up, fov=38°)
      const camera = new THREE.PerspectiveCamera(38, 16 / 9, 0.5, 160);
      camera.position.set(0, 20.6, 19.2);
      camera.lookAt(0, 0.2, 0.2);

      // Mount both baked boards and swap visibility instantly on edition change
      scene.add(assets.teenBoard);
      scene.add(assets.adultBoard);
      const teenKeyProp = assets.teenBoard.getObjectByName("black_key_prop") ?? null;
      const adultKeyProp = assets.adultBoard.getObjectByName("black_key_prop") ?? null;

      // Central Gate Host Portal hologram rising from (0, 0) when Der Nachtwächter appears!
      const hostGroup = new THREE.Group();
      const hostFaceMat = new THREE.MeshBasicMaterial({
        map: assets.hostTex.teen,
        transparent: true,
        opacity: 0.96,
        side: THREE.DoubleSide,
      });
      const hostDisc = new THREE.Mesh(new THREE.CircleGeometry(2.15, 36), hostFaceMat);
      hostDisc.position.set(0, 2.7, 0);
      hostGroup.add(hostDisc);
      const hostRingMat = new THREE.MeshBasicMaterial({ color: 0xa78bfa, side: THREE.DoubleSide });
      const hostRing = new THREE.Mesh(new THREE.TorusGeometry(2.22, 0.1, 10, 36), hostRingMat);
      hostRing.position.set(0, 2.7, 0);
      hostGroup.add(hostRing);
      hostGroup.visible = false;
      scene.add(hostGroup);

      // Highlight rings for legal move / Fly targets (pool of 12 reusable meshes)
      const hlMat = new THREE.MeshBasicMaterial({ color: 0xfef08a, side: THREE.DoubleSide, transparent: true, opacity: 0.9 });
      const highlights: THREE.Mesh[] = Array.from({ length: 12 }, () => {
        const m = new THREE.Mesh(new THREE.RingGeometry(0.45, 0.68, 24), hlMat);
        m.rotation.x = -Math.PI / 2;
        m.visible = false;
        scene.add(m);
        return m;
      });

      // 2 tumbling 3D dice sitting cleanly on the dark tabletop beside the bottom-right rim
      const diceMeshes = [makeDieMesh(), makeDieMesh()];
      diceMeshes[0].position.set(10.8, 0.6, 7.6);
      diceMeshes[1].position.set(12.2, 0.6, 8.2);
      diceMeshes.forEach((d) => {
        d.visible = false;
        scene.add(d);
      });

      // Player pawns keyed by seat index
      const pawns = new Map<number, PawnRig>();
      const ensurePawns = (sc: NachtwacheScene) => {
        for (const s of sc.seats) {
          let rig = pawns.get(s.seat);
          const rIdx = REALM_INDEX[s.realm];
          const tex = assets.charTex[sc.edition][rIdx] ?? null;
          if (!rig) {
            rig = makePawn(REALM_HEX[s.realm], tex);
            scene.add(rig.group);
            pawns.set(s.seat, rig);
          } else if (rig.faceMat.map !== tex) {
            rig.faceMat.map = tex;
            rig.faceMat.needsUpdate = true;
          }
        }
      };
      ensurePawns(first);

      const hud = new NachtwacheHud(renderer);
      const ambience = new NachtwacheAmbience();
      let lastRollAt = 0;
      let lastHostLine = "";
      let lastBannerAt = 0;

      return {
        scene,
        camera,
        reveal(on) {
          hostGroup.visible = on;
          diceMeshes.forEach((d) => (d.visible = on));
          if (!on) hud.compile();
        },
        layout() {
          const { scene: sc, players } = live();
          hud.update(sc, players);
        },
        move(ms, host) {
          const t = ms / 1000;
          const { scene: sc } = live();
          ensurePawns(sc);

          const adult = sc.edition === "adult";
          ambience.setMood(sc.edition, sc.host_phase, sc.remaining_secs);
          scene.background = new THREE.Color(adult ? 0x0b0508 : 0x0b0d18);
          assets.teenBoard.visible = !adult;
          assets.adultBoard.visible = adult;
          if (teenKeyProp) teenKeyProp.visible = sc.black_key_on_board;
          if (adultKeyProp) adultKeyProp.visible = sc.black_key_on_board;

          // Subtle living-room breathing sway on the camera
          camera.position.set(Math.sin(t * 0.22) * 0.35, 20.6, 19.2 + Math.cos(t * 0.18) * 0.25);
          camera.lookAt(0, 0.2, 0.2);

          // Update pawns with smooth hop interpolation & co-occupancy fanning
          const tileOccupancy = new Map<number, number[]>();
          for (const s of sc.seats) {
            const list = tileOccupancy.get(s.tile) ?? [];
            list.push(s.seat);
            tileOccupancy.set(s.tile, list);
          }
          for (const s of sc.seats) {
            const rig = pawns.get(s.seat)!;
            const fromC = stones[s.prev_tile] ?? stones[0];
            const toC = stones[s.tile] ?? stones[0];
            const occ = tileOccupancy.get(s.tile) ?? [s.seat];
            const slotIdx = occ.indexOf(s.seat);
            const fanAngle = (slotIdx / Math.max(1, occ.length)) * Math.PI * 2;
            const fanR = occ.length > 1 ? 0.34 : 0;

            const prog = Math.min(1, Math.max(0, (host - s.moved_at) / 650));
            const ease = prog < 1 ? 1 - (1 - prog) ** 3 : 1;
            const arc = prog < 1 ? Math.sin(prog * Math.PI) * 1.1 : 0;

            const tx = toC.x + Math.cos(fanAngle) * fanR;
            const tz = toC.z + Math.sin(fanAngle) * fanR;
            rig.group.position.set(
              fromC.x + (tx - fromC.x) * ease,
              fromC.y + (toC.y - fromC.y) * ease + arc,
              fromC.z + (tz - fromC.z) * ease,
            );
            rig.group.lookAt(camera.position.x, rig.group.position.y, camera.position.z);

            const isActive = s.player === sc.active_player && sc.stage === "playing";
            rig.auraMesh.visible = isActive;
            if (isActive) {
              const pulse = 1 + 0.14 * Math.sin(t * 5.2);
              rig.auraMesh.scale.set(pulse, pulse, 1);
            }
            rig.bhMesh.visible = s.in_black_hole;
          }

          // Legal destination highlights
          highlights.forEach((m, i) => {
            const tid = sc.highlight_tiles[i];
            if (tid === undefined) {
              m.visible = false;
              return;
            }
            const c = stones[tid];
            m.visible = true;
            m.position.set(c.x, c.y + 0.08, c.z);
            const s = 1 + 0.12 * Math.sin(t * 6 + i);
            m.scale.set(s, s, 1);
          });

          // Host Portal hologram rising dramatically from the center well!
          if (sc.host_event) {
            hostGroup.visible = true;
            const hTex = adult
              ? assets.hostTex.adult[Math.min(3, Math.max(0, sc.host_phase - 1))]
              : assets.hostTex.teen;
            if (hostFaceMat.map !== hTex) {
              hostFaceMat.map = hTex;
              hostFaceMat.needsUpdate = true;
            }
            hostRingMat.color.set(adult ? 0xef4444 : 0xa78bfa);
            hostGroup.position.set(0, Math.sin(t * 2.8) * 0.18, 0);
            hostGroup.lookAt(camera.position.x, hostGroup.position.y + 2.5, camera.position.z);
          } else {
            hostGroup.visible = false;
          }

          // 3D dice tumble & settle
          if (sc.dice) {
            const elapsed = Math.max(0, host - sc.dice.rolled_at);
            const spin = Math.max(0, 1 - elapsed / 750);
            diceMeshes.forEach((dm, idx) => {
              const val = sc.dice!.dice[idx];
              if (!val) {
                dm.visible = false;
                return;
              }
              dm.visible = true;
              const target = DIE_ROT[val] ?? [0, 0, 0];
              dm.rotation.set(
                target[0] + spin * Math.PI * 3.5,
                target[1] + spin * Math.PI * 2.7,
                target[2] + spin * Math.PI * 1.9,
              );
              dm.position.y = 0.6 + Math.sin(spin * Math.PI) * 2.2;
            });
          } else {
            diceMeshes.forEach((d) => (d.visible = false));
          }
        },
        cue(sound, host) {
          const sc = live().scene;
          const cues: { at: number; sound: keyof typeof BOARD_SOUNDS }[] = [];
          let key = "";
          if (sc.dice && sc.dice.rolled_at > lastRollAt) {
            lastRollAt = sc.dice.rolled_at;
            key += `roll:${sc.dice.rolled_at}`;
            cues.push({ at: host, sound: "die" });
          }
          const hLine = sc.host_event?.line ?? "";
          if (hLine && hLine !== lastHostLine) {
            lastHostLine = hLine;
            key += `host:${hLine.slice(0, 16)}`;
            cues.push({ at: host, sound: "thunk" });
            ambience.playHostSting();
          }
          if (sc.banner && sc.banner.shown_at > lastBannerAt) {
            lastBannerAt = sc.banner.shown_at;
            ambience.playSpookyChime();
          }
          if (cues.length > 0) sound.tick({ key, cues }, sc.stage === "final", host);
        },
        paint() {
          const { scene: sc, players } = live();
          hud.update(sc, players);
        },
        overlay() {
          hud.render();
        },
        dispose() {
          ambience.dispose();
          hud.dispose();
          disposeScene(scene);
        },
      };
    },
  });
}
