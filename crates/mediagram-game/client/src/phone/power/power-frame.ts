// One frame of the answer area: the buttons drawn flat, then either the WebGL looks over them or, without
// WebGL, the flat covers. Slime flows back here too, so what is drawn is what the double tap is judged on.

import { GlLayer, type Mask } from "./gl-layer";
import { lightRadius, slimeBackMs } from "./power-rules";
import { drawButtons, drawFlatCovers, fireShare, loadOf, type Scene } from "./power-scene";
import type { WipeMask } from "./wipe-mask";

const mask = (m: WipeMask | null, now: number, backMs: number): Mask | null =>
  m && { cols: m.cols, rows: m.rows, bytes: m.bytes(now, backMs) };

/** Paints `scene` on `target`, `w`×`h` device pixels. `flat` is where the buttons are drawn first: the target
 *  itself without WebGL, an offscreen canvas with it. Before the answers open nothing is on the buttons. */
export function paintFrame(target: HTMLCanvasElement, flat: HTMLCanvasElement, gl: GlLayer | null, scene: Scene, open: boolean, w: number, h: number) {
  for (const c of new Set([target, flat])) if (c.width !== w || c.height !== h) [c.width, c.height] = [w, h];
  const ctx = flat.getContext("2d");
  if (!ctx) return;
  ctx.clearRect(0, 0, w, h);
  const slime = loadOf(scene.loads, "glibber");
  const backMs = slime ? slimeBackMs(slime.count) : Infinity;
  scene.state.slime?.refill(scene.now, backMs);
  ctx.globalAlpha = open ? 1 : 0.5;
  drawButtons(ctx, w, h, scene);
  ctx.globalAlpha = 1;
  if (!gl) {
    if (open) drawFlatCovers(ctx, w, h, scene);
    return;
  }
  const dark = loadOf(scene.loads, "lichtkegel");
  gl.draw(flat, {
    frost: open ? mask(scene.state.frost, scene.now, Infinity) : null,
    slime: open ? mask(scene.state.slime, scene.now, backMs) : null,
    fire: open && loadOf(scene.loads, "lauffeuer") ? fireShare(scene) : -1,
    dark: open && !!dark,
    light: dark && scene.light ? [scene.light[0], scene.light[1], lightRadius(w, dark.count) / h] : null,
    time: performance.now() / 1000,
  });
}
