import { expect, test } from "bun:test";
import {
  burnShare,
  darkCells,
  firstCut,
  iceLayers,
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
  expect([1, 2, 3, 5].map(ropeCount)).toEqual([3, 5, 6, 6]);
  expect([1, 2, 3, 5].map(iceLayers)).toEqual([1, 2, 3, 3]);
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

test("every rope runs from its key's top to its bottom", () => {
  for (const rope of ropesFor(2, 5000, grid)) {
    const key = grid[rope.button];
    expect(rope.a[1]).toBeCloseTo(key.y, 5);
    expect(rope.b[1]).toBeCloseTo(key.y + key.h, 5);
    for (const [x] of [rope.a, rope.b]) expect(x > key.x && x < key.x + key.w).toBe(true);
  }
});

test("a key's ropes stand apart, left to right", () => {
  const mine = ropesFor(1, 5000, grid).filter((r) => r.button === 0).map((r) => (r.a[0] + r.b[0]) / 2);
  expect(mine).toEqual([...mine].sort((a, b) => a - b));
  expect(mine[1] - mine[0]).toBeGreaterThan(0.08);
});

test("a stroke cuts only the first rope it crosses", () => {
  const ropes = ropesFor(1, 5000, grid);
  const mine = ropes.flatMap((r, i) => (r.button === 0 ? [i] : []));
  const cut = new Set<number>();
  // left to right across the whole first key: the leftmost rope goes, then the next one on the next stroke
  for (const expected of mine) {
    const hit = firstCut([0.0, 0.25], [0.5, 0.25], ropes, cut);
    expect(hit).toBe(expected);
    cut.add(hit!);
  }
  expect(firstCut([0.0, 0.25], [0.5, 0.25], ropes, cut)).toBe(null);
});

test("a stroke the other way meets the last rope first", () => {
  const ropes = ropesFor(1, 5000, grid);
  const mine = ropes.flatMap((r, i) => (r.button === 0 ? [i] : []));
  expect(firstCut([0.5, 0.25], [0.0, 0.25], ropes, new Set())).toBe(mine[mine.length - 1]);
});

test("a stroke beside the keys cuts nothing", () => {
  expect(firstCut([0, 1.2], [1, 1.2], ropesFor(1, 5000, grid), new Set())).toBe(null);
});
