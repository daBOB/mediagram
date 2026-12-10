// Glibber over the answer block: a field of soft blobs that run together into one thick, glossy mass, there in
// full from the first moment. Where the finger has wiped, the field is gone; it creeps back as the wipe mask
// says. Worked out on a small grid and drawn scaled up, so a phone keeps its frame rate.

import type { WipeMask } from "./wipe-mask";

type Ctx = CanvasRenderingContext2D;

/** The grid's width; its height follows the block's shape. */
const GW = 192;
const T = 0.5;
const clamp = (v: number, a = 0, b = 1) => Math.min(b, Math.max(a, v));

function rng(seed: number) {
  return () => {
    seed = (seed + 0x6d2b79f5) | 0;
    let t = Math.imul(seed ^ (seed >>> 15), seed | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/** How covered the point (`u`, `v`) of the block is (0..1 across and down), read between the mask's cells. */
export function coverAt(bytes: Uint8Array, cols: number, rows: number, u: number, v: number): number {
  const [x, y] = [clamp(u * cols - 0.5, 0, cols - 1), clamp(v * rows - 0.5, 0, rows - 1)];
  const [x0, y0] = [Math.floor(x), Math.floor(y)];
  const [x1, y1] = [Math.min(cols - 1, x0 + 1), Math.min(rows - 1, y0 + 1)];
  const [fx, fy] = [x - x0, y - y0];
  const at = (cx: number, cy: number) => bytes[cy * cols + cx] / 255;
  return (at(x0, y0) * (1 - fx) + at(x1, y0) * fx) * (1 - fy) + (at(x0, y1) * (1 - fx) + at(x1, y1) * fx) * fy;
}

type Grid = { w: number; h: number; base: Float32Array; field: Float32Array; high: Float32Array; canvas: HTMLCanvasElement; image: ImageData; drips: { x: number; every: number; from: number; reach: number; r: number }[] };
let grid: Grid | null = null;

/** One blob into `field`: full in its middle, nothing at radius `r`. */
function add(field: Float32Array, w: number, h: number, cx: number, cy: number, r: number, weight: number) {
  const [x0, x1] = [Math.max(0, Math.floor(cx - r)), Math.min(w - 1, Math.ceil(cx + r))];
  const [y0, y1] = [Math.max(0, Math.floor(cy - r)), Math.min(h - 1, Math.ceil(cy + r))];
  for (let y = y0; y <= y1; y++) {
    for (let x = x0; x <= x1; x++) {
      const q = 1 - ((x - cx) * (x - cx) + (y - cy) * (y - cy)) / (r * r);
      if (q > 0) field[y * w + x] += weight * q * q;
    }
  }
}

/** The slime at rest on a grid shaped like the block: blobs a little off a regular grid, each with its own heft. */
function gridFor(blockW: number, blockH: number): Grid {
  const h = Math.max(8, Math.round((GW * blockH) / blockW));
  if (grid && grid.h === h) return grid;
  const r = rng(5);
  const base = new Float32Array(GW * h);
  const step = GW / 12.4;
  for (let y = step * 0.9; y < h - step * 0.5; y += step) {
    for (let x = step * 0.9; x < GW - step * 0.5; x += step) add(base, GW, h, x + (r() - 0.5) * step * 0.6, y + (r() - 0.5) * step * 0.6, step * (1.5 + r() * 0.5), 0.34 + r() * 0.5);
  }
  const canvas = document.createElement("canvas");
  [canvas.width, canvas.height] = [GW, h];
  const image = canvas.getContext("2d")!.createImageData(GW, h);
  const drips = [0.11, 0.26, 0.43, 0.63, 0.78, 0.92].map((x) => ({ x: x * GW + r() * 5 - 2.5, every: 3.2 + r() * 2.4, from: r() * 5, reach: 7 + r() * 6, r: 10 + r() * 3 }));
  grid = { w: GW, h, base, field: new Float32Array(GW * h), high: new Float32Array(GW * h), canvas, image, drips };
  return grid;
}

/** The slime over a block `w`×`h`, as `mask` has it at `now`: lit from the upper left, shining, with a shadow
 *  on the keys under it. */
export function paintSlime(ctx: Ctx, mask: WipeMask, w: number, h: number, now: number, backMs: number, sec: number): void {
  const g = gridFor(w, h);
  const { field, high } = g;
  const px = g.image.data;
  field.set(g.base);
  for (const d of g.drips) {   // slow drops that hang at the lower edge and let go
    const u = ((sec + d.from) % d.every) / d.every;
    add(field, g.w, g.h, d.x, g.h - 11 + d.reach * u * 0.5, d.r, 0.7);
    add(field, g.w, g.h, d.x, g.h - 9 + d.reach * u, d.r * 0.72 * (1 - 0.35 * u), 0.8);
  }
  const bytes = mask.bytes(now, backMs);
  for (let y = 0, i = 0; y < g.h; y++) {
    for (let x = 0; x < g.w; x++, i++) {
      field[i] *= coverAt(bytes, mask.cols, mask.rows, (x + 0.5) / g.w, (y + 0.5) / g.h);
      const over = field[i] - T + 0.05;
      high[i] = over > 0 ? 1 - 1 / (1 + 0.75 * over) : 0;
    }
  }
  // its height swells where blobs pile up; the light comes from the upper left
  const [lx, ly, lz, hx, hy, hz] = [-0.42, -0.6, 0.68, -0.229, -0.327, 0.917];
  for (let y = 0, i = 0; y < g.h; y++) {
    for (let x = 0; x < g.w; x++, i++) {
      const [v, o] = [field[i], i * 4];
      if (v < T - 0.05 || x === 0 || y === 0 || x === g.w - 1 || y === g.h - 1) {
        px[o + 3] = 0;
        continue;
      }
      const depth = high[i];
      const [nx, ny] = [(high[i - 1] - high[i + 1]) * 11.5, (high[i - g.w] - high[i + g.w]) * 11.5];
      const len = Math.sqrt(nx * nx + ny * ny + 1);
      const lit = clamp((nx * lx + ny * ly + lz) / len);
      const half = clamp((nx * hx + ny * hy + hz) / len);
      const shine = 0.75 * Math.pow(half, 44) + 0.2 * Math.pow(half, 13);
      const shade = 0.46 + 0.74 * lit;
      px[o] = Math.min(255, (36 + 96 * depth) * shade + 255 * shine);
      px[o + 1] = Math.min(255, (150 + 96 * depth) * shade + 255 * shine);
      px[o + 2] = Math.min(255, (14 + 44 * depth) * shade + 230 * shine);
      px[o + 3] = 255 * clamp((v - T + 0.05) / 0.07) * (0.8 + 0.2 * clamp(depth * 5));
    }
  }
  g.canvas.getContext("2d")?.putImageData(g.image, 0, 0);
  ctx.save();
  ctx.imageSmoothingQuality = "high";
  ctx.shadowColor = "rgba(8, 30, 4, 0.5)";
  ctx.shadowBlur = w * 0.025;
  ctx.shadowOffsetY = w * 0.014;
  ctx.drawImage(g.canvas, 0, 0, w, h);
  ctx.restore();
}
