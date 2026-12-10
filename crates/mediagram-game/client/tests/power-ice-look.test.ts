import { expect, test } from "bun:test";
import { cracksFor, piecesFor } from "../src/phone/power/ice-cracks";
import { iceLook } from "../src/phone/power/ice-sheets";
import { coverAt } from "../src/phone/power/paint-slime";

const rect = { x: 10, y: 20, w: 163, h: 162 };

test("more layers hide more", () => {
  expect(iceLook(2, false).haze).toBeGreaterThan(iceLook(1, false).haze);
  expect(iceLook(2, false).blur).toBeGreaterThan(iceLook(1, false).blur);
  expect(iceLook(3, false).haze).toBeLessThanOrEqual(0.92);
});

test("goo makes the ice green and harder to read", () => {
  const [plain, green] = [iceLook(1, false), iceLook(1, true)];
  expect([plain.tint, green.tint]).toEqual(["ice", "goo"]);
  expect(green.haze).toBeGreaterThan(plain.haze);
  expect(green.blur).toBeGreaterThan(plain.blur);
});

test("a key's cracks are the same on every redraw", () => {
  expect(cracksFor(7, 3, [50, 60], 1)).toEqual(cracksFor(7, 3, [50, 60], 1));
  expect(cracksFor(7, 3, [50, 60], 1)).not.toEqual(cracksFor(8, 3, [50, 60], 1));
});

test("every crack starts where the finger hit", () => {
  for (const ray of cracksFor(7, 5, [50, 60], 1).slice(-3)) expect(ray.length).toBeGreaterThan(1);
  expect(cracksFor(7, 5, [50, 60], 1).some((ray) => ray[0][0] === 50 && ray[0][1] === 60)).toBe(true);
});

test("the ice cracks further as it weakens", () => {
  const reach = (tap: number) => Math.max(...cracksFor(7, tap, [0, 0], 1).flat().map(([x, y]) => Math.hypot(x, y)));
  const early = [0, 1, 2].map(reach).reduce((a, b) => a + b) / 3;
  const late = [5, 6, 7].map(reach).reduce((a, b) => a + b) / 3;
  expect(late).toBeGreaterThan(early);
});

test("a layer breaks into pieces that cover its key", () => {
  const pieces = piecesFor(7, rect);
  expect(pieces).toHaveLength(32);
  const area = pieces.reduce((sum, { tri: [a, b, c] }) => sum + Math.abs((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])) / 2, 0);
  expect(area).toBeGreaterThan(rect.w * rect.h);
  expect(area).toBeLessThan(rect.w * rect.h * 1.3);
});

test("slime lies where the mask is untouched and is gone where it is wiped", () => {
  const bytes = new Uint8Array(4 * 4).fill(255);
  expect(coverAt(bytes, 4, 4, 0.5, 0.5)).toBeCloseTo(1, 5);
  bytes[1 * 4 + 1] = 0;   // the cell whose middle is at (0.375, 0.375)
  expect(coverAt(bytes, 4, 4, 0.375, 0.375)).toBeCloseTo(0, 5);
  expect(coverAt(bytes, 4, 4, 0.5, 0.5)).toBeGreaterThan(0.5);
});
