import { afterEach, beforeEach, expect, test } from "bun:test";
import { browserEnvironment, type Node } from "./support/player-environment";
import { descendants } from "./support/browser-application";
import { HELD_LABEL, offlineBadge } from "../public/lib/catalog/set-badge.js";
import { catalogSet } from "./support/catalog-set";

let env: ReturnType<typeof browserEnvironment>;
beforeEach(() => { env = browserEnvironment(); });
afterEach(() => env.restore());

test("a title held in full wears the downloaded mark, named for a screen reader, not the word offline", () => {
  const mark = offlineBadge(catalogSet({ offline: true })) as unknown as Node;
  const parts = descendants(mark);

  expect(parts.some((part) => part.tagName === "SVG")).toBe(true);
  expect(parts.find((part) => part.className === "sr-only")?.textContent).toBe(HELD_LABEL);
  expect(mark.textContent).not.toContain("offline");
});

test("a title not held in full wears nothing", () => {
  expect(offlineBadge(catalogSet({ offline: false }))).toBeNull();
});
