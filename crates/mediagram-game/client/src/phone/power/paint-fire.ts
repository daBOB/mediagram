// Lauffeuer on the answer keys: every key burns from its own lower edge, all at one pace. What is burnt is
// soot with cracks that still glow near the front; on the front stand the flames. Sizes were drawn for a key
// 163 wide and scale with the key.

import type { Rect } from "./power-rules";

type Ctx = CanvasRenderingContext2D;
type Tongue = { x: number; h: number; w: number; lean: number; phase: number; speed: number };
type Spark = { x: number; every: number; from: number; rise: number; drift: number; size: number };
type Parts = { tongues: Tongue[]; cracks: [number, number][][]; sparks: Spark[] };

const REF = 163;
const clamp = (v: number, a = 0, b = 1) => Math.min(b, Math.max(a, v));
const wobble = (x: number) => Math.sin(x * 1.3 + 1.7) * 0.5 + Math.sin(x * 2.9 + 0.3) * 0.3 + Math.sin(x * 5.3 + 2.1) * 0.2;

function rng(seed: number) {
  return () => {
    seed = (seed + 0x6d2b79f5) | 0;
    let t = Math.imul(seed ^ (seed >>> 15), seed | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/** A key's fire, the same on every redraw: its tongues, the cracks in what it burnt, its sparks. */
const made = new Map<number, Parts>();
function partsOf(key: number): Parts {
  const have = made.get(key);
  if (have) return have;
  const r = rng(11 + key * 7);
  const parts: Parts = { tongues: [], cracks: [], sparks: [] };
  for (let x = 12; x < REF - 10; x += 13 + r() * 8) {
    const edge = Math.min(x, REF - x) / (REF / 2);
    parts.tongues.push({ x, h: (40 + r() * 52) * (0.7 + 0.3 * edge), w: 11 + r() * 8, lean: (r() * 18 - 9) * edge, phase: r() * 6.28, speed: 2.2 + r() * 2.4 });
  }
  for (let i = 0; i < 9; i++) {
    const pts: [number, number][] = [[14 + r() * (REF - 28), 18 + r() * (REF - 34)]];
    for (let j = 0, n = 2 + Math.floor(r() * 2); j < n; j++) pts.push([pts[j][0] + r() * 22 - 11, Math.min(REF - 8, pts[j][1] + 3 + r() * 6)]);
    parts.cracks.push(pts);
  }
  for (let i = 0; i < 12; i++) parts.sparks.push({ x: 8 + r() * (REF - 16), every: 0.7 + r() * 0.8, from: r() * 2, rise: 70 + r() * 80, drift: r() * 26 - 13, size: 0.9 + r() * 1.3 });
  made.set(key, parts);
  return parts;
}

/** How high the fire has eaten into `rect` at `x` when `share` of the key is burnt: a ragged line that crawls. */
export function burnFront(rect: Rect, share: number, x: number, sec: number): number {
  const s = rect.w / REF;
  const at = (x - rect.x) / s;
  const ragged = 6 * Math.sin(at * 0.09 + rect.y + sec * 0.9) + 3.5 * Math.sin(at * 0.23 + 1.3 - sec * 1.4) + 2 * Math.sin(at * 0.51 + sec * 2.1);
  return clamp(rect.y + rect.h * (1 - share) + ragged * s * clamp(share * 12) * clamp((1 - share) * 12), rect.y - 2, rect.y + rect.h + 2);
}

/** How a fire lights what is around it. In the dark it lifts only a little of it, close by: the flames tell
 *  where the answers are, not which is which. */
export function fireGlow(inDark: boolean): { lift: number; reach: number; heat: number; spread: number } {
  return inDark ? { lift: 0.1, reach: 36, heat: 0.07, spread: 42 } : { lift: 0, reach: 0, heat: 0.42, spread: 150 };
}

/** How strongly the fire burns: it catches in half a second and dies when nothing is left. */
export const fireStrength = (burningSec: number, share: number) => (burningSec <= 0 ? 0 : clamp(burningSec / 0.5) * clamp((1 - share) / 0.12));

/** What is burnt of key `key`: black under the line, with cracks that glow near it, only where the key is. */
export function paintBurnt(ctx: Ctx, rect: Rect, key: number, share: number, strength: number, sec: number): void {
  const s = rect.w / REF;
  const parts = partsOf(key);
  const line: [number, number][] = [];
  for (let x = 0; x <= rect.w + 0.1; x += 4 * s) line.push([rect.x + x, burnFront(rect, share, rect.x + x, sec)]);
  const trace = () => {
    ctx.beginPath();
    line.forEach(([x, y], i) => (i ? ctx.lineTo(x, y) : ctx.moveTo(x, y)));
  };
  ctx.save();
  ctx.beginPath();
  ctx.roundRect(rect.x, rect.y, rect.w, rect.h, 24 * s);
  ctx.clip();
  const soot = ctx.createLinearGradient(0, line[0][1] - 14 * s, 0, rect.y + rect.h);
  soot.addColorStop(0, "#2e1810");
  soot.addColorStop(0.5, "#170e0b");
  soot.addColorStop(1, "#0b0808");
  trace();
  ctx.lineTo(rect.x + rect.w, rect.y + rect.h + 4);
  ctx.lineTo(rect.x, rect.y + rect.h + 4);
  ctx.closePath();
  ctx.fillStyle = soot;
  ctx.fill();
  ctx.lineCap = "round";
  for (const pts of parts.cracks) {
    const at = (p: [number, number]): [number, number] => [rect.x + p[0] * s, rect.y + (p[1] / REF) * rect.h];
    const behind = at(pts[0])[1] - burnFront(rect, share, at(pts[0])[0], sec);
    if (behind < 6 * s) continue;
    const glow = clamp(1 - behind / (46 * s), 0.16) * (0.8 + 0.2 * wobble(sec * 3 + pts[0][0])) * (share < 1 ? 1 : 0.5);
    ctx.beginPath();
    pts.forEach((p, i) => (i ? ctx.lineTo(...at(p)) : ctx.moveTo(...at(p))));
    ctx.strokeStyle = `rgba(255, 120, 24, ${glow * 0.55})`;
    ctx.lineWidth = 3.2 * s;
    ctx.stroke();
    ctx.strokeStyle = `rgba(255, 214, 110, ${glow})`;
    ctx.lineWidth = s;
    ctx.stroke();
  }
  if (strength > 0) {
    trace();
    ctx.strokeStyle = `rgba(255, 90, 12, ${0.55 * strength})`;
    ctx.lineWidth = 8 * s;
    ctx.stroke();
    ctx.strokeStyle = `rgba(255, 224, 138, ${strength})`;
    ctx.lineWidth = 2 * s;
    ctx.stroke();
  }
  ctx.restore();
}

/** One flame: fat low down, drawn out into a tip that curls. */
function tongue(ctx: Ctx, cx: number, base: number, height: number, width: number, lean: number, phase: number, sec: number) {
  const left: [number, number][] = [];
  const right: [number, number][] = [];
  for (let k = 0; k <= 26; k++) {
    const u = k / 26;
    const half = width * Math.pow(Math.sin(Math.PI * Math.pow(u, 0.62)), 0.9) * Math.pow(1 - u, 0.55) * (0.55 + 0.45 * (1 - u));
    const sway = lean * Math.pow(u, 1.7) + width * 0.3 * Math.sin(u * 5.2 + phase + sec * 6.0) * u;
    left.push([cx + sway - half, base - height * u]);
    right.push([cx + sway + half, base - height * u]);
  }
  ctx.beginPath();
  left.concat(right.reverse()).forEach(([x, y], i) => (i ? ctx.lineTo(x, y) : ctx.moveTo(x, y)));
  ctx.closePath();
}

const COATS: [number, number, number, [number, string][]][] = [
  [1, 1, 95, [[0, "#ff7a12"], [0.45, "#f4420c"], [1, "#c81e0a"]]],
  [0.66, 0.68, 62, [[0, "#ffd23a"], [0.6, "#ffa51a"], [1, "#ff7a12"]]],
  [0.38, 0.4, 36, [[0, "#fffbe0"], [0.6, "#fff0a0"], [1, "#ffd23a"]]],
];

/** The flames of key `key`, its warmth on what is near, and its sparks. Three coats on the same tongues, each
 *  shorter and narrower, so every flame is hot in its middle. */
export function paintFlames(ctx: Ctx, rect: Rect, key: number, share: number, strength: number, sec: number, inDark: boolean): void {
  if (strength <= 0) return;
  const s = rect.w / REF;
  const parts = partsOf(key);
  const glow = fireGlow(inDark);
  const mid = burnFront(rect, share, rect.x + rect.w / 2, sec);
  const flicker = 0.85 + 0.15 * wobble(sec * 5 + rect.y);
  const spread = glow.spread * s;
  ctx.save();
  ctx.globalCompositeOperation = "lighter";
  const heat = ctx.createRadialGradient(rect.x + rect.w / 2, mid, 0, rect.x + rect.w / 2, mid, spread);
  heat.addColorStop(0, `rgba(255, 176, 32, ${glow.heat * strength * flicker})`);
  heat.addColorStop(0.55, `rgba(255, 106, 16, ${glow.heat * 0.38 * strength * flicker})`);
  heat.addColorStop(1, "rgba(255, 90, 16, 0)");
  ctx.fillStyle = heat;
  ctx.fillRect(rect.x - spread, mid - spread, rect.w + 2 * spread, 2 * spread);
  ctx.restore();
  COATS.forEach(([tall, wide, reach, stops], which) => {
    ctx.save();
    if (!which) {
      ctx.shadowColor = "rgba(255, 96, 16, 0.8)";
      ctx.shadowBlur = (inDark ? 3 : 14) * s;
    }
    for (const f of parts.tongues) {
      const x = rect.x + f.x * s;
      const base = burnFront(rect, share, x, sec) + 8 * s;
      const lick = 0.7 + 0.3 * wobble(sec * f.speed + f.phase);
      const paint = ctx.createLinearGradient(0, base, 0, base - reach * s * strength);
      stops.forEach(([at, colour]) => paint.addColorStop(at, colour));
      ctx.fillStyle = paint;
      tongue(ctx, x, base, f.h * s * tall * strength * lick, f.w * s * wide * (0.9 + 0.1 * lick), (f.lean + 5 * Math.sin(sec * 2.3 + f.phase)) * s * tall, f.phase, sec);
      ctx.fill();
    }
    ctx.restore();
  });
  for (const sp of parts.sparks) {
    const life = ((sec + sp.from) % sp.every) / sp.every;
    const x = rect.x + (sp.x + sp.drift * life + 4 * Math.sin(life * 9 + sp.from)) * s;
    ctx.beginPath();
    ctx.arc(x, burnFront(rect, share, rect.x + sp.x * s, sec) - (14 + sp.rise * life) * s, sp.size * s * (1 - life * 0.5), 0, 6.283);
    ctx.fillStyle = `rgba(255, 214, 106, ${strength * (1 - life) * 0.95})`;
    ctx.fill();
  }
}
