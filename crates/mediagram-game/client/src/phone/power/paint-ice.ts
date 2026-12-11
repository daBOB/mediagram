// Eiszeit on the answer keys, frame by frame: the ice over every key that still has some, the cracks its
// standing layer has taken, chips jumping from a tap, the pieces of a layer that just broke, and icicles and
// glints on ice nobody has broken into yet. Sizes were drawn for a key 163 wide and scale with the key.

import type { Ice } from "./ice";
import { cracksFor, piecesFor } from "./ice-cracks";
import { rng } from "./rng";
import { sheetOf, TINTS, type KeyFace, type Sheet } from "./ice-sheets";
import type { Rect } from "./power-rules";

type Ctx = CanvasRenderingContext2D;
const [BREAK_SEC, CHIP_SEC, JOLT_SEC, CRACK_SEC] = [0.6, 0.28, 0.12, 0.07];
const clamp = (v: number, a = 0, b = 1) => Math.min(b, Math.max(a, v));

const sheetAt = (ctx: Ctx, canvas: HTMLCanvasElement, sheet: Sheet, rect: Rect) => ctx.drawImage(canvas, rect.x - sheet.pad, rect.y - sheet.pad, rect.w + 2 * sheet.pad, rect.h + 2 * sheet.pad);

/** The icicles under a key's outermost ice, `drop` lower and `alpha` strong (they fall with the layer). */
function icicles(ctx: Ctx, rect: Rect, key: number, tint: (typeof TINTS)["ice"], drop: number, alpha: number) {
  const s = rect.w / 163;
  const r = rng(90 + key);
  ctx.save();
  ctx.globalAlpha = alpha;
  for (let i = 0; i < 5; i++) {
    const x = rect.x + (20 + (i + r() * 0.7) * 24.6) * s;
    const [wide, len, lean] = [(11 + r() * 8) * s, (8 + r() * 11) * s, (r() * 3 - 1.5) * s];
    const base = rect.y + rect.h + 2 * s + drop;
    const [tx, ty] = [x + lean, base + len];
    const fill = ctx.createLinearGradient(0, base, 0, ty);
    fill.addColorStop(0, `rgba(${tint.top}, 0.97)`);
    fill.addColorStop(1, `rgba(${tint.low}, 0.93)`);
    ctx.beginPath();
    ctx.moveTo(x - wide / 2, base);
    ctx.quadraticCurveTo(x - wide * 0.16, base + len * 0.45, tx - 1.2 * s, ty - 1.5 * s);
    ctx.quadraticCurveTo(tx, ty + s, tx + 1.2 * s, ty - 1.5 * s);
    ctx.quadraticCurveTo(x + wide * 0.16, base + len * 0.45, x + wide / 2, base);
    ctx.closePath();
    ctx.fillStyle = fill;
    ctx.fill();
    ctx.strokeStyle = `rgba(${tint.edge}, 0.95)`;
    ctx.lineWidth = 1.2 * s;
    ctx.stroke();
  }
  ctx.restore();
}

/** Ice nobody has touched glints now and then. */
function glints(ctx: Ctx, rect: Rect, key: number, sec: number) {
  const s = rect.w / 163;
  const r = rng(300 + key);
  for (let i = 0; i < 4; i++) {
    const [x, y, size, phase] = [rect.x + (20 + r() * 123) * s, rect.y + (20 + r() * 122) * s, (5 + r() * 4) * s, r() * 6.28];
    const glint = Math.max(0, Math.sin(sec * 2.6 + phase)) ** 4;
    if (glint < 0.02) continue;
    ctx.save();
    ctx.globalAlpha = glint;
    ctx.translate(x, y);
    ctx.fillStyle = "#fff";
    ctx.beginPath();
    for (let k = 0; k < 8; k++) ctx.lineTo(Math.cos(k * 0.7854) * (k % 2 ? size * 0.22 : size), Math.sin(k * 0.7854) * (k % 2 ? size * 0.22 : size));
    ctx.closePath();
    ctx.fill();
    ctx.restore();
  }
}

/**
 * The ice on every key of a block `w`×`h`. `rects` are the keys on it, `faces` how the page draws them, `goo`
 * whether Glibber is on the phone too (then the ice is green).
 */
