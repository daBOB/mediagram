// One frame of the power plays, drawn over the answer keys on a transparent canvas. The keys themselves are
// the page's; this layer only adds what lies on them. The order is what lies on what: burnt parts, slime, ice,
// ropes over those, the dark over everything, and the flames above the dark because they are light.

import type { PowerLoad } from "../../protocol/PowerLoad";
import { paintDark } from "./paint-dark";
import { burnFront, fireStrength, paintBurnt, paintFlames } from "./paint-fire";
import { paintRopes } from "./paint-ropes";
import type { PowerState } from "./power-gate";
import { burnShare, lightRadius, type Rect } from "./power-rules";
import { loadOf } from "./power-scene";

type Ctx = CanvasRenderingContext2D;

/** What a frame is drawn from: the block's size, the keys on it in the same units, the time, what has landed,
 *  what the finger has done, and where the finger is. `dpr` is the canvas's pixels per unit. */
export type Painted = {
  w: number;
  h: number;
  dpr?: number;
  rects: Rect[];
  now: number;
  opensAt: number;
  loads: PowerLoad[];
  state: PowerState;
  light: [number, number] | null;
};

/** Slime as flat cells of the wipe mask. */
function flatSlime(ctx: Ctx, p: Painted) {
  const mask = p.state.slime;
  if (!mask) return;
  const [cw, ch] = [p.w / mask.cols, p.h / mask.rows];
  for (let i = 0; i < mask.cols * mask.rows; i++) {
    const cover = mask.cover(i);
    if (cover <= 0) continue;
    ctx.fillStyle = `rgba(70, 190, 60, ${0.95 * Math.min(1, cover)})`;
    ctx.fillRect((i % mask.cols) * cw, Math.floor(i / mask.cols) * ch, cw + 0.5, ch + 0.5);
  }
}

/** Ice as a flat cover on every key that still has some. */
function flatIce(ctx: Ctx, p: Painted) {
  p.rects.forEach((r, key) => {
    const left = p.state.ice?.left(key) ?? 0;
    if (!left) return;
    ctx.fillStyle = `rgba(225, 240, 250, ${Math.min(0.97, 0.55 + 0.2 * left)})`;
    ctx.fillRect(r.x, r.y, r.w, r.h);
  });
}

export function paint(ctx: Ctx, p: Painted): void {
  ctx.clearRect(0, 0, p.w, p.h);
  // before the answers open nothing lies on the keys
  if (p.now < p.opensAt) return;
  const sec = (p.now - p.opensAt) / 1000;
  const fire = loadOf(p.loads, "lauffeuer");
  const dark = loadOf(p.loads, "lichtkegel");
  const share = fire?.burns_at != null ? burnShare(p.opensAt, fire.burns_at, p.now) : 0;
  const strength = fire ? fireStrength(sec, share) : 0;
  if (fire) p.rects.forEach((r, key) => paintBurnt(ctx, r, key, share, strength, sec));
  flatSlime(ctx, p);
  flatIce(ctx, p);
  paintRopes(ctx, p.state, p.rects, p.w, p.h, p.now / 1000);
  if (dark) {
    const fires = strength > 0 ? p.rects.map((r) => ({ x: r.x + r.w / 2, y: burnFront(r, share, r.x + r.w / 2, sec), strength, scale: r.w / 163 })) : [];
    paintDark(ctx, p.w, p.h, p.dpr ?? 1, p.light, lightRadius(p.w, dark.count), fires, sec);
  }
  if (fire) p.rects.forEach((r, key) => paintFlames(ctx, r, key, share, strength, sec, !!dark));
}
