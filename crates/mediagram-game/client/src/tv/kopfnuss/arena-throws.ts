// A vote's power plays on the TV: each one flies in a bow from the player who threw it to the player it was
// thrown at, in step with its sound, and from the moment it lands that character wears its look.

import * as THREE from "three";
import type { PowerHit } from "../../protocol/PowerHit";
import type { PowerPlay } from "../../protocol/PowerPlay";
import { PLAY_COLOR } from "./arena-looks";
import type { ArenaView } from "./arena-view";
import { FIRST_HIT_MS, HIT_STEP_MS } from "./kopfnuss-sound-cues";

/** How long one power play is in the air. */
export const FLIGHT_MS = 380;
type Point = readonly [number, number, number];

/** How far throw `index` has flown `ms` after the vote's result came up: null before it leaves, 1 once landed. */
export function flightOf(index: number, ms: number): number | null {
  const gone = ms - FIRST_HIT_MS - index * HIT_STEP_MS;
  return gone < 0 ? null : Math.min(1, gone / FLIGHT_MS);
}

/** Where a throw is at `t` of its way: a bow that rises well over both heads. */
export function arcPoint(from: Point, to: Point, t: number): [number, number, number] {
  const lift = 1.6 + 0.12 * Math.hypot(to[0] - from[0], to[2] - from[2]);
  return [from[0] + (to[0] - from[0]) * t, from[1] + (to[1] - from[1]) * t + lift * 4 * t * (1 - t), from[2] + (to[2] - from[2]) * t];
}

/** Who wears which power plays `ms` after the result came up: every one that has landed, each kind once. */
export function wornAt(hits: PowerHit[], ms: number): Map<number, PowerPlay[]> {
  const worn = new Map<number, PowerPlay[]>();
  hits.forEach((hit, i) => {
    if (flightOf(i, ms) !== 1) return;
    const plays = worn.get(hit.to) ?? [];
    if (!plays.includes(hit.play)) worn.set(hit.to, [...plays, hit.play]);
  });
  return worn;
}

const TAIL = 7;

/** The throws in flight. `fly` draws them for this frame and returns who wears what right now. */
export function throwsLayer(scene: THREE.Scene) {
  const group = new THREE.Group();
  scene.add(group);
  const ball = new THREE.SphereGeometry(0.24, 14, 10);
  // one ball and its fading tail per throw in the air; a table of eight never has more than a few at once
  const shots: THREE.Mesh[][] = [];
  let key = -1;
  let since = 0;

  const shot = (index: number) => {
    while (shots.length <= index) {
      const tail = Array.from({ length: TAIL }, (_, k) => {
        const mesh = new THREE.Mesh(ball, new THREE.MeshBasicMaterial({ transparent: true, opacity: 1 - k / TAIL, depthWrite: false, blending: k ? THREE.AdditiveBlending : THREE.NormalBlending, toneMapped: false }));
        mesh.scale.setScalar(1 - k * 0.1);
        group.add(mesh);
        return mesh;
      });
      shots.push(tail);
    }
    return shots[index];
  };

  const fly = (view: ArenaView, headOf: (id: number) => Point | null, seconds: number): Map<number, PowerPlay[]> => {
    for (const tail of shots) for (const mesh of tail) mesh.visible = false;
    const throws = view.throws;
    if (!throws) {
      key = -1;
      return view.under;
    }
    if (throws.key !== key) {
      key = throws.key;
      since = seconds;
    }
    const ms = (seconds - since) * 1000;
    throws.hits.forEach((hit, i) => {
      const t = flightOf(i, ms);
      const [from, to] = [headOf(hit.from), headOf(hit.to)];
      if (t === null || t === 1 || !from || !to) return;
      shot(i).forEach((mesh, k) => {
        const at = Math.max(0, t - k * 0.045);
        mesh.visible = true;
        mesh.position.set(...arcPoint(from, to, at));
        (mesh.material as THREE.MeshBasicMaterial).color.set(PLAY_COLOR[hit.play]);
      });
    });
    return wornAt(throws.hits, ms);
  };

  const dispose = () => {
    group.removeFromParent();
    ball.dispose();
    for (const tail of shots) for (const mesh of tail) (mesh.material as THREE.Material).dispose();
  };
  return { fly, dispose };
}
