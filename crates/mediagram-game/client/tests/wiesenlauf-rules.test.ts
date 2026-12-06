import { expect, test } from "bun:test";
import { PAD } from "../src/phone/pad/pad-buttons";
import { WiesenlaufRules, HALF_FIELD, PICK_RADIUS, SPEED } from "../src/tv/spielwiese/wiesenlauf-rules";
import type { PadFrame, PadState } from "../src/tv/spielwiese/pad-state";

/** Test double for the input: only `latest` is ever read. */
const pads = (frames: Record<number, Partial<PadFrame>>) =>
  ({ latest: (p: number) => ({ x: 0, y: 0, buttons: 0, at: 0, ...frames[p] }) }) as unknown as PadState;

const pos = (r: WiesenlaufRules, id: number) => r.players.find((p) => p.id === id)!;

test("the_stick_moves_the_player", () => {
  const r = new WiesenlaufRules([1], 7);
  const { x, y } = { ...pos(r, 1) };
  r.step(0.5, pads({ 1: { x: 1 } }), 0);
  expect(pos(r, 1).x - x).toBeCloseTo(SPEED * 0.5);
  expect(pos(r, 1).y).toBeCloseTo(y);
  // a full-stick diagonal is no faster than straight ahead
  const d = { ...pos(r, 1) };
  r.step(0.1, pads({ 1: { x: 1, y: 1 } }), 0);
  expect(Math.hypot(pos(r, 1).x - d.x, pos(r, 1).y - d.y)).toBeCloseTo(SPEED * 0.1);
});

test("the_dash_doubles_speed_for_a_moment_then_cools_down", () => {
  const r = new WiesenlaufRules([1], 7);
  const start = pos(r, 1).x;
  const run = { 1: { x: 1, buttons: PAD.a } };
  r.step(0.4, pads(run), 0);
  expect(pos(r, 1).x - start).toBeCloseTo(SPEED * 2 * 0.4);
  const after = pos(r, 1).x;
  r.step(0.5, pads(run), 0); // cooling down: normal speed even with A held
  expect(pos(r, 1).x - after).toBeCloseTo(SPEED * 0.5);
  r.step(1.2, pads({ 1: {} }), 0); // cooldown over (2 s since the dash began)
  const again = pos(r, 1).x;
  r.step(0.1, pads({ 1: { x: -1, buttons: PAD.a } }), 0); // back from the fence side
  expect(again - pos(r, 1).x).toBeCloseTo(SPEED * 2 * 0.1);
});

test("the_fence_holds", () => {
  const r = new WiesenlaufRules([1], 7);
  for (let i = 0; i < 100; i++) r.step(0.1, pads({ 1: { x: 1, y: 1 } }), 0);
  expect(pos(r, 1).x).toBe(HALF_FIELD);
  expect(pos(r, 1).y).toBe(HALF_FIELD);
});

/** Walk the player to the first flower by stick, one small step at a time. */
function walkTo(r: WiesenlaufRules, id: number, f: { x: number; y: number }) {
  const out = [];
  for (let i = 0; i < 400 && r.players.find((p) => p.id === id)!.flowers === 0; i++) {
    const p = pos(r, id);
    const d = Math.hypot(f.x - p.x, f.y - p.y) || 1;
    out.push(...r.step(0.05, pads({ [id]: { x: (f.x - p.x) / d, y: (f.y - p.y) / d } }), 0));
  }
  return out;
}

test("a_flower_goes_to_whoever_reaches_it", () => {
  const r = new WiesenlaufRules([1, 2], 3);
  const target = { ...r.flowers[0] };
  const out = walkTo(r, 2, target);
  expect(pos(r, 2).flowers).toBe(1);
  expect(pos(r, 1).flowers).toBe(0);
  expect(out).toContainEqual({ player: 2, kind: "hit" });
  expect(out.some((o) => o.player === 1)).toBe(false);
  expect(r.flowers.length).toBe(WiesenlaufRules.FLOWERS); // the picked one grew back elsewhere
  expect(Math.hypot(pos(r, 2).x - target.x, pos(r, 2).y - target.y)).toBeLessThanOrEqual(PICK_RADIUS + 1e-9);
});

test("the_same_seed_gives_the_same_flowers", () => {
  const a = new WiesenlaufRules([1, 2], 42);
  const b = new WiesenlaufRules([1, 2], 42);
  const c = new WiesenlaufRules([1, 2], 43);
  expect(a.flowers).toEqual(b.flowers);
  expect(a.flowers).not.toEqual(c.flowers);
  walkTo(a, 1, a.flowers[0]);
  walkTo(b, 1, b.flowers[0]);
  expect(a.flowers).toEqual(b.flowers);
});

test("places_by_flowers_with_ties_grouped", () => {
  const r = new WiesenlaufRules([1, 2, 3, 4], 5);
  expect(r.places()).toEqual([[1, 2, 3, 4]]);
  walkTo(r, 3, r.flowers[0]);
  expect(r.places()).toEqual([[3], [1, 2, 4]]);
  walkTo(r, 1, r.flowers[0]);
  expect(r.places()).toEqual([[1, 3], [2, 4]]);
});
