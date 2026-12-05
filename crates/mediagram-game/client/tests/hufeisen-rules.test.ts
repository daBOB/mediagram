import { expect, test } from "bun:test";
import { HufeisenRules, POST, THROWS } from "../src/tv/spielwiese/hufeisen-rules";
import type { PadState } from "../src/tv/spielwiese/pad-state";

type T = { player: number; strength: number; angle: number };
/** Test double: only `takeThrows` is read, and each batch is handed out once. */
const pads = (...batches: T[][]) =>
  ({
    takeThrows: () => (batches.shift() ?? []).map((t) => ({ player: t.player, at: 0, throw: { strength: t.strength, angle: t.angle } })),
  }) as unknown as PadState;
const throwAll = (r: HufeisenRules, ...t: T[]) => r.step(0.1, pads(t), 0);

test("strength_and_angle_place_the_shoe", () => {
  const r = new HufeisenRules([1]);
  throwAll(r, { player: 1, strength: 8 / 12, angle: 0 });
  expect(r.shoes(1)[0].x).toBeCloseTo(0);
  expect(r.shoes(1)[0].y).toBeCloseTo(8);
  expect(r.distances(1)[0]).toBe(0); // dead on the post is a ringer
  throwAll(r, { player: 1, strength: 1, angle: 1 }); // 12 m at 25 degrees to the right
  const a = (25 * Math.PI) / 180;
  expect(r.shoes(1)[1].x).toBeCloseTo(12 * Math.sin(a));
  expect(r.shoes(1)[1].y).toBeCloseTo(12 * Math.cos(a));
  expect(r.distances(1)[1]).toBeCloseTo(Math.hypot(12 * Math.sin(a), 12 * Math.cos(a) - POST));
  throwAll(r, { player: 1, strength: 0.5, angle: -1 }); // left is negative x
  expect(r.shoes(1)[2].x).toBeLessThan(0);
});

test("a_ringer_counts_zero", () => {
  const r = new HufeisenRules([1, 2]);
  // 0.1 m short of the post: inside 0.15 m
  throwAll(r, { player: 1, strength: 7.9 / 12, angle: 0 }, { player: 2, strength: 7.8 / 12, angle: 0 });
  expect(r.distances(1)[0]).toBe(0);
  expect(r.distances(2)[0]).toBeCloseTo(0.2);
});

test("a_fourth_throw_is_ignored", () => {
  const r = new HufeisenRules([1]);
  for (let i = 0; i < THROWS; i++) throwAll(r, { player: 1, strength: 0, angle: 0 });
  throwAll(r, { player: 1, strength: 8 / 12, angle: 0 });
  expect(r.shoes(1).length).toBe(THROWS);
  expect(r.total(1)).toBeCloseTo(THROWS * POST);
});

test("missing_throws_cost_eight_metres", () => {
  const r = new HufeisenRules([1, 2]);
  throwAll(r, { player: 1, strength: 8 / 12, angle: 0 });
  expect(r.total(1)).toBeCloseTo(2 * POST);
  expect(r.total(2)).toBeCloseTo(3 * POST);
  expect(r.places()).toEqual([[1], [2]]);
});

test("fewest_metres_wins", () => {
  const r = new HufeisenRules([1, 2, 3, 4]);
  const near = { strength: 7 / 12, angle: 0 }; // 1 m short
  const far = { strength: 4 / 12, angle: 0 }; // 4 m short
  for (let i = 0; i < 3; i++) throwAll(r, { player: 1, ...far }, { player: 2, ...near }, { player: 3, ...near });
  // player 4 never throws; players 2 and 3 tie
  expect(r.places()).toEqual([[2, 3], [1], [4]]);
});

test("a_stranger_s_throw_is_ignored", () => {
  const r = new HufeisenRules([1]);
  throwAll(r, { player: 9, strength: 1, angle: 0 });
  expect(r.shoes(9)).toEqual([]);
  expect(r.places()).toEqual([[1]]);
});
