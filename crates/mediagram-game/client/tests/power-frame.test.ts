import { expect, test } from "bun:test";
import { FRAGMENT, type Looks } from "../src/phone/power/gl-layer";
import { paintFrame } from "../src/phone/power/power-frame";
import { buttonRects, type Scene } from "../src/phone/power/power-scene";
import { WipeMask } from "../src/phone/power/wipe-mask";

/** A canvas whose 2D context records every call, as the browser's would receive them. */
function fakeCanvas() {
  const calls: string[] = [];
  const ctx = new Proxy({} as Record<string | symbol, unknown>, {
    get: (t, k) => (k in t ? t[k] : (...args: unknown[]) => (calls.push(String(k)), String(k).startsWith("create") ? { addColorStop() {} } : args)),
    set: (t, k, v) => ((t[k] = v), true),
  });
  const canvas = { width: 0, height: 0, getContext: () => ctx } as unknown as HTMLCanvasElement;
  return { canvas, calls };
}

const options = ["Gelb", "Blau", "Rot", "Lila"].map((label, i) => ({ label, color: (["blue", "orange", "yellow", "pink"] as const)[i] }));
const loads = [{ play: "eiszeit" as const, count: 1, burns_at: null }];
const scene = (): Scene => ({
  options,
  loads,
  state: { rects: buttonRects(4, loads, 1000), ropes: [], cut: new Set(), frost: new WipeMask(4, 4, 1), slime: null },
  opensAt: 1000,
  now: 4000,
  light: null,
  picked: null,
});

test("a lost graphics layer draws the flat covers on the visible canvas", () => {
  const target = fakeCanvas();
  const drawn: Looks[] = [];
  const gl = { layer: { lost: true, draw: (_: HTMLCanvasElement, l: Looks) => void drawn.push(l) }, canvas: fakeCanvas().canvas };
  paintFrame(target.canvas, gl, fakeCanvas().canvas, scene(), true, 390, 600);
  expect(drawn).toEqual([]);
  expect(target.calls).toContain("fillText");
  expect(target.calls).toContain("fillRect");
});

test("a working graphics layer shows its picture on the visible canvas, timed from the question", () => {
  const target = fakeCanvas();
  const drawn: Looks[] = [];
  const glCanvas = fakeCanvas().canvas;
  const gl = { layer: { lost: false, draw: (_: HTMLCanvasElement, l: Looks) => void drawn.push(l) }, canvas: glCanvas };
  paintFrame(target.canvas, gl, fakeCanvas().canvas, scene(), true, 390, 600);
  expect(drawn.length).toBe(1);
  expect(drawn[0].time).toBe(3);
  expect(target.calls).toContain("drawImage");
  expect(target.calls).not.toContain("fillText");
});

test("the shaders ask for high precision where the chip has it", () => {
  expect(FRAGMENT).toContain("#ifdef GL_FRAGMENT_PRECISION_HIGH");
  expect(FRAGMENT).toContain("precision highp float;");
});
