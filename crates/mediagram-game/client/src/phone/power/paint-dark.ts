// Lichtkegel: the answer block is dark, except around the finger. A fire is seen in the dark and lifts a
// little of it right beside itself, no more.

import { fireGlow } from "./paint-fire";

type Ctx = CanvasRenderingContext2D;
/** A fire burning in the dark: where its front is, how strongly it burns, and its key's scale. */
export type Lit = { x: number; y: number; strength: number; scale: number };

let shade: HTMLCanvasElement | null = null;

/** The dark over a block `w`×`h`: a clear hole of `radius` around the finger at `light`, a dim flickering
 *  one around every fire, and the warm rim of the finger's light. */
export function paintDark(ctx: Ctx, w: number, h: number, dpr: number, light: [number, number] | null, radius: number, fires: Lit[], sec: number): void {
  shade ??= document.createElement("canvas");
  const [pw, ph] = [Math.round(w * dpr), Math.round(h * dpr)];
  if (shade.width !== pw || shade.height !== ph) [shade.width, shade.height] = [pw, ph];
  const sh = shade.getContext("2d");
  if (!sh) return;
  sh.setTransform(dpr, 0, 0, dpr, 0, 0);
  sh.globalCompositeOperation = "source-over";
  sh.clearRect(0, 0, w, h);
  sh.beginPath();
  sh.roundRect(0, 0, w, h, Math.min(w, h) * 0.08);
  sh.fillStyle = "#070a17";
  sh.fill();
  sh.globalCompositeOperation = "destination-out";
  const glow = fireGlow(true);
  for (const fire of fires) {
    const reach = glow.reach * fire.scale;
    const lit = (glow.lift + 0.03 * Math.sin(sec * 7.8 + fire.x)) * Math.min(1, fire.strength * 1.5);
    const hole = sh.createRadialGradient(fire.x, fire.y, 0, fire.x, fire.y, reach);
    hole.addColorStop(0, `rgba(0, 0, 0, ${lit})`);
    hole.addColorStop(0.5, `rgba(0, 0, 0, ${lit * 0.55})`);
    hole.addColorStop(1, "rgba(0, 0, 0, 0)");
    sh.fillStyle = hole;
    sh.fillRect(fire.x - reach, fire.y - reach, 2 * reach, 2 * reach);
  }
  if (light) {
    // sharp in its middle, soft at its rim
    const hole = sh.createRadialGradient(light[0], light[1], radius * 0.66, light[0], light[1], radius);
    hole.addColorStop(0, "rgba(0, 0, 0, 1)");
    hole.addColorStop(1, "rgba(0, 0, 0, 0)");
    sh.fillStyle = hole;
    sh.fillRect(light[0] - radius, light[1] - radius, 2 * radius, 2 * radius);
  }
  ctx.drawImage(shade, 0, 0, w, h);
  if (!light) return;
  ctx.beginPath();
  ctx.arc(light[0], light[1], radius * 0.9, 0, 6.283);
  ctx.strokeStyle = "rgba(255, 236, 170, 0.25)";
  ctx.lineWidth = Math.max(2, radius * 0.07);
  ctx.stroke();
}
