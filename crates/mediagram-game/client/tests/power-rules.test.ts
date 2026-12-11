import { expect, test } from "bun:test";
import {
  burnShare,
  cutsBy,
  darkCells,
  lightRadius,
  ropeCount,
  ropesFor,
  slimeBackMs,
  strength,
  type Rect,
} from "../src/phone/power/power-rules";

const grid: Rect[] = [
  { x: 0, y: 0, w: 0.5, h: 0.5 },
  { x: 0.5, y: 0, w: 0.5, h: 0.5 },
  { x: 0, y: 0.5, w: 0.5, h: 0.5 },
  { x: 0.5, y: 0.5, w: 0.5, h: 0.5 },
];

test("the same power play is 1, 1.5 and 2 times as strong, and no stronger", () => {
  expect([1, 2, 3, 5].map(strength)).toEqual([1, 1.5, 2, 2]);
  expect([1, 2, 3].map(ropeCount)).toEqual([2, 3, 4]);
  expect([1, 2, 3].map(slimeBackMs)).toEqual([1500, 1000, 750]);
  expect([1, 2, 3].map((n) => Math.round(lightRadius(400, n)))).toEqual([50, 33, 25]);
});

test("the fire grows from nothing at the open to everything at the burn", () => {
  expect(burnShare(1000, 7000, 1000)).toBe(0);
  expect(burnShare(1000, 7000, 4000)).toBe(0.5);
  expect(burnShare(1000, 7000, 9000)).toBe(1);
});

test("dark cells never repeat the TV's order", () => {
  const layouts = new Set<string>();
  for (let i = 0; i < 500; i++) {
    const cells = darkCells(1000 + i * 977);
    expect(new Set(cells).size).toBe(4);
    expect(cells.every((c) => c >= 0 && c < 9)).toBe(true);
    // the TV's 2×2 order anywhere in the 3×3 grid: top-left, top-right, bottom-left, bottom-right
    for (const k of [0, 1, 3, 4]) expect(cells.join()).not.toBe([k, k + 1, k + 3, k + 4].join());
    layouts.add(cells.join());
  }
  expect(layouts.size).toBeGreaterThan(50);
});

test("every button gets its ropes", () => {
  for (const n of [1, 2, 3]) {
    const ropes = ropesFor(n, 5000, grid);
    for (let b = 0; b < 4; b++) expect(ropes.filter((r) => r.button === b).length).toBe(ropeCount(n));
  }
});

test("a swipe across two buttons cuts ropes on both", () => {
  const ropes = ropesFor(1, 5000, grid);
  const cut = cutsBy([0.02, 0.25], [0.98, 0.25], ropes).map((i) => ropes[i].button);
  expect(new Set(cut)).toEqual(new Set([0, 1]));
});

test("a swipe beside the buttons cuts nothing", () => {
  expect(cutsBy([0, 1.2], [1, 1.2], ropesFor(1, 5000, grid))).toEqual([]);
});
