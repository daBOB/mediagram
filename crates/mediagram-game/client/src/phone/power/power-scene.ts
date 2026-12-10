// The answer area under power plays, drawn on one canvas: the buttons where they sit (somewhere else in the
// dark), the fire charring them, the uncut ropes, and, when the phone has no WebGL, flat covers for frost,
// slime and the dark. With WebGL the covers come from the shaders instead (`gl-layer.ts`).

import type { ChoiceOption } from "../../protocol/ChoiceOption";
import type { PowerLoad } from "../../protocol/PowerLoad";
import type { PowerPlay } from "../../protocol/PowerPlay";
import { ANSWER_MARKS } from "../../ui/answers";
import type { PowerState } from "./power-gate";
import { burnShare, darkCells, lightRadius, type Rect } from "./power-rules";
import type { WipeMask } from "./wipe-mask";

const COLORS: Record<string, string> = { blue: "#2c6bed", orange: "#f2862e", yellow: "#f6c731", pink: "#e5487f" };
const INK = "#0c2a22";

export type Scene = {
  options: ChoiceOption[];
  loads: PowerLoad[];
  state: PowerState;
  opensAt: number;
  now: number;
  /** Where the finger is, in answer-area units, while it touches. */
  light: [number, number] | null;
  picked: number | null;
};

export const loadOf = (loads: PowerLoad[], play: PowerPlay) => loads.find((l) => l.play === play);

/** Where the buttons sit: a 2×2 grid as on the TV, or cells of a 3×3 grid in the dark. */
export function buttonRects(n: number, loads: PowerLoad[], opensAt: number): Rect[] {
  const pad = 0.015;
  if (loadOf(loads, "lichtkegel")) {
    return darkCells(opensAt).slice(0, n).map((c) => ({ x: (c % 3) / 3 + pad, y: Math.floor(c / 3) / 3 + pad, w: 1 / 3 - 2 * pad, h: 1 / 3 - 2 * pad }));
  }
  return [...Array(n).keys()].map((i) => ({ x: (i % 2) / 2 + pad, y: Math.floor(i / 2) / 2 + pad, w: 0.5 - 2 * pad, h: 0.5 - 2 * pad }));
}

/** The fire's share of the way to burnt down, 0 without Lauffeuer or before the answers open. */
export function fireShare(scene: Scene): number {
  const fire = loadOf(scene.loads, "lauffeuer");
  return fire?.burns_at != null ? burnShare(scene.opensAt, fire.burns_at, scene.now) : 0;
}

function roundRect(ctx: CanvasRenderingContext2D, x: number, y: number, w: number, h: number, r: number) {
  ctx.beginPath();
  ctx.roundRect(x, y, w, h, r);
}

/** The buttons, charred by the fire, with their uncut ropes. */
export function drawButtons(ctx: CanvasRenderingContext2D, w: number, h: number, scene: Scene): void {
  const burn = fireShare(scene);
  scene.state.rects.forEach((r, i) => {
    const o = scene.options[i];
    if (!o) return;
    const [x, y, bw, bh] = [r.x * w, r.y * h, r.w * w, r.h * h];
    roundRect(ctx, x, y, bw, bh, Math.min(bw, bh) * 0.12);
    ctx.fillStyle = burn >= 1 ? "#3b3430" : COLORS[o.color];
    ctx.globalAlpha = scene.picked !== null && scene.picked !== i ? 0.35 : 1;
    ctx.fill();
    if (burn > 0 && burn < 1) {
      ctx.fillStyle = `rgba(40, 20, 10, ${0.6 * burn})`;
      ctx.fill();
    }
    ctx.fillStyle = burn >= 1 ? "#6b625c" : INK;
    ctx.font = `700 ${Math.round(bh * 0.13)}px system-ui, sans-serif`;
    ctx.fillText(ANSWER_MARKS[o.color], x + bw * 0.08, y + bh * 0.2);
    ctx.font = `800 ${Math.round(bh * 0.16)}px system-ui, sans-serif`;
    ctx.fillText(o.label, x + bw * 0.08, y + bh * 0.88, bw * 0.84);
    ctx.globalAlpha = 1;
  });
  drawRopes(ctx, w, h, scene);
}

