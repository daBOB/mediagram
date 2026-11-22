import { expect, test } from "bun:test";
import { PAD } from "../src/phone/pad/pad-buttons";
import type { PadState } from "../src/tv/spielwiese/pad-state";
import { HALF_WIDTH, SeifenkisteRules, TRACK_LENGTH } from "../src/tv/spielwiese/seifenkiste-rules";

type F = { x?: number; buttons?: number };
/** Test double: only `latest` is read; players not listed roll straight. */
const pads = (f: Record<number, F> = {}) =>
  ({ latest: (p: number) => ({ x: f[p]?.x ?? 0, y: 0, buttons: f[p]?.buttons ?? 0, at: 0 }) }) as unknown as PadState;
const run = (r: SeifenkisteRules, secs: number, f: Record<number, F> = {}) => {
  const out = [];
  for (let i = 0; i < secs * 20; i++) out.push(...r.step(0.05, pads(f), 0));
  return out;
};
/** A hill with the bales taken off, so a test sees one effect at a time. */
const clear = (ids: number[]) => {
  const r = new SeifenkisteRules(ids, 1);
  r.bales.length = 0;
  return r;
};

test("the_hill_pulls_the_cart", () => {
  const r = clear([1]);
  run(r, 2);
  const early = r.cart(1).v;
  expect(early).toBeGreaterThan(0);
  expect(r.cart(1).s).toBeGreaterThan(0);
  run(r, 20);
  expect(r.cart(1).v).toBeGreaterThan(early); // still gaining, but drag caps it
  const v = r.cart(1).v;
  run(r, 1);
  expect(r.cart(1).v - v).toBeLessThan(0.5);
});

test("steering_turns_the_cart", () => {
  const r = clear([1, 2, 3]);
  run(r, 3, { 1: { x: 1 }, 2: { x: -1 } });
  expect(r.cart(1).d).toBeGreaterThan(0.5);
  expect(r.cart(2).d).toBeLessThan(-0.5);
  expect(r.cart(3).d).toBe(0);
});

test("brake_slows_it", () => {
  const r = clear([1, 2]);
  run(r, 6);
  run(r, 2, { 1: { buttons: PAD.brake } });
  expect(r.cart(1).v).toBeLessThan(r.cart(2).v / 2);
});

test("off_the_track_slows_and_bumps", () => {
  const r = clear([1, 2]);
  run(r, 5);
  const before = r.cart(1).v;
  const out = run(r, 4, { 1: { x: 1 } });
  expect(Math.abs(r.cart(1).d)).toBeGreaterThan(HALF_WIDTH);
  expect(out.filter((o) => o.kind === "bump" && o.player === 1).length).toBe(1); // once per excursion
  expect(out.some((o) => o.player === 2)).toBe(false);
  expect(r.cart(1).v).toBeLessThan(before);
  expect(r.cart(1).v).toBeLessThan(r.cart(2).v / 2);
});

test("a_bale_stops_the_cart_and_crashes", () => {
  const r = clear([1]);
  r.bales.push({ s: 40, d: 0 });
  const out = run(r, 10);
  expect(out.filter((o) => o.kind === "crash").length).toBe(1);
  const c = r.cart(1);
  expect(c.s).toBeGreaterThan(40); // rolls on once the stop is over
});

test("finishers_first_then_by_distance", () => {
  const r = clear([1, 2, 3, 4]);
  // cart 1 has crossed the line, 2 is nearly there, 3 further back, 4 is level with 3
  r.cart(1).s = TRACK_LENGTH - 0.1;
  r.cart(2).s = TRACK_LENGTH - 30;
  r.cart(3).s = 100;
  r.cart(4).s = 100;
  r.cart(1).v = 15;
  run(r, 0.2);
  expect(r.cart(1).finishedAt).not.toBeNull();
  expect(r.places()[0]).toEqual([1]);
  expect(r.places()[1]).toEqual([2]);
  expect(r.places().length).toBe(3);
  expect(r.places()[2].sort()).toEqual([3, 4]);
});
