// The power plays' rules on the phone, as pure functions of the question's times and the finger, so every
// redraw agrees with the last one and they can be tested. The box decides what lands; these decide how it plays.

/** A rectangle in answer-area units: 0..1 across and down. */
export type Rect = { x: number; y: number; w: number; h: number };
/** A rope across one button, from `a` to `b`, in answer-area units. */
export type Rope = { button: number; a: [number, number]; b: [number, number] };

/** A button counts as wiped once this share of it is clear. */
export const WIPED = 0.6;
/** Glibber flows back this long after the finger lifts, divided by its strength. */
export const SLIME_BACK_MS = 1500;
/** A touch shorter than this, that moved less than `TAP_PX`, is a tap. */
export const TAP_MS = 250;
export const TAP_PX = 12;
/** Two taps on one button this close together lock the answer. */
export const DOUBLE_MS = 350;

/** How much stronger the same power play is when it landed `count` times: ×1, ×1.5, ×2, and no more. */
export const strength = (count: number) => 1 + 0.5 * (Math.min(Math.max(count, 1), 3) - 1);
/** Verschnürt ties three ropes round a key, five and six when it lands again. */
export const ropeCount = (count: number) => Math.round(3 * strength(count));
/** Eiszeit lays one layer of ice on every key each time it lands, three at most. */
export const iceLayers = (count: number) => Math.min(3, Math.max(1, count));
/** Taps that break one layer of ice. */
export const ICE_TAPS = 8;
/** After a key's last layer breaks, taps on it do not answer for this long: the tapping that broke it runs on. */
export const ICE_REST_MS = 400;
/** Lichtkegel's circle of light is a quarter of the width across, smaller the stronger it is. */
export const lightRadius = (width: number, count: number) => width / 8 / strength(count);
export const slimeBackMs = (count: number) => SLIME_BACK_MS / strength(count);

/** How far the fire has grown: 0 when the answers open, 1 when the buttons are burnt down. */
export function burnShare(opensAt: number, burnsAt: number, now: number): number {
  return Math.min(1, Math.max(0, (now - opensAt) / (burnsAt - opensAt)));
}

/** Cheap deterministic hash, so a layout looks random but repeats on every redraw. */
function hash(n: number): number {
  let h = Math.imul(n ^ 0x9e3779b9, 0x85ebca6b);
  h ^= h >>> 13;
  h = Math.imul(h, 0xc2b2ae35);
  return (h ^ (h >>> 16)) >>> 0;
}

/** A small seeded random stream (mulberry32). */
function stream(seed: number): () => number {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = Math.imul(a ^ (a >>> 15), a | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/** The TV's 2×2 order anywhere in the 3×3 grid: a player who read the TV would find the buttons blind. */
const TV_ORDER = new Set([0, 1, 3, 4].map((k) => [k, k + 1, k + 3, k + 4].join()));

/** Lichtkegel: option i sits in cell `cells[i]` of a 3×3 grid, new each question, never in the TV's order. */
export function darkCells(opensAt: number): number[] {
  for (let roll = 0; ; roll++) {
    const next = stream(hash(Math.floor(opensAt) * 31 + roll));
    const cells = [...Array(9).keys()];
    for (let i = cells.length - 1; i > 0; i--) {
      const j = Math.floor(next() * (i + 1));
      [cells[i], cells[j]] = [cells[j], cells[i]];
    }
    const four = cells.slice(0, 4);
    if (!TV_ORDER.has(four.join())) return four;
  }
}

/** Verschnürt: `ropeCount(count)` ropes over each button, every one from its top edge to its bottom edge,
 *  spread across it and a little off true, as if tied by hand. */
export function ropesFor(count: number, opensAt: number, rects: Rect[]): Rope[] {
  const next = stream(hash(Math.floor(opensAt) * 17));
  const n = ropeCount(count);
  const gap = Math.min(0.3, 0.8 / (n - 1));
  return rects.flatMap((r, button) =>
    [...Array(n).keys()].map((i): Rope => {
      const x = r.x + r.w * (0.5 + (i - (n - 1) / 2) * gap);
      const lean = r.w * 0.025 * (next() * 2 - 1);
      return { button, a: [x + lean, r.y], b: [x - lean, r.y + r.h] };
    }),
  );
}

type Point = [number, number];
const cross = (a: Point, b: Point) => a[0] * b[1] - a[1] * b[0];
const minus = (a: Point, b: Point): Point => [a[0] - b[0], a[1] - b[1]];

/** The uncut rope the stroke from `from` to `to` crosses first on its way, or null: one stroke cuts one rope. */
export function firstCut(from: Point, to: Point, ropes: Rope[], cut: Set<number>): number | null {
  const way = minus(to, from);
  let best: [number, number] | null = null;
  ropes.forEach((rope, i) => {
    if (cut.has(i)) return;
    const along = minus(rope.b, rope.a);
    const turn = cross(way, along);
    if (turn === 0) return;
    const t = cross(minus(rope.a, from), along) / turn;   // how far along the stroke
    const u = cross(minus(rope.a, from), way) / turn;     // how far along the rope
    if (t < 0 || t > 1 || u < 0 || u > 1) return;
    if (!best || t < best[1]) best = [i, t];
  });
  return best ? (best as [number, number])[0] : null;
}
