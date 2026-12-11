// Run with `bun test` in crates/mediagram-game/client.
import { expect, test } from "bun:test";
import { VERSION, versionLabel } from "../src/version";

test("the home screen names the app and its number, and nothing without one", () => {
  expect(versionLabel("0.243.0")).toBe("Spieltisch 0.243.0");
  expect(versionLabel("")).toBe("");
  // the tests run the page unpacked: no number is written in
  expect(VERSION).toBe("");
});
