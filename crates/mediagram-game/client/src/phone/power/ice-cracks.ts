// How Eiszeit's ice cracks and breaks: jagged rays from every tap, and the pieces a layer flies apart into.
// Both come from a seed, so a redraw draws the same cracks and the same pieces.

import type { Rect } from "./power-rules";

export type Point = [number, number];
/** One flying piece: its corners, its middle, how fast it flies from the last tap and how it spins. */
export type Piece = { tri: [Point, Point, Point]; cx: number; cy: number; speed: number; spin: number };

export function rng(seed: number) {
  return () => {
    seed = (seed + 0x6d2b79f5) | 0;
    let t = Math.imul(seed ^ (seed >>> 15), seed | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/** The cracks tap number `tap` (0 first) leaves from where it hit: three or four jagged rays with side cracks,
 *  longer as the ice weakens. `s` scales them with the key. */
export function cracksFor(seed: number, tap: number, at: Point, s: number): Point[][] {
  const r = rng(seed * 131 + tap * 17 + 1);
  const cracks: Point[][] = [];
  const ray = (x: number, y: number, ang: number, len: number) => {
    const pts: Point[] = [[x, y]];
    for (let run = 0; run < len; ) {
      const step = (6 + r() * 7) * s;
      ang += (r() - 0.5) * 0.9;
      x += Math.cos(ang) * step;
      y += Math.sin(ang) * step;
      run += step;
      pts.push([x, y]);
      if (len > 26 * s && r() < 0.22) ray(x, y, ang + (r() < 0.5 ? 0.8 : -0.8), len * 0.4);
    }
    cracks.push(pts);
  };
  const rays = 3 + (tap > 3 ? 1 : 0);
  const turn = r() * 6.28;
  for (let k = 0; k < rays; k++) ray(at[0], at[1], turn + (k + r() * 0.5) * (6.28 / rays), (20 + tap * 6 + r() * 18) * s);
  return cracks;
}

/** The pieces a layer over `rect` breaks into: a crooked four-by-four grid, every cell split in two. */
export function piecesFor(seed: number, rect: Rect): Piece[] {
  const r = rng(seed * 977 + 5);
  const s = rect.w / 163;
  const [x0, y0, w, h] = [rect.x - 8 * s, rect.y - 8 * s, rect.w + 16 * s, rect.h + 16 * s];
  const jolt = (i: number) => (i % 4 ? (r() - 0.5) * 20 * s : 0);
  const grid: Point[][] = Array.from({ length: 5 }, (_, j) => Array.from({ length: 5 }, (_, i): Point => [x0 + (w * i) / 4 + jolt(i), y0 + (h * j) / 4 + jolt(j)]));
  const pieces: Piece[] = [];
  for (let j = 0; j < 4; j++) {
    for (let i = 0; i < 4; i++) {
      const [a, b, c, d] = [grid[j][i], grid[j][i + 1], grid[j + 1][i + 1], grid[j + 1][i]];
      const halves: [Point, Point, Point][] = r() < 0.5 ? [[a, b, c], [a, c, d]] : [[a, b, d], [b, c, d]];
      for (const tri of halves) {
        pieces.push({ tri, cx: (tri[0][0] + tri[1][0] + tri[2][0]) / 3, cy: (tri[0][1] + tri[1][1] + tri[2][1]) / 3, speed: (70 + r() * 120) * s, spin: (r() - 0.5) * 7 });
      }
    }
  }
  return pieces;
}
