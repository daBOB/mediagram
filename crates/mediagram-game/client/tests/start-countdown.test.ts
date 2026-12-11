// Run with `bun test` in crates/mediagram-game/client.
import { expect, test } from "bun:test";
import { countdownNumber } from "../src/ui/countdown-number";

test("a countdown of three seconds shows 3, 2 and 1", () => {
  expect(countdownNumber(4000, 1000)).toBe(3);
  expect(countdownNumber(4000, 1001)).toBe(3);
  expect(countdownNumber(4000, 2000)).toBe(2);
  expect(countdownNumber(4000, 2999)).toBe(2);
  expect(countdownNumber(4000, 3000)).toBe(1);
  expect(countdownNumber(4000, 3999)).toBe(1);
});

test("it never shows less than 1, also when the game's first view is late", () => {
  expect(countdownNumber(4000, 4000)).toBe(1);
  expect(countdownNumber(4000, 4800)).toBe(1);
});
