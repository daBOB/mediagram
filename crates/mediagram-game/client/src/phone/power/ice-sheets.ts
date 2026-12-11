// Eiszeit's ice over one key, made once and kept: what is seen of the key through that much ice (`seen`) and
// the ice itself (`ice`), kept apart so a piece that breaks off is ice and not a piece of the key. More layers
// blur the answer more and hide more of the key's colour; with Glibber on the phone too the ice is green.

import { wrapLines } from "../../ui/wrap-lines";
import { rng } from "./rng";
import type { Rect } from "./power-rules";

/** A key as the page shows it, to be seen blurred through the ice. */
export type KeyFace = { label: string; mark: string; fill: string; ink: string; font: string };
export type Sheet = { seen: HTMLCanvasElement; ice: HTMLCanvasElement; pad: number };

/** How ice of `layers` hides a key: `haze` is how much of the ice's own colour lies over it, `blur` how far
 *  the answer is smeared, for a key 163 wide. */
export function iceLook(layers: number, goo: boolean): { haze: number; blur: number; tint: "ice" | "goo" } {
  return { haze: Math.min(0.92, 0.34 + 0.28 * (layers - 1) + (goo ? 0.34 : 0)), blur: 1.25 * layers * (goo ? 1.9 : 1), tint: goo ? "goo" : "ice" };
}

export const TINTS = {
  ice: { top: "222, 240, 252", low: "150, 200, 240", edge: "126, 182, 228", shade: "40, 100, 170", lump: "255, 255, 255" },
  goo: { top: "168, 236, 132", low: "66, 190, 58", edge: "58, 150, 52", shade: "24, 104, 34", lump: "52, 170, 44" },
};

/** Frost ferns on a key 163 wide, from its rim inwards: each a stem with side branches and twigs. */
function ferns(key: number): [number, number, number, number, number][] {
  const r = rng(41 + key * 13);
  const out: [number, number, number, number, number][] = [];
  const fern = (x: number, y: number, ang: number, len: number, depth: number) => {
    const steps = Math.max(1, Math.round(len / 5));
    const bend = (r() - 0.5) * 0.09;
    for (let i = 0; i < steps; i++) {
      const [nx, ny] = [x + Math.cos(ang) * 5, y + Math.sin(ang) * 5];
      out.push([x, y, nx, ny, depth]);
      [x, y] = [nx, ny];
      ang += bend;
      if (i === steps - 1) break;
      if (!depth) for (const side of [-1, 1]) fern(x, y, ang + side * (0.9 + r() * 0.25), len * 0.46 * (1 - i / steps) + 3, 1);
      else if (depth === 1 && i % 2 === 0) for (const side of [-1, 1]) fern(x, y, ang + side, 5, 2);
    }
  };
  for (let side = 0; side < 4; side++) {
    for (const part of [0.18, 0.5, 0.82]) {
      const u = (part + (r() - 0.5) * 0.16) * 171 - 4;
      const [wobble, len] = [(r() - 0.5) * 0.9, 30 + r() * 20];
      if (side === 0) fern(u, -4, Math.PI / 2 + wobble, len, 0);
      else if (side === 1) fern(167, u, Math.PI + wobble, len, 0);
      else if (side === 2) fern(u, 167, -Math.PI / 2 + wobble, len, 0);
      else fern(-4, u, wobble, len, 0);
    }
  }
  return out;
}

/** `src` smeared by about `radius` of its own pixels: halved again and again, then doubled back up, which
 *  comes out soft where one big step would come out blocky. (A canvas filter would do it in one line, but
 *  iPhones before iOS 18 have none.) */
function smeared(src: HTMLCanvasElement, radius: number): HTMLCanvasElement {
  // how many times smaller the smallest copy is: 2, 4, 8 … and then the exact rest, so the blur grows evenly
  const k = Math.max(1, radius * 1.3);
  const shrinks: number[] = [];
  for (let f = 2; f < k; f *= 2) shrinks.push(f);
  if (k > 1) shrinks.push(k);
  const scaled = (from: HTMLCanvasElement, w: number, h: number) => {
    const c = document.createElement("canvas");
    [c.width, c.height] = [Math.max(2, Math.round(w)), Math.max(2, Math.round(h))];
    const ctx = c.getContext("2d");
    if (ctx) {
      ctx.imageSmoothingQuality = "high";
      ctx.drawImage(from, 0, 0, c.width, c.height);
    }
    return c;
  };
  let at = src;
  for (const f of shrinks) at = scaled(at, src.width / f, src.height / f);
  for (const f of [...shrinks.slice(0, -1).reverse(), 1]) at = scaled(at, src.width / f, src.height / f);
  return at;
}

const kept = new Map<string, Sheet>();

/** Lets go of every kept sheet: a question's sheets are of no use to the next one. */
export const dropSheets = () => kept.clear();

