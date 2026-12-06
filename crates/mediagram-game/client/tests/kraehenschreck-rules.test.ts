import { expect, test } from "bun:test";
import { PAD } from "../src/phone/pad/pad-buttons";
import { KraehenschreckRules, LIFETIME, RADIUS } from "../src/tv/spielwiese/kraehenschreck-rules";
import type { PadFrame, PadState } from "../src/tv/spielwiese/pad-state";

/** Test double for the input: only `latest` is ever read. */
const pads = (frames: Record<number, Partial<PadFrame>>) =>
  ({ latest: (p: number) => ({ x: 0, y: 0, buttons: 0, at: 0, ...frames[p] }) }) as unknown as PadState;

const scored = (r: KraehenschreckRules, id: number) => r.players.find((p) => p.id === id)!.crows;
const aimAt = (r: KraehenschreckRules, extra: Partial<PadFrame> = {}) => ({
  x: r.crows[0].x,
  y: r.crows[0].y,
  buttons: PAD.fire,
  ...extra,
});

test("a_shot_on_a_crow_scores", () => {
  const r = new KraehenschreckRules([1], 3);
  const out = r.step(0.01, pads({ 1: aimAt(r) }), 0);
  expect(scored(r, 1)).toBe(1);
  expect(out).toEqual([{ player: 1, kind: "hit" }]);
});

test("a_shot_at_nothing_is_a_miss", () => {
  const r = new KraehenschreckRules([1], 3);
  const c = r.crows[0];
  const out = r.step(0.01, pads({ 1: { x: c.x + RADIUS * 3, y: c.y, buttons: PAD.fire } }), 0);
  expect(scored(r, 1)).toBe(0);
  expect(out).toEqual([{ player: 1, kind: "miss" }]);
});

test("holding_fire_shoots_once", () => {
  const r = new KraehenschreckRules([1], 3);
  const frame = aimAt(r);
  r.step(0.01, pads({ 1: frame }), 0);
  const out = r.step(0.01, pads({ 1: frame }), 0.01);
  expect(out).toEqual([]);
  r.step(0.01, pads({ 1: { buttons: 0 } }), 0.02); // let go...
  const again = r.step(0.01, pads({ 1: { x: 0, y: 0, buttons: PAD.fire } }), 0.03); // ...and press again
  expect(again.length).toBe(1);
});

test("the_earlier_shot_wins_a_shared_crow", () => {
  // player 1 is listed first but fired later: the earlier frame must take the crow
  const r = new KraehenschreckRules([1, 2], 3);
  const out = r.step(0.01, pads({ 1: aimAt(r, { at: 200 }), 2: aimAt(r, { at: 100 }) }), 0);
  expect(scored(r, 2)).toBe(1);
  expect(scored(r, 1)).toBe(0);
  expect(out.find((o) => o.player === 2)?.kind).toBe("hit");
  expect(out.find((o) => o.player === 1)?.kind).toBe("miss");
});

test("a_quiet_phone_does_not_shoot", () => {
  const r = new KraehenschreckRules([1], 3);
  const out = r.step(0.01, pads({ 1: { x: r.crows[0].x, y: r.crows[0].y, buttons: 0 } }), 0);
  expect(out).toEqual([]);
  expect(scored(r, 1)).toBe(0);
});

test("crows_fly_away_and_new_ones_rise", () => {
  const r = new KraehenschreckRules([1], 3);
  const first = r.crows[0];
  for (let t = 0; t < LIFETIME + 0.5; t += 0.1) r.step(0.1, pads({}), t);
  expect(r.crows.includes(first)).toBe(false);
  expect(r.crows.length).toBeGreaterThan(0);
});

test("places_by_crows", () => {
  const r = new KraehenschreckRules([1, 2, 3], 3);
  r.players.find((p) => p.id === 1)!.crows = 2;
  r.players.find((p) => p.id === 2)!.crows = 5;
  r.players.find((p) => p.id === 3)!.crows = 2;
  expect(r.places()).toEqual([[2], [1, 3]]);
});
