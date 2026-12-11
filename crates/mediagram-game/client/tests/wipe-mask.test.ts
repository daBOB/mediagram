import { expect, test } from "bun:test";
import { WipeMask } from "../src/phone/power/wipe-mask";

const band = { x: 0, y: 0.5, w: 1, h: 0.1 };

test("a rub clears the cells it passes", () => {
  const m = new WipeMask(10, 10, 1);
  m.rub([0, 0.55], [1, 0.55], 0.05, 0);
  expect(m.cleared(band)).toBe(1);
  expect(m.cleared({ x: 0, y: 0, w: 1, h: 0.3 })).toBe(0);
});

test("a doubled frost needs two passes", () => {
  const m = new WipeMask(10, 10, 1.5);
  m.rub([0, 0.55], [1, 0.55], 0.05, 0);
  expect(m.cleared(band)).toBe(0);
  m.lift();
  m.rub([1, 0.55], [0, 0.55], 0.05, 100);
  expect(m.cleared(band)).toBe(1);
});

test("one long stroke is one pass however many pieces it comes in", () => {
  const m = new WipeMask(10, 10, 2);
  for (let x = 0; x < 1; x += 0.02) m.rub([x, 0.55], [x + 0.02, 0.55], 0.05, x * 100);
  expect(m.cleared(band)).toBe(0);
});

test("glibber flows back after its time", () => {
  const m = new WipeMask(10, 10, 1);
  m.rub([0, 0.55], [1, 0.55], 0.05, 0);
  m.lift();
  m.refill(1000, 1500);
  expect(m.cleared(band)).toBe(1);
  m.refill(1500, 1500);
  expect(m.cleared(band)).toBe(0);
});

test("the bytes show slime creeping back before it closes", () => {
  const m = new WipeMask(10, 10, 1);
  m.rub([0, 0.55], [1, 0.55], 0.05, 0);
  const cell = 5 * 10 + 5;
  expect(m.bytes(100, 1500)[cell]).toBe(0);
  expect(m.bytes(1200, 1500)[cell]).toBeGreaterThan(0);
  expect(m.bytes(1200, Infinity)[cell]).toBe(0);
  expect(m.bytes(0, Infinity)[0]).toBe(255);
});
