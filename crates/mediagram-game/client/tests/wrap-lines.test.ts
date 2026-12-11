// Run with `bun test wrap-lines` in crates/mediagram-game/client.
import { expect, test } from "bun:test";
import { wrapLines } from "../src/ui/wrap-lines";

const wide = (piece: string) => piece.length * 10;

test("a long answer is broken at its words to fit the key", () => {
  expect(wrapLines("Die Vereinigten Staaten von Amerika", 160, wide)).toEqual(["Die Vereinigten", "Staaten von", "Amerika"]);
});

test("a short answer stays on one line, and one long word keeps a line to itself", () => {
  expect(wrapLines("Kanada", 160, wide)).toEqual(["Kanada"]);
  expect(wrapLines("Donaudampfschifffahrtsgesellschaft heute", 160, wide)).toEqual(["Donaudampfschifffahrtsgesellschaft", "heute"]);
  expect(wrapLines("   ", 160, wide)).toEqual([]);
});
