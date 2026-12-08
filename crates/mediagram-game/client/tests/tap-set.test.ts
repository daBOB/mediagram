// Run with `bun test` in crates/mediagram-game/client.
import { expect, test } from "bun:test";
import { clockText, hasLongWord, mayTap, shareLeft } from "../src/ui/tap-set";

test("the clock counts whole seconds down", () => {
  expect([28_000, 27_001, 90_000, 0, -5].map(clockText)).toEqual(["0:28", "0:28", "1:30", "0:00", "0:00"]);
});

test("no second tap goes out while the first is on its way", () => {
  expect([mayTap(3, null), mayTap(3, 3), mayTap(4, 3)]).toEqual([true, false, true]);
});

test("the time bar runs from full to empty and stays inside", () => {
  expect([4_000, 26_500, 49_000, 60_000, 0].map((now) => shareLeft(now, 4_000, 49_000))).toEqual([1, 0.5, 0, 0, 1]);
});

test("a word too long for its key or card is told apart, so it is set smaller", () => {
  expect(["Marvel", "Feuerwehrmann Sam", "Die Eiskönigin", "Auf der Straße"].map((text) => hasLongWord(text, 9))).toEqual([false, true, true, false]);
});
