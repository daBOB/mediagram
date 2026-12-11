// Run with `bun test` in crates/mediagram-game/client.
import { expect, test } from "bun:test";
import { servesNewerPage } from "../src/stale-page";

const page = (js: string) => `<!doctype html><head><script type="module" crossorigin src="${js}"></script></head>`;

test("a page reloads only when the box names another script", () => {
  expect(servesNewerPage(page("/assets/index-A1.js"), "/assets/index-A1.js")).toBe(false);
  expect(servesNewerPage(page("/assets/index-B2.js"), "/assets/index-A1.js")).toBe(true);
  expect(servesNewerPage(page("/assets/index-B2.js"), null)).toBe(false); // no script of its own: never reload
});