/** Twisted ropes: a dark strand with lighter twists on it, and a knot where two of a button's ropes cross. */
function drawRopes(ctx: CanvasRenderingContext2D, w: number, h: number, scene: Scene): void {
  const { ropes, cut } = scene.state;
  const thick = Math.max(7, w * 0.026);
  ctx.lineCap = "round";
  ropes.forEach((rope, i) => {
    if (cut.has(i)) return;
    for (const [color, width, dash] of [["#5c3714", thick, []], ["#b98446", thick * 0.55, [thick * 0.7, thick * 0.7]]] as const) {
      ctx.beginPath();
      ctx.moveTo(rope.a[0] * w, rope.a[1] * h);
      ctx.lineTo(rope.b[0] * w, rope.b[1] * h);
      ctx.strokeStyle = color;
      ctx.lineWidth = width;
      ctx.setLineDash([...dash]);
      ctx.stroke();
    }
  });
  ctx.setLineDash([]);
  scene.state.rects.forEach((r, b) => {
    const whole = ropes.filter((rope, i) => rope.button === b && !cut.has(i));
    if (whole.length < 2) return;
    ctx.beginPath();
    ctx.arc((r.x + r.w / 2) * w, (r.y + r.h / 2) * h, thick * 1.3, 0, Math.PI * 2);
    ctx.fillStyle = "#7a4a1e";
    ctx.fill();
    ctx.strokeStyle = "#3d2409";
    ctx.lineWidth = thick * 0.3;
    ctx.stroke();
  });
}

function drawMask(ctx: CanvasRenderingContext2D, w: number, h: number, mask: WipeMask, rgb: string, alpha: number) {
  const [cw, ch] = [w / mask.cols, h / mask.rows];
  for (let i = 0; i < mask.cols * mask.rows; i++) {
    const cover = mask.cover(i);
    if (cover <= 0) continue;
    ctx.fillStyle = `rgba(${rgb}, ${alpha * Math.min(1, cover)})`;
    ctx.fillRect((i % mask.cols) * cw, Math.floor(i / mask.cols) * ch, cw + 0.5, ch + 0.5);
  }
}

/** Flat covers for a phone without WebGL: the fire as a rising glow, slime, frost and the dark. */
export function drawFlatCovers(ctx: CanvasRenderingContext2D, w: number, h: number, scene: Scene): void {
  const burn = fireShare(scene);
  if (burn > 0) {
    const g = ctx.createLinearGradient(0, h, 0, h * (1 - burn));
    g.addColorStop(0, "rgba(255, 120, 20, 0.85)");
    g.addColorStop(1, "rgba(255, 200, 40, 0)");
    ctx.fillStyle = g;
    ctx.fillRect(0, h * (1 - burn), w, h * burn);
  }
  if (scene.state.slime) drawMask(ctx, w, h, scene.state.slime, "70, 190, 60", 0.95);
  const ice = scene.state.ice;
  scene.state.rects.forEach((r, b) => {
    const left = ice?.left(b) ?? 0;
    if (!left) return;
    ctx.fillStyle = `rgba(225, 240, 250, ${Math.min(0.97, 0.55 + 0.2 * left)})`;
    ctx.fillRect(r.x * w, r.y * h, r.w * w, r.h * h);
  });
  const dark = loadOf(scene.loads, "lichtkegel");
  if (!dark) return;
  // Through the fire every button shows: the dark only dims it.
  const night = loadOf(scene.loads, "lauffeuer") ? 0.35 : 1;
  if (scene.light) {
    // Clear around the finger, black beyond: a radial gradient keeps its last colour past its edge.
    const [lx, ly, r] = [scene.light[0] * w, scene.light[1] * h, lightRadius(w, dark.count)];
    const g = ctx.createRadialGradient(lx, ly, r * 0.4, lx, ly, r);
    g.addColorStop(0, "rgba(0, 0, 0, 0)");
    g.addColorStop(1, `rgba(0, 0, 0, ${night})`);
    ctx.fillStyle = g;
  } else {
    ctx.fillStyle = `rgba(0, 0, 0, ${night})`;
  }
  ctx.fillRect(0, 0, w, h);
}
