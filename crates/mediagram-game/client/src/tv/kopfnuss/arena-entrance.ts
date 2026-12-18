// The walk-in after the intro film, on the show staircase: each player in turn steps out of the portal at the top,
// runs down to the foot and onto their ring, and cheers there; the portal flares in their colour as they appear.
// The host times the beats (KopfnussStage "intro"); this only says where a player is at a given moment.

import * as THREE from "three";

export type Vec3 = readonly [number, number, number];
/** A player's walk-in, on the host's clock: the first of `order` comes at `walkFrom`, each next `walkMs` later. */
export type Entrance = { order: number[]; walkFrom: number; walkMs: number; now: () => number };
export type Walking = { at: Vec3; phase: "portal" | "run" | "ring"; heading: number };

/** How long a player stands in the portal's light before running, and when they reach their ring (s). */
export const PORTAL_S = 0.5;
export const RING_S = 3.4;

/** Seconds into player `id`'s beat; null for one who is not walking in tonight. Negative before their turn. */
export function beatOf(entrance: Entrance, id: number, now: number): number | null {
  const index = entrance.order.indexOf(id);
  return index < 0 ? null : (now - entrance.walkFrom - index * entrance.walkMs) / 1000;
}

/** Where a player is `t` seconds into their beat along `path` (the portal, the top step, the foot, their ring),
 *  at one speed from leaving the portal to reaching the ring; null before the beat. `heading` is the way they
 *  run, as a turn about the vertical axis. */
export function walkAt(path: readonly Vec3[], t: number): Walking | null {
  if (t < 0) return null;
  if (t < PORTAL_S) return { at: path[0], phase: "portal", heading: 0 };
  const legs = path.slice(1).map((to, i) => Math.hypot(to[0] - path[i][0], to[1] - path[i][1], to[2] - path[i][2]));
  const total = legs.reduce((a, b) => a + b, 0);
  let left = (Math.min(t, RING_S) - PORTAL_S) / (RING_S - PORTAL_S) * total;
  for (let i = 0; i < legs.length; i++) {
    const [a, b] = [path[i], path[i + 1]];
    if (left <= legs[i] && t < RING_S) {
      const k = legs[i] ? left / legs[i] : 1;
      const at: Vec3 = [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k];
      return { at, phase: "run", heading: Math.atan2(b[0] - a[0], b[2] - a[2]) };
    }
    left -= legs[i];
  }
  return { at: path[path.length - 1], phase: "ring", heading: 0 };
}

/** The portal's light turning the colour of whoever is stepping out of it; out of sight elsewhere. The portal is
 *  white already, so the colour is laid over it, not added to it. */
export function portalGlow(scene: THREE.Scene) {
  const material = new THREE.MeshBasicMaterial({ transparent: true, depthWrite: false, toneMapped: false, opacity: 0 });
  const glow = new THREE.Mesh(new THREE.PlaneGeometry(3.2, 4.4), material); // the opening, inside its frame
  glow.visible = false;
  scene.add(glow);
  const at = new THREE.Vector3();

  /** `portal` is the world's portal threshold, or null in any other world; `colors` the players' by id. */
  const update = (portal: THREE.Object3D | null, entrance: Entrance | null, colors: Map<number, string>) => {
    glow.visible = false;
    if (!portal || !entrance) return;
    const now = entrance.now();
    for (const id of entrance.order) {
      const t = beatOf(entrance, id, now)!;
      if (t < 0 || t > 1.4) continue;
      // just before the portal's own light, inside its frame and behind whoever stands in it
      portal.getWorldPosition(at);
      glow.position.set(at.x, at.y + 2.2, at.z - 0.45);
      material.color.set(colors.get(id) ?? "#ffffff");
      material.opacity = 0.85 * (t < 0.15 ? t / 0.15 : Math.max(0, 1 - (t - 0.15) / 1.25));
      glow.visible = true;
    }
  };

  const dispose = () => {
    glow.removeFromParent();
    glow.geometry.dispose();
    material.dispose();
  };
  return { update, dispose };
}
