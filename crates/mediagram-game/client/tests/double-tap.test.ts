import { expect, test } from "bun:test";
import { DoubleTap } from "../src/phone/power/double-tap";

const tapAt = (d: DoubleTap, id: number, t: number, button: number | null) => {
  d.down(id, 100, 100, t);
  return d.up(id, t + 80, button);
};

test("two short taps on one button within 350 ms are a double tap", () => {
  const d = new DoubleTap();
  expect(tapAt(d, 1, 0, 2)).toBe(null);
  expect(tapAt(d, 1, 250, 2)).toBe(2);
});

test("taps too far apart are no double tap", () => {
  const d = new DoubleTap();
  tapAt(d, 1, 0, 2);
  expect(tapAt(d, 1, 600, 2)).toBe(null);
});

test("taps on two different buttons are no double tap", () => {
  const d = new DoubleTap();
  tapAt(d, 1, 0, 0);
  expect(tapAt(d, 1, 200, 1)).toBe(null);
});

test("a stroke that ends on a button is no tap", () => {
  const d = new DoubleTap();
  d.down(1, 100, 100, 0);
  d.move(1, 160, 110);
  expect(d.up(1, 120, 3)).toBe(null);
  expect(tapAt(d, 1, 200, 3)).toBe(null);
});

test("a long press is no tap", () => {
  const d = new DoubleTap();
  d.down(1, 100, 100, 0);
  expect(d.up(1, 400, 1)).toBe(null);
  expect(tapAt(d, 1, 500, 1)).toBe(null);
});

test("a second finger rubbing does not break a double tap", () => {
  const d = new DoubleTap();
  tapAt(d, 1, 0, 2);
  d.down(2, 50, 50, 60);
  d.move(2, 150, 90);
  d.up(2, 140, 0);
  expect(tapAt(d, 1, 200, 2)).toBe(2);
});
