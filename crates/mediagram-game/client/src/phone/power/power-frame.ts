// One frame of the answer area. The buttons are drawn flat first; with a working graphics layer its picture of
// them under the looks is copied onto the visible canvas, else the flat covers are drawn there. Slime flows
// back here too, so what is drawn is what the double tap is judged on.

import type { GlLayer, Mask } from "./gl-layer";
import { lightRadius, slimeBackMs } from "./power-rules";
import { drawButtons, drawFlatCovers, fireShare, loadOf, type Scene } from "./power-scene";
import type { WipeMask } from "./wipe-mask";

/** The graphics layer and the offscreen canvas it draws on. */
export type GlTarget = { layer: Pick<GlLayer, "lost" | "draw">; canvas: HTMLCanvasElement };

const mask = (m: WipeMask | null, now: number, backMs: number): Mask | null =>
  m && { cols: m.cols, rows: m.rows, bytes: m.bytes(now, backMs) };

/** Paints `scene` on the visible `target` canvas, `w`×`h` device pixels. `flat` is the offscreen canvas the
 *  buttons are drawn on for the graphics layer. Before the answers open nothing is on the buttons. */
export function paintFrame(target: HTMLCanvasElement, gl: GlTarget | null, flat: HTMLCanvasElement, scene: Scene, open: boolean, w: number, h: number) {
  const live = gl && !gl.layer.lost ? gl : null;
  for (const c of live ? [target, flat, live.canvas] : [target]) if (c.width !== w || c.height !== h) [c.width, c.height] = [w, h];
  const out = target.getContext("2d");
  const ctx = live ? flat.getContext("2d") : out;
  if (!out || !ctx) return;
  ctx.clearRect(0, 0, w, h);
  const slime = loadOf(scene.loads, "glibber");
  const backMs = slime ? slimeBackMs(slime.count) : Infinity;
  scene.state.slime?.refill(scene.now, backMs);
  ctx.globalAlpha = open ? 1 : 0.5;
  drawButtons(ctx, w, h, scene);
  ctx.globalAlpha = 1;
  if (!live) {
    if (open) drawFlatCovers(ctx, w, h, scene);
    return;
  }
  const dark = loadOf(scene.loads, "lichtkegel");
  live.layer.draw(flat, {
    frost: open ? mask(scene.state.frost, scene.now, Infinity) : null,
    slime: open ? mask(scene.state.slime, scene.now, backMs) : null,
    fire: open && loadOf(scene.loads, "lauffeuer") ? fireShare(scene) : -1,
    dark: open && !!dark,
    light: dark && scene.light ? [scene.light[0], scene.light[1], lightRadius(w, dark.count) / h] : null,
    time: (scene.now - scene.opensAt) / 1000,
  });
  out.clearRect(0, 0, w, h);
  out.drawImage(live.canvas, 0, 0, w, h);
}
