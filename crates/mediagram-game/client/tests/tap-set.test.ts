// Run with `bun test` in crates/mediagram-game/client.
import { expect, test } from "bun:test";
import { clockText, hasLongWord, mayTap, rested, shareLeft } from "../src/ui/tap-set";

test("the clock counts whole seconds down", () => {
  expect([28_000, 27_001, 90_000, 0, -5].map(clockText)).toEqual(["0:28", "0:28", "1:30", "0:00", "0:00"]);
});

test("no second tap goes out while the first is on its way, and every fresh screen re-arms the keys", () => {
  const screen = { step: 3 };
  const next = { step: 4 };
  // the host sends the same step again after a reconnect: the tap was lost, the keys must work
  const again = { step: 3 };
  expect([mayTap(screen, null), mayTap(screen, screen), mayTap(next, screen), mayTap(again, screen)]).toEqual([true, false, true, true]);
});

test("the time bar runs from full to empty and stays inside", () => {
  expect([4_000, 26_500, 49_000, 60_000, 0].map((now) => shareLeft(now, 4_000, 49_000))).toEqual([1, 0.5, 0, 0, 1]);
});

test("a word too long for its key or card is told apart, so it is set smaller", () => {
  expect(["Marvel", "Feuerwehrmann Sam", "Die Eiskönigin", "Auf der Straße"].map((text) => hasLongWord(text, 9))).toEqual([false, true, true, false]);
});

test("a new name's keys rest for a moment, so the second tap of a double tap places nothing unseen", () => {
  expect([rested(10_000, 10_000), rested(10_399, 10_000), rested(10_400, 10_000), rested(12_000, 10_000)]).toEqual([false, false, true, true]);
});
