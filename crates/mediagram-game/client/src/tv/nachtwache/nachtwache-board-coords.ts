// Exact 1:1 3D stone coordinates matching `board.rs` and `tools/nachtwache-board/board_data.py`
// Converted from Blender Z-up (`bx, by, bz`) into Three.js Y-up (`x = bx, y = bz, z = -by`).

import type { NachtwacheRealm } from "../../protocol/NachtwacheRealm";

export interface StoneCoord {
  id: number;
  x: number;
  y: number;
  z: number;
}

export const BOARD_RADIUS = 10.0;

export const REALM_INDEX: Record<NachtwacheRealm, number> = {
  purple: 0,
  orange: 1,
  blue: 2,
  yellow: 3,
  red: 4,
  green: 5,
};

export const REALM_HEX: Record<NachtwacheRealm, string> = {
  purple: "#8b5cf6",
  orange: "#f97316",
  blue: "#3b82f6",
  yellow: "#eab308",
  red: "#ef4444",
  green: "#22c55e",
};

export const REALM_HEX_BY_INDEX = ["#8b5cf6", "#f97316", "#3b82f6", "#eab308", "#ef4444", "#22c55e"] as const;

export const REALM_NAMES_SHORT = ["Violett", "Orange", "Blau", "Gelb", "Rot", "Grün"] as const;

const deg = (d: number) => (d * Math.PI) / 180;

/** Computes the exact 3D top-surface position of every stone `0..85` in Three.js Y-up space. */
export function buildStoneCoords(): StoneCoord[] {
  const out: StoneCoord[] = [];
  const outerR = 0.875 * BOARD_RADIUS;

  // 1. Outer Ring (0..49)
  let id = 0;
  for (let s = 0; s < 6; s++) {
    if (s === 5) {
      const ang = deg(180);
      out.push({ id: id++, x: outerR * Math.cos(ang), y: 0.62, z: outerR * Math.sin(ang) });
    }
    const startDeg = -120 + s * 60;
    const [a0, a1] =
      s === 4 ? [startDeg + 3.5, startDeg + 53.5] : s === 5 ? [startDeg + 6.5, startDeg + 56.5] : [startDeg + 3.75, startDeg + 56.25];
    for (let k = 0; k < 8; k++) {
      const ang = deg(a0 + (k / 7) * (a1 - a0));
      out.push({ id: id++, x: outerR * Math.cos(ang), y: 0.58, z: outerR * Math.sin(ang) });
    }
  }

  // 2. Inner Spokes (49..67)
  const spokeRadii = [0.72 * BOARD_RADIUS, 0.6 * BOARD_RADIUS, 0.48 * BOARD_RADIUS];
  for (let sp = 0; sp < 6; sp++) {
    const ang = deg(-120 + sp * 60);
    for (let st = 0; st < 3; st++) {
      const r = spokeRadii[st];
      out.push({ id: id++, x: r * Math.cos(ang), y: 0.54, z: r * Math.sin(ang) });
    }
  }

  // 3. Inner Ring (67..85)
  const innerR = 0.355 * BOARD_RADIUS;
  for (let i = 0; i < 18; i++) {
    const ang = deg(-120 + i * (360 / 18));
    out.push({ id: id++, x: innerR * Math.cos(ang), y: 0.55, z: innerR * Math.sin(ang) });
  }

  // 4. Gate Threshold (85)
  const gateR = 0.235 * BOARD_RADIUS;
  const gateAng = deg(-90);
  out.push({ id: id++, x: gateR * Math.cos(gateAng), y: 0.62, z: gateR * Math.sin(gateAng) });

  return out;
}
