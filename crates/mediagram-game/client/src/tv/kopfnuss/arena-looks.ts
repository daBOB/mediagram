// What a power play looks like on the character it hit, on the TV: a block of ice, ropes, flames, slime or
// a cone of light in the dark. Each look is a few plain shapes around a figure 1.9 high, drawn unlit like the
// baked stages, and moved a little each frame so it lives.

import * as THREE from "three";
import type { PowerPlay } from "../../protocol/PowerPlay";

/** The colour a power play flies in and glows in. */
export const PLAY_COLOR: Record<PowerPlay, string> = {
  eiszeit: "#9fdcff",
  verschnuert: "#d2a86a",
  lauffeuer: "#ff7a1a",
  glibber: "#63d822",
  lichtkegel: "#ffe58a",
};

const flat = (color: string, opacity = 1, glow = false) =>
  new THREE.MeshBasicMaterial({
    color, transparent: opacity < 1 || glow, opacity, depthWrite: opacity >= 1 && !glow,
    blending: glow ? THREE.AdditiveBlending : THREE.NormalBlending, side: THREE.DoubleSide, toneMapped: false,
  });
const part = (geometry: THREE.BufferGeometry, material: THREE.Material, x = 0, y = 0, z = 0) => {
  const mesh = new THREE.Mesh(geometry, material);
  mesh.position.set(x, y, z);
  return mesh;
};

const BUILD: Record<PowerPlay, (g: THREE.Group) => void> = {
  // frozen into a block: clear ice, bright edges, a few frost streaks on its face
  eiszeit: (g) => {
    const block = new THREE.BoxGeometry(1.55, 2.35, 1.35);
    g.add(part(block, flat("#bfeaff", 0.38), 0, 1.17));
    const edges = new THREE.LineSegments(new THREE.EdgesGeometry(block), new THREE.LineBasicMaterial({ color: "#ffffff", transparent: true, opacity: 0.9 }));
    edges.position.y = 1.17;
    g.add(edges);
    for (const [x, y, turn] of [[-0.35, 1.7, 0.5], [0.3, 1.0, -0.4], [-0.1, 0.5, 0.9]] as const) {
      const streak = part(new THREE.PlaneGeometry(0.55, 0.07), flat("#ffffff", 0.75), x, y, 0.69);
      streak.rotation.z = turn;
      g.add(streak);
    }
  },
  // wound in rope from the knees to the shoulders, with a knot in front
  verschnuert: (g) => {
    [0.55, 0.9, 1.25, 1.55].forEach((y, i) => {
      const coil = part(new THREE.TorusGeometry(0.52 - i * 0.015, 0.045, 8, 32), flat(i % 2 ? "#b98a4c" : "#d9b47a"), 0, y);
      coil.rotation.set(Math.PI / 2 + (i % 2 ? 0.22 : -0.2), 0, i * 0.7);
      g.add(coil);
    });
    g.add(part(new THREE.SphereGeometry(0.11, 10, 8), flat("#a0743c"), 0.05, 1.08, 0.52));
  },
  // standing in flames: a ring of tongues at the feet, the inner ones yellow
  lauffeuer: (g) => {
    for (let i = 0; i < 9; i++) {
      const turn = (i / 9) * Math.PI * 2;
      const tongue = part(new THREE.ConeGeometry(i % 2 ? 0.13 : 0.2, i % 2 ? 0.7 : 1.05, 7), flat(i % 2 ? "#ffd23f" : "#ff6a14", 0.88), Math.cos(turn) * 0.58, 0.47, Math.sin(turn) * 0.58);
      tongue.userData.flame = i;
      g.add(tongue);
    }
  },
  // slime poured over the head: a cap, drips running down, a puddle at the feet
  glibber: (g) => {
    const slime = flat("#63d822", 0.86);
    const cap = part(new THREE.SphereGeometry(0.5, 18, 12, 0, Math.PI * 2, 0, Math.PI / 2), slime, 0, 1.72);
    cap.scale.set(1, 0.6, 1);
    g.add(cap);
    [[-0.42, 0.2], [0.4, 0.28], [0.1, 0.46], [-0.2, 0.44], [0.45, -0.1]].forEach(([x, z], i) => {
      const drip = part(new THREE.SphereGeometry(0.09, 10, 8), slime, x, 1.35, z);
      drip.scale.y = 2.4;
      drip.userData.drip = i;
      g.add(drip);
    });
    const puddle = part(new THREE.CircleGeometry(0.8, 24), flat("#4fbb17", 0.8), 0, 0.03);
    puddle.rotation.x = -Math.PI / 2;
    g.add(puddle);
  },
  // in the dark, with one cone of light from above
  lichtkegel: (g) => {
    g.add(part(new THREE.CylinderGeometry(0.8, 0.8, 2.5, 24, 1, true), flat("#05060f", 0.66), 0, 1.25));
    const beam = part(new THREE.ConeGeometry(0.55, 3.4, 24, 1, true), flat("#ffe58a", 0.34, true), 0, 1.75);
    beam.userData.beam = true;
    g.add(beam);
    const pool = part(new THREE.CircleGeometry(0.55, 24), flat("#ffe58a", 0.5, true), 0, 0.04);
    pool.rotation.x = -Math.PI / 2;
    g.add(pool);
  },
};

/** The look of `play`, to hang on a character's holder. */
export function lookOf(play: PowerPlay): THREE.Group {
  const group = new THREE.Group();
  group.name = `look:${play}`;
  BUILD[play]?.(group); // a power play this page does not know yet shows nothing, and the stage plays on
  return group;
}

/** Moves a look on to `seconds`: flames flicker, slime drips, the light sways. */
export function liveLook(group: THREE.Group, seconds: number) {
  for (const o of group.children) {
    const { flame, drip, beam } = o.userData as { flame?: number; drip?: number; beam?: boolean };
    if (flame !== undefined) {
      o.scale.y = 0.75 + 0.45 * Math.abs(Math.sin(seconds * 9 + flame * 1.7));
      o.position.y = 0.47 * o.scale.y;
    }
    if (drip !== undefined) o.position.y = 1.4 - ((seconds * 0.35 + drip * 0.23) % 1) * 0.75;
    if (beam) o.rotation.z = Math.sin(seconds * 1.3) * 0.05;
  }
}

/** Frees a look's shapes. */
export function dropLook(group: THREE.Group) {
  group.removeFromParent();
  group.traverse((o) => {
    const mesh = o as THREE.Mesh;
    if (!mesh.geometry) return;
    mesh.geometry.dispose();
    (mesh.material as THREE.Material).dispose();
  });
}
