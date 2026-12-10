// One frame of the power plays, drawn over the answer keys on a transparent canvas. The keys themselves are
// the page's; this layer only adds what lies on them. The order is what lies on what: burnt parts, slime, ice,
// ropes over those, the dark over everything, and the flames above the dark because they are light.

import type { PowerLoad } from "../../protocol/PowerLoad";
import type { KeyFace } from "./ice-sheets";
import { paintDark } from "./paint-dark";
import { burnFront, fireStrength, paintBurnt, paintFlames } from "./paint-fire";
import { paintIce } from "./paint-ice";
import { paintRopes } from "./paint-ropes";
import { paintSlime } from "./paint-slime";
import { freed, type PowerState } from "./power-gate";
import { burnShare, lightRadius, slimeBackMs, type Rect } from "./power-rules";
import { loadOf } from "./power-scene";

type Ctx = CanvasRenderingContext2D;

/** What a frame is drawn from: the block's size, the keys on it in the same units, the time, what has landed,
 *  what the finger has done, and where the finger is. `dpr` is the canvas's pixels per unit; `faces` is how the
 *  page draws each key, for seeing it through ice. */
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
  faces?: KeyFace[];
};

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
  const goo = loadOf(p.loads, "glibber");
  if (p.state.slime) paintSlime(ctx, p.state.slime, p.w, p.h, p.now, goo ? slimeBackMs(goo.count) : Infinity, sec);
  if (p.state.ice && p.faces) paintIce(ctx, p.state.ice, p.rects, p.faces, p.w, p.h, !!goo, p.now, p.dpr ?? 1);
  paintRopes(ctx, p.state, p.rects, p.w, p.h, p.now / 1000);
  // a key with nothing left on it can be pressed: its rim lights up
  if (p.state.ice || p.state.slime || p.state.ropes.length) {
    p.rects.forEach((r, key) => {
      if (!freed(key, p.loads, p.state, p.now)) return;
      const s = r.w / 163;
      ctx.beginPath();
      ctx.roundRect(r.x - 2 * s, r.y - 2 * s, r.w + 4 * s, r.h + 4 * s, 26 * s);
      ctx.strokeStyle = `rgba(255, 255, 255, ${0.65 + 0.3 * Math.sin(sec * 9)})`;
      ctx.lineWidth = 3.5 * s;
      ctx.stroke();
    });
  }
  if (dark) {
    const fires = strength > 0 ? p.rects.map((r) => ({ x: r.x + r.w / 2, y: burnFront(r, share, r.x + r.w / 2, sec), strength, scale: r.w / 163 })) : [];
    paintDark(ctx, p.w, p.h, p.dpr ?? 1, p.light, lightRadius(p.w, dark.count), fires, sec);
  }
  if (fire) p.rects.forEach((r, key) => paintFlames(ctx, r, key, share, strength, sec, !!dark));
}
