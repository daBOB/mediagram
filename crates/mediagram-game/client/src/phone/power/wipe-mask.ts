// What the finger has wiped off a cover (Eiszeit's frost, Glibber's slime): a coarse grid over the answer area.
// Every cell starts as thick as the power play is strong; each pass of the finger takes one layer off. One
// stroke crossing a cell is one pass however many move events it arrives in; leaving and coming back is another.

import type { Rect } from "./power-rules";

type Point = [number, number];

/** Distance from `p` to the segment `a`–`b`. */
function toSegment(p: Point, a: Point, b: Point): number {
  const [dx, dy] = [b[0] - a[0], b[1] - a[1]];
  const len = dx * dx + dy * dy;
  const t = len === 0 ? 0 : Math.max(0, Math.min(1, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / len));
  return Math.hypot(p[0] - (a[0] + t * dx), p[1] - (a[1] + t * dy));
}

export class WipeMask {
  /** What is left of each cell, from `thickness` down to 0. */
  private left: Float32Array;
  /** The rub call that last touched each cell, to tell one pass from the next. */
  private lastRub: Int32Array;
  private rubbedAt: Float64Array;
  private seq = 0;

  constructor(
    readonly cols: number,
    readonly rows: number,
    readonly thickness: number,
  ) {
    this.left = new Float32Array(cols * rows).fill(thickness);
    this.lastRub = new Int32Array(cols * rows).fill(-10);
    this.rubbedAt = new Float64Array(cols * rows).fill(-Infinity);
  }

  private center(i: number): Point {
    return [((i % this.cols) + 0.5) / this.cols, (Math.floor(i / this.cols) + 0.5) / this.rows];
  }

  /** One piece of a stroke, in answer-area units, at server time `now`. */
  rub(from: Point, to: Point, radius: number, now: number): void {
    this.seq += 1;
    for (let i = 0; i < this.left.length; i++) {
      if (toSegment(this.center(i), from, to) > radius) continue;
      if (this.lastRub[i] !== this.seq - 1) this.left[i] = Math.max(0, this.left[i] - 1);
      this.lastRub[i] = this.seq;
      this.rubbedAt[i] = now;
    }
  }

  /** The finger lifted: the next rub is a new pass everywhere. */
  lift(): void {
    this.seq += 2;
  }

  /** Cells last rubbed `backMs` or longer ago are covered again (Glibber flowing back). */
  refill(now: number, backMs: number): void {
    for (let i = 0; i < this.left.length; i++) {
      if (this.left[i] < this.thickness && now - this.rubbedAt[i] >= backMs) this.left[i] = this.thickness;
    }
  }

  /** The share of the cells inside `rect` that are wiped clear. */
  cleared(rect: Rect): number {
    let inside = 0;
    let clear = 0;
    for (let i = 0; i < this.left.length; i++) {
      const [x, y] = this.center(i);
      if (x < rect.x || x > rect.x + rect.w || y < rect.y || y > rect.y + rect.h) continue;
      inside += 1;
      if (this.left[i] <= 0) clear += 1;
    }
    return inside === 0 ? 1 : clear / inside;
  }

  /** How covered cell `i` is, 0 (clear) to 1 (untouched), for drawing. */
  cover(i: number): number {
    return this.left[i] / this.thickness;
  }

  /** Every cell's cover as a byte (0 clear, 255 untouched) for the graphics chip. With a finite `backMs` a
   *  wiped cell is shown creeping back over the last 60 % of its time, so slime can be seen coming. */
  bytes(now: number, backMs: number): Uint8Array {
    const out = new Uint8Array(this.left.length);
    for (let i = 0; i < out.length; i++) {
      const creep = Number.isFinite(backMs) ? Math.min(1, Math.max(0, (now - this.rubbedAt[i] - backMs * 0.4) / (backMs * 0.6))) : 0;
      out[i] = Math.round(255 * Math.max(this.cover(i), creep * (this.left[i] < this.thickness ? 1 : 0)));
    }
    return out;
  }
}