/** The ice over key `key` of size `rect`, `layers` thick; `outer` while its outermost, frosted layer is on. */
export function sheetOf(key: number, rect: Rect, layers: number, outer: boolean, goo: boolean, face: KeyFace, dpr: number): Sheet {
  const id = [key, layers, outer, goo, Math.round(rect.w), Math.round(rect.h), dpr, face.label, face.mark, face.font, face.fill, face.ink].join("|");
  const have = kept.get(id);
  if (have) return have;
  if (kept.size > 40) kept.clear();
  const s = rect.w / 163;
  const pad = 8 * s;
  const over = Math.min(6, 2 * layers) * s;   // how far the ice stands over the key's rim
  const look = iceLook(layers, goo);
  const tint = TINTS[look.tint];
  const make = (): [HTMLCanvasElement, CanvasRenderingContext2D] => {
    const c = document.createElement("canvas");
    [c.width, c.height] = [Math.round((rect.w + 2 * pad) * dpr), Math.round((rect.h + 2 * pad) * dpr)];
    const ctx = c.getContext("2d")!;
    ctx.setTransform(dpr, 0, 0, dpr, pad * dpr, pad * dpr);   // the key's own corner is at 0, 0
    return [c, ctx];
  };
  const slab = (ctx: CanvasRenderingContext2D, inset = 0) => ctx.roundRect(-over + inset, -over + inset, rect.w + 2 * (over - inset), rect.h + 2 * (over - inset), 24 * s + over - inset);

  const [plain, p] = make();
  p.beginPath();
  p.roundRect(0, 0, rect.w, rect.h, 24 * s);
  p.fillStyle = face.fill;
  p.fill();
  p.fillStyle = face.ink;
  p.font = face.font;
  p.textAlign = "center";
  p.textBaseline = "middle";
  // broken into lines as the key breaks it: one long line would run off both sides
  const size = Number(/([\d.]+)px/.exec(face.font)?.[1] ?? 20);
  const rows = wrapLines(face.label, rect.w - 22 * s, (piece) => p.measureText(piece).width);
  rows.forEach((row, i) => p.fillText(row, rect.w / 2, rect.h / 2 + (i - (rows.length - 1) / 2) * size * 1.1));
  p.textAlign = "left";
  p.font = face.font.replace(/[\d.]+px/, `${Math.round(size * 0.62)}px`);
  p.fillText(face.mark, 11 * s, 15 * s);
  const [seen, b] = make();
  b.save();
  b.beginPath();
  slab(b);
  b.clip();
  b.setTransform(1, 0, 0, 1, 0, 0);
  b.drawImage(smeared(plain, look.blur * s * dpr), 0, 0);
  b.restore();

  const [ice, c] = make();
  const r = rng(7 + key * 31 + layers);
  c.save();
  c.beginPath();
  slab(c);
  c.clip();
  const wash = c.createLinearGradient(0, -over, 0, rect.h + over);
  wash.addColorStop(0, `rgba(${tint.top}, ${look.haze})`);
  wash.addColorStop(1, `rgba(${tint.low}, ${look.haze * 0.92})`);
  c.fillStyle = wash;
  c.fillRect(-over, -over, rect.w + 2 * over, rect.h + 2 * over);
  for (let i = 0; i < Math.min(56, (goo ? 26 : 10) + 30 * (layers - 1)); i++) {   // clouds of frost, or lumps of goo frozen in
    const [x, y, rad] = [r() * rect.w, r() * rect.h, (12 + r() * 24) * s];
    const cloud = c.createRadialGradient(x, y, 0, x, y, rad);
    cloud.addColorStop(0, `rgba(${tint.lump}, ${(goo ? 0.14 : 0.05) + r() * (goo ? 0.22 : 0.11)})`);
    cloud.addColorStop(1, `rgba(${tint.lump}, 0)`);
    c.fillStyle = cloud;
    c.fillRect(x - rad, y - rad, 2 * rad, 2 * rad);
  }
  c.fillStyle = "rgba(255, 255, 255, 0.17)";   // the shine across it, as on a block of ice
  for (const [from, wide] of [[0.1, 0.16], [0.34, 0.06]]) {
    c.beginPath();
    c.moveTo(rect.w * from, rect.h + over);
    c.lineTo(rect.w * (from + 0.34), -over);
    c.lineTo(rect.w * (from + 0.34 + wide), -over);
    c.lineTo(rect.w * (from + wide), rect.h + over);
    c.fill();
  }
  if (outer) {   // frost grows on the outermost ice only
    c.scale(s, (rect.h / 162) * 1);
    for (const [dx, dy, colour] of [[0.7, 0.9, `rgba(${tint.shade}, 0.4)`], [0, 0, "rgba(255, 255, 255, 0.92)"]] as const) {
      [1.7, 1.2, 0.9].forEach((width, depth) => {
        c.beginPath();
        for (const f of ferns(key)) if (f[4] === depth) (c.moveTo(f[0] + dx, f[1] + dy), c.lineTo(f[2] + dx, f[3] + dy));
        c.strokeStyle = colour;
        c.lineWidth = width;
        c.lineCap = "round";
        c.stroke();
      });
    }
  }
  c.restore();
  const lit = c.createLinearGradient(0, -over, 0, rect.h * 0.42);
  lit.addColorStop(0, "rgba(255, 255, 255, 0.95)");
  lit.addColorStop(1, "rgba(255, 255, 255, 0)");
  const low = c.createLinearGradient(0, rect.h * 0.55, 0, rect.h + over);
  low.addColorStop(0, `rgba(${tint.shade}, 0)`);
  low.addColorStop(1, `rgba(${tint.shade}, 0.5)`);
  for (const [paint, width, inset] of [[lit, 3.4, 2.5], [low, 4, 2.5], [`rgba(${tint.edge}, 0.95)`, 1.4, 0.6]] as const) {
    c.beginPath();
    slab(c, inset * s);
    c.strokeStyle = paint;
    c.lineWidth = width * s;
    c.stroke();
  }
  const sheet = { seen, ice, pad };
  kept.set(id, sheet);
  return sheet;
}
