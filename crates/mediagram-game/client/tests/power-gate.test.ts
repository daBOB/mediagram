import { expect, test } from "bun:test";
import type { PowerLoad } from "../src/protocol/PowerLoad";
import { freed, type PowerState } from "../src/phone/power/power-gate";
import { Ice } from "../src/phone/power/ice";
import { ICE_REST_MS, ICE_TAPS, ropesFor, type Rect } from "../src/phone/power/power-rules";
import { WipeMask } from "../src/phone/power/wipe-mask";

const rects: Rect[] = [
  { x: 0, y: 0, w: 0.5, h: 0.5 },
  { x: 0.5, y: 0, w: 0.5, h: 0.5 },
  { x: 0, y: 0.5, w: 0.5, h: 0.5 },
  { x: 0.5, y: 0.5, w: 0.5, h: 0.5 },
];
const load = (play: PowerLoad["play"], burns_at: number | null = null): PowerLoad => ({ play, count: 1, burns_at });
const state = (over: Partial<PowerState> = {}): PowerState => ({ rects, ropes: [], cut: new Set(), cutAt: new Map(), ice: null, slime: null, ...over });

/** Ice of `layers` on four keys, with `taps` taps on key 0, the last of them at time `at`. */
function tapped(layers: number, taps: number, at = 0): Ice {
  const ice = new Ice(4, layers);
  for (let i = 0; i < taps; i++) ice.tap(0, at, [0.25, 0.25]);
  return ice;
}

/** Rubs `rows` bands of a 10×10 mask across the left half, where button 0 sits. */
function rubbed(rows: number): WipeMask {
  const m = new WipeMask(10, 10, 1);
  for (let r = 0; r < rows; r++) {
    m.lift();
    m.rub([0, r / 10 + 0.05], [0.5, r / 10 + 0.05], 0.04, 0);
  }
  return m;
}

test("under slime a button counts as freed at 60 %", () => {
  expect(freed(0, [load("glibber")], state({ slime: rubbed(3) }), 0)).toBe(true);
  expect(freed(0, [load("glibber")], state({ slime: rubbed(2) }), 0)).toBe(false);
  expect(freed(1, [load("glibber")], state({ slime: rubbed(5) }), 0)).toBe(false);
});

test("a key under ice is freed once its last layer has broken", () => {
  expect(freed(0, [load("eiszeit")], state({ ice: tapped(1, ICE_TAPS - 1) }), 9999)).toBe(false);
  expect(freed(0, [load("eiszeit")], state({ ice: tapped(1, ICE_TAPS) }), 9999)).toBe(true);
  expect(freed(1, [load("eiszeit")], state({ ice: tapped(1, ICE_TAPS) }), 9999)).toBe(false);
});

test("taps do not answer right after the ice breaks", () => {
  const ice = tapped(1, ICE_TAPS, 5000);
  expect(freed(0, [load("eiszeit")], state({ ice }), 5000 + ICE_REST_MS - 1)).toBe(false);
  expect(freed(0, [load("eiszeit")], state({ ice }), 5000 + ICE_REST_MS)).toBe(true);
});

test("with goo on the ice there is nothing to rub", () => {
  const both = [load("eiszeit"), load("glibber")];
  expect(freed(0, both, state({ ice: tapped(1, ICE_TAPS) }), 9999)).toBe(true);
  expect(freed(0, both, state({ ice: tapped(1, 3) }), 9999)).toBe(false);
});

test("freed needs every rope over the button cut", () => {
  const ropes = ropesFor(1, 0, rects);
  const mine = ropes.flatMap((r, i) => (r.button === 0 ? [i] : []));
  expect(freed(0, [load("verschnuert")], state({ ropes, cut: new Set([mine[0]]) }), 0)).toBe(false);
  expect(freed(0, [load("verschnuert")], state({ ropes, cut: new Set(mine) }), 0)).toBe(true);
});

test("a burnt button is never freed", () => {
  expect(freed(0, [load("lauffeuer", 1000)], state(), 999)).toBe(true);
  expect(freed(0, [load("lauffeuer", 1000)], state(), 1000)).toBe(false);
});

test("under Lichtkegel alone every unburnt button is freed", () => {
  expect([0, 1, 2, 3].every((b) => freed(b, [load("lichtkegel")], state(), 0))).toBe(true);
});

test("slime that flowed back locks the button again", () => {
  const slime = rubbed(5);
  expect(freed(0, [load("glibber")], state({ slime }), 100)).toBe(true);
  expect(freed(0, [load("glibber")], state({ slime }), 2000)).toBe(false);
});
