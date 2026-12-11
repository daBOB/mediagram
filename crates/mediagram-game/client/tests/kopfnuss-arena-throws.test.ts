// Run with `bun test kopfnuss-arena-throws` in crates/mediagram-game/client.
import { expect, test } from "bun:test";
import { FLIGHT_MS, arcPoint, flightOf, wornAt } from "../src/tv/kopfnuss/arena-throws";
import { FIRST_HIT_MS, HIT_STEP_MS } from "../src/tv/kopfnuss/kopfnuss-sound-cues";

const hits = [
  { from: 1, to: 2, play: "glibber" as const },
  { from: 4, to: 2, play: "eiszeit" as const },
  { from: 3, to: 4, play: "eiszeit" as const },
];

test("each throw leaves when its sound plays and lands a moment later, one after the other", () => {
  expect(flightOf(0, FIRST_HIT_MS - 1)).toBeNull();
  expect(flightOf(0, FIRST_HIT_MS)).toBe(0);
  expect(flightOf(0, FIRST_HIT_MS + FLIGHT_MS / 2)).toBeCloseTo(0.5);
  expect(flightOf(0, FIRST_HIT_MS + FLIGHT_MS)).toBe(1);
  expect(flightOf(1, FIRST_HIT_MS + FLIGHT_MS)).toBeNull();
  expect(flightOf(1, FIRST_HIT_MS + HIT_STEP_MS)).toBe(0);
});

test("a throw flies in a bow from the thrower's head to the head of whoever it is meant for", () => {
  const [from, to] = [[-3, 1.6, 2] as const, [5, 1.6, 2] as const];
  expect(arcPoint(from, to, 0)).toEqual([-3, 1.6, 2]);
  expect(arcPoint(from, to, 1)).toEqual([5, 1.6, 2]);
  const [x, y] = arcPoint(from, to, 0.5);
  expect(x).toBeCloseTo(1);
  expect(y).toBeGreaterThan(3);
});

test("a hit character wears the power play from the moment it lands", () => {
  const landed = (ms: number) => [...wornAt(hits, ms)].map(([id, plays]) => [id, plays]);
  expect(landed(FIRST_HIT_MS + FLIGHT_MS - 1)).toEqual([]);
  expect(landed(FIRST_HIT_MS + FLIGHT_MS)).toEqual([[2, ["glibber"]]]);
  // two on one character are both worn, and the same kind twice is worn once
  const twice = [...hits, { from: 1, to: 4, play: "eiszeit" as const }];
  expect([...wornAt(twice, 60_000)].map(([id, plays]) => [id, plays])).toEqual([[2, ["glibber", "eiszeit"]], [4, ["eiszeit"]]]);
});
