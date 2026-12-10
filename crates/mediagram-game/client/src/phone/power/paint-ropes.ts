// Verschnürt on the answer keys: twisted ropes from a key's top to its bottom. A cut rope's two ends snap
// back to where they are tied, then let go and drop. Sizes were drawn for a key 163 wide and scale with it.

import type { PowerState } from "./power-gate";
import type { Rect, Rope } from "./power-rules";

type Ctx = CanvasRenderingContext2D;
type Point = [number, number];

const clamp = (v: number, a = 0, b = 1) => Math.min(b, Math.max(a, v));
const ease = (v: number) => {
  v = clamp(v);
  return v * v * (3 - 2 * v);
};
/** How long a cut rope's ends are still seen. */
const GONE_SEC = 0.9;

/** A point `u` of the way along `rope` on a canvas `w`×`h`: a shallow curve, hanging a little off the line. */
function along(rope: Rope, u: number, w: number, h: number, sag: number): Point {
  const [ax, ay] = [rope.a[0] * w, rope.a[1] * h];
  const [dx, dy] = [rope.b[0] * w - ax, rope.b[1] * h - ay];
  const len = Math.hypot(dx, dy) || 1;
  const bend = 4 * sag * u * (1 - u);
  return [ax + dx * u - (dy / len) * bend, ay + dy * u + (dx / len) * bend];
}

/** The line a whole rope is drawn along, on a canvas `w`×`h`. */
export function ropePath(rope: Rope, w: number, h: number, sag = 0): Point[] {
  return Array.from({ length: 29 }, (_, i) => along(rope, i / 28, w, h, sag));
}

/** A piece of rope along `points`: its shadow on the key, its body, its twist, its shine. */
function strand(ctx: Ctx, points: Point[], alpha: number, s: number) {
  if (points.length < 2 || alpha <= 0) return;
  const trace = () => {
    ctx.beginPath();
    points.forEach(([x, y], i) => (i ? ctx.lineTo(x, y) : ctx.moveTo(x, y)));
  };
  ctx.save();
  ctx.globalAlpha = alpha;
  ctx.lineCap = "round";
  ctx.lineJoin = "round";
  ctx.save();
  ctx.shadowColor = "rgba(20, 10, 0, 0.55)";
  ctx.shadowBlur = 7 * s;
  ctx.shadowOffsetY = 5 * s;
  trace();
  ctx.strokeStyle = "#5a3a18";
  ctx.lineWidth = 13 * s;
  ctx.stroke();
  ctx.restore();
  trace();
  ctx.strokeStyle = "#d2a765";
  ctx.lineWidth = 10 * s;
  ctx.stroke();
  ctx.strokeStyle = "#8d6430";
  ctx.lineWidth = 1.8 * s;
  for (let i = 1; i < points.length - 1; i += 2) {
    const [x, y] = points[i];
    const [tx, ty] = [points[i + 1][0] - points[i - 1][0], points[i + 1][1] - points[i - 1][1]];
    const l = Math.hypot(tx, ty) || 1;
    const [ux, uy] = [tx / l, ty / l];
    ctx.beginPath();
    ctx.moveTo(x - (uy * 4.4 + ux * 3) * s, y + (ux * 4.4 - uy * 3) * s);
    ctx.lineTo(x + (uy * 4.4 + ux * 3) * s, y - (ux * 4.4 - uy * 3) * s);
    ctx.stroke();
  }
  ctx.beginPath();
  points.forEach(([x, y], i) => {
    const n = points[Math.min(i + 1, points.length - 1)];
    const p = points[Math.max(i - 1, 0)];
    const l = Math.hypot(n[0] - p[0], n[1] - p[1]) || 1;
    const [hx, hy] = [x + ((n[1] - p[1]) / l) * 2.6 * s, y - ((n[0] - p[0]) / l) * 2.6 * s - 0.6 * s];
    if (i) ctx.lineTo(hx, hy);
    else ctx.moveTo(hx, hy);
  });
  ctx.strokeStyle = "rgba(255, 244, 214, 0.55)";
  ctx.lineWidth = 1.8 * s;
  ctx.stroke();
  ctx.restore();
}

/** One end of a cut rope, from where it is tied (`from`) to where it was cut (`to`), `since` seconds on. */
function cutEnd(ctx: Ctx, rope: Rope, from: number, to: number, since: number, w: number, h: number, sag: number, s: number) {
  const hold = along(rope, from, w, h, sag);
  const swing = (from < to ? 1 : -1) * 0.95 * ease(since / 0.28) * (1 + 0.25 * Math.sin(since * 18) * (1 - clamp(since / 0.6)));
  const shrink = 1 - 0.4 * ease(since / 0.2);
  const drop = Math.max(0, since - 0.42);
  const points: Point[] = [];
  for (let i = 0; i <= 14; i++) {
    const [x, y] = along(rope, from + (to - from) * (i / 14) * shrink, w, h, sag);
    const [dx, dy] = [x - hold[0], y - hold[1]];
    const [c, sn] = [Math.cos(swing * (i / 14)), Math.sin(swing * (i / 14))];
    points.push([hold[0] + dx * c - dy * sn, hold[1] + dx * sn + dy * c + (520 * drop * drop + 30 * drop) * s]);
  }
  const alpha = 1 - clamp((since - 0.5) / 0.4);
  strand(ctx, points, alpha, s);
  const [ex, ey] = points[14];
  const [px, py] = points[13];
  ctx.save();
  ctx.globalAlpha = alpha;
  ctx.strokeStyle = "#e6c58c";
  ctx.lineWidth = 1.5 * s;
  ctx.lineCap = "round";
  for (let k = -2; k <= 2; k++) {
    const a = Math.atan2(ey - py, ex - px) + k * 0.33;
    ctx.beginPath();
    ctx.moveTo(ex, ey);
    ctx.lineTo(ex + Math.cos(a) * 7 * s, ey + Math.sin(a) * 7 * s);
    ctx.stroke();
  }
  ctx.restore();
}

/** Every rope: whole ones as they hang, cut ones for a moment as their ends fall. `rects` are the keys on the
 *  canvas, for the ropes' thickness. */
export function paintRopes(ctx: Ctx, state: PowerState, rects: Rect[], w: number, h: number, sec: number): void {
  state.ropes.forEach((rope, i) => {
    const s = (rects[rope.button]?.w ?? 163) / 163;
    const sag = (i % 2 ? 1 : -1) * (2 + (i % 3)) * s;
    const cut = state.cutAt.get(i);
    if (!cut) return strand(ctx, ropePath(rope, w, h, sag), 1, s);
    const since = sec - cut.at / 1000;
    if (since >= GONE_SEC) return;
    cutEnd(ctx, rope, 0, cut.u, since, w, h, sag, s);
    cutEnd(ctx, rope, 1, cut.u, since, w, h, sag, s);
  });
}
