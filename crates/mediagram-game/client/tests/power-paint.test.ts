import { expect, test } from "bun:test";
import { paint, type Painted } from "../src/phone/power/paint";
import { burnFront, fireGlow } from "../src/phone/power/paint-fire";
import { ropePath } from "../src/phone/power/paint-ropes";
import { buttonRects } from "../src/phone/power/power-scene";

/** A 2D context that records every call, as the browser's would receive them. */
function recorder() {
  const calls: string[] = [];
  const ctx = new Proxy({} as Record<string | symbol, unknown>, {
    get: (t, k) => (k in t ? t[k] : (...args: unknown[]) => (calls.push(String(k)), String(k).startsWith("create") ? { addColorStop() {} } : args)),
    set: (t, k, v) => ((t[k] = v), true),
  });
  return { ctx: ctx as unknown as CanvasRenderingContext2D, calls };
}

const rect = { x: 10, y: 20, w: 163, h: 162 };

test("an unburnt key has its front at its lower edge", () => {
  expect(burnFront(rect, 0, rect.x + 10, 0)).toBeCloseTo(rect.y + rect.h, 0);
});

test("a burnt key has its front at its top", () => {
  expect(burnFront(rect, 1, rect.x + 10, 0)).toBeLessThanOrEqual(rect.y + 2);
});

test("the front climbs as the key burns", () => {
  const at = (share: number) => burnFront(rect, share, rect.x + 80, 1234);
  expect(at(0.25)).toBeGreaterThan(at(0.5));
  expect(at(0.5)).toBeGreaterThan(at(0.75));
});

test("in the dark a fire lifts a tenth of it, close by", () => {
  expect(fireGlow(true)).toMatchObject({ lift: 0.1, reach: 36 });
  expect(fireGlow(false).lift).toBe(0);
});

test("a rope is drawn from its top end to its bottom end", () => {
  const path = ropePath({ button: 0, a: [0.25, 0], b: [0.25, 0.5] }, 400, 300);
  expect(path[0]).toEqual([100, 0]);
  expect(path[path.length - 1]).toEqual([100, 150]);
  expect(path.length).toBeGreaterThan(8);
});

test("nothing is painted before the answers open", () => {
  const { ctx, calls } = recorder();
  const loads = [{ play: "verschnuert" as const, count: 1, burns_at: null }, { play: "lauffeuer" as const, count: 1, burns_at: 7000 }];
  const rects = buttonRects(4, loads, 1000).map((r) => ({ x: r.x * 366, y: r.y * 340, w: r.w * 366, h: r.h * 340 }));
  const scene: Painted = { w: 366, h: 340, rects, now: 900, opensAt: 1000, loads, state: { rects: [], ropes: [], cut: new Set(), cutAt: new Map(), ice: null, slime: null }, light: null };
  paint(ctx, scene);
  expect(calls.filter((c) => c !== "clearRect")).toEqual([]);
});
