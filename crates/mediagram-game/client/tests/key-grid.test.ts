import { expect, test } from "bun:test";
import { isBuzz, keyGrid, keyText } from "../src/phone/key-grid";

test("keys fit for every count", () => {
  const cases: [number, number, number][] = [[1, 1, 1], [2, 2, 1], [3, 2, 2], [4, 2, 2], [5, 3, 2], [6, 3, 2], [7, 3, 3], [8, 3, 3], [9, 3, 3]];
  for (const [n, cols, rows] of cases) expect(keyGrid(n)).toEqual({ cols, rows });
});

test("a grid always has room for every key", () => {
  for (let n = 1; n <= 9; n++) expect(keyGrid(n).cols * keyGrid(n).rows).toBeGreaterThanOrEqual(n);
});

test("a long answer is written smaller, and smaller still on small keys", () => {
  expect(keyText("Japan", 4)).toBe("big");
  expect(keyText("Liechtenstein", 4)).toBe("mid");
  expect(keyText("Vereinigte Arabische Emirate", 4)).toBe("small");
  expect(keyText("Japan", 8)).toBe("mid");
  expect(keyText("Liechtenstein", 8)).toBe("small");
});

test("the buzzer is told apart from an answer", () => {
  expect(isBuzz([{ label: "BUZZ!", color: "yellow" }, { label: "Passe", color: "blue" }])).toBe(true);
  expect(isBuzz([{ label: "Frankreich", color: "blue" }, { label: "Japan", color: "pink" }])).toBe(false);
  expect(isBuzz([])).toBe(false);
});
