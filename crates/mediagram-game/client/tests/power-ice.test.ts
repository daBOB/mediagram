import { expect, test } from "bun:test";
import { DoubleTap } from "../src/phone/power/double-tap";
import { Ice } from "../src/phone/power/ice";
import { ICE_TAPS } from "../src/phone/power/power-rules";

test("eight taps break a layer of ice", () => {
  const ice = new Ice(4, 1);
  for (let i = 0; i < ICE_TAPS - 1; i++) expect(ice.tap(0, i * 200, [0.2, 0.2])).toBe("crack");
  expect(ice.left(0)).toBe(1);
  expect(ice.tap(0, 1600, [0.2, 0.2])).toBe("break");
  expect(ice.left(0)).toBe(0);
  expect(ice.brokeAt(0)).toBe(1600);
});

test("ice two layers thick takes sixteen taps", () => {
  const ice = new Ice(4, 2);
  expect(ice.left(0)).toBe(2);
  for (let i = 0; i < ICE_TAPS; i++) ice.tap(0, i, [0.2, 0.2]);
  expect([ice.left(0), ice.brokeAt(0)]).toEqual([1, null]);
  for (let i = 0; i < ICE_TAPS; i++) ice.tap(0, 100 + i, [0.2, 0.2]);
  expect([ice.left(0), ice.brokeAt(0)]).toEqual([0, 107]);
});

test("a tap on bare key is no ice tap", () => {
  const ice = new Ice(4, 1);
  for (let i = 0; i < ICE_TAPS; i++) ice.tap(0, i, [0.2, 0.2]);
  expect(ice.tap(0, 50, [0.2, 0.2])).toBe(null);
});

test("every key has its own ice", () => {
  const ice = new Ice(4, 1);
  for (let i = 0; i < ICE_TAPS; i++) ice.tap(2, i, [0.2, 0.7]);
  expect([0, 1, 2, 3].map((b) => ice.left(b))).toEqual([1, 1, 0, 1]);
});

test("the standing layer remembers where it was hit, and a broken one where it gave way", () => {
  const ice = new Ice(4, 2);
  ice.tap(0, 10, [0.1, 0.2]);
  ice.tap(0, 20, [0.3, 0.4]);
  expect(ice.hits(0)).toEqual([{ x: 0.1, y: 0.2, at: 10 }, { x: 0.3, y: 0.4, at: 20 }]);
  for (let i = 0; i < ICE_TAPS - 2; i++) ice.tap(0, 30, [0.25, 0.25]);
  expect(ice.hits(0)).toEqual([]);
  expect(ice.broke(0)).toEqual([{ layer: 0, x: 0.25, y: 0.25, at: 30 }]);
});

test("a tap spent on ice is not half of a double tap", () => {
  const d = new DoubleTap();
  d.down(1, 100, 100, 0);
  expect(d.wasTap(1, 80)).toBe(true);
  d.forget(1);
  d.down(1, 100, 100, 200);
  expect(d.up(1, 280, 2)).toBe(null);
});

test("a rub is no tap", () => {
  const d = new DoubleTap();
  d.down(1, 100, 100, 0);
  d.move(1, 160, 100);
  expect(d.wasTap(1, 80)).toBe(false);
});