export function paintIce(ctx: Ctx, ice: Ice, rects: Rect[], faces: KeyFace[], w: number, h: number, goo: boolean, now: number, dpr: number): void {
  const tint = TINTS[goo ? "goo" : "ice"];
  rects.forEach((rect, key) => {
    const face = faces[key];
    if (!face) return;
    const s = rect.w / 163;
    const [left, hits] = [ice.left(key), ice.hits(key)];
    const gone = ice.layers - left;
    if (left > 0) {
      const sheet = sheetOf(key, rect, left, gone === 0, goo, face, dpr);
      const since = hits.length ? (now - hits[hits.length - 1].at) / 1000 : 9;
      const over = Math.min(6, 2 * left) * s;
      ctx.save();
      if (since < JOLT_SEC) ctx.translate(Math.sin(since * 90) * 1.6 * s * (1 - since / JOLT_SEC), 0);   // a tap jolts the ice
      sheetAt(ctx, sheet.seen, sheet, rect);
      sheetAt(ctx, sheet.ice, sheet, rect);
      ctx.beginPath();
      ctx.roundRect(rect.x - over, rect.y - over, rect.w + 2 * over, rect.h + 2 * over, 24 * s + over);
      ctx.clip();
      for (const hit of hits) {   // crushed white where the finger hit
        const [x, y] = [hit.x * w, hit.y * h];
        const crushed = ctx.createRadialGradient(x, y, 0, x, y, 11 * s);
        crushed.addColorStop(0, "rgba(255, 255, 255, 0.6)");
        crushed.addColorStop(1, "rgba(255, 255, 255, 0)");
        ctx.fillStyle = crushed;
        ctx.fillRect(x - 11 * s, y - 11 * s, 22 * s, 22 * s);
      }
      for (const [dx, dy, colour, width] of [[0.8, 1, `rgba(${tint.shade}, 0.55)`, 1.6], [0, 0, "rgba(255, 255, 255, 0.96)", 1.7]] as const) {
        ctx.beginPath();
        hits.forEach((hit, tap) => {
          const grown = clamp((now - hit.at) / 1000 / CRACK_SEC);   // a crack runs out from the tap, fast
          for (const ray of cracksFor(key * 10 + gone, tap, [hit.x * w, hit.y * h], s)) {
            const upto = Math.max(1, Math.ceil((ray.length - 1) * grown));
            ctx.moveTo(ray[0][0] + dx * s, ray[0][1] + dy * s);
            for (let p = 1; p <= upto; p++) ctx.lineTo(ray[p][0] + dx * s, ray[p][1] + dy * s);
          }
        });
        ctx.strokeStyle = colour;
        ctx.lineWidth = width * s;
        ctx.lineJoin = "round";
        ctx.lineCap = "round";
        ctx.stroke();
      }
      ctx.restore();
      if (gone === 0) icicles(ctx, rect, key, tint, 0, 1);
      if (gone === 0 && !hits.length) glints(ctx, rect, key, now / 1000);
    }
    for (const broke of ice.broke(key)) {   // a layer that has just broken: its pieces fly from the last tap and fall
      const t = (now - broke.at) / 1000;
      if (t >= BREAK_SEC) continue;
      const sheet = sheetOf(key, rect, ice.layers - broke.layer, broke.layer === 0, goo, face, dpr);
      const fade = 1 - clamp((t - 0.36) / 0.24);
      const [lx, ly] = [broke.x * w, broke.y * h];
      for (const piece of piecesFor(key * 10 + broke.layer, rect)) {
        const far = Math.hypot(piece.cx - lx, piece.cy - ly) || 1;
        ctx.save();
        ctx.globalAlpha = fade;
        ctx.translate(piece.cx + ((piece.cx - lx) / far) * piece.speed * t, piece.cy + ((piece.cy - ly) / far) * piece.speed * t + (550 * t * t - 60 * t) * s);
        ctx.rotate(piece.spin * t);
        ctx.translate(-piece.cx, -piece.cy);
        ctx.beginPath();
        piece.tri.forEach(([x, y], i) => (i ? ctx.lineTo(x, y) : ctx.moveTo(x, y)));
        ctx.closePath();
        ctx.clip();
        ctx.fillStyle = `rgba(${tint.top}, 0.4)`;
        ctx.fill();
        sheetAt(ctx, sheet.ice, sheet, rect);
        ctx.strokeStyle = "rgba(255, 255, 255, 0.95)";
        ctx.lineWidth = 2.4 * s;
        ctx.stroke();
        ctx.restore();
      }
      if (broke.layer === 0) icicles(ctx, rect, key, tint, 550 * t * t * s, fade);
    }
    hits.forEach((hit, tap) => {   // chips of ice jump from every tap
      const t = (now - hit.at) / 1000;
      if (t >= CHIP_SEC) return;
      const r = rng(key * 100 + gone * 10 + tap);
      for (let i = 0; i < 5; i++) {
        const [a, v, size] = [r() * 6.28, (60 + r() * 90) * s, (2.5 + r() * 2.5) * s];
        const [x, y] = [hit.x * w + Math.cos(a) * v * t, hit.y * h + Math.sin(a) * v * t + 400 * t * t * s];
        ctx.beginPath();
        ctx.moveTo(x, y - size);
        ctx.lineTo(x + size, y + size * 0.7);
        ctx.lineTo(x - size * 0.8, y + size * 0.5);
        ctx.closePath();
        ctx.fillStyle = `rgba(${tint.top}, ${1 - t / CHIP_SEC})`;
        ctx.fill();
      }
    });
  });
}
