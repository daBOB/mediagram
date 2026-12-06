import { expect, test } from "bun:test";
import type { MotionSample } from "../src/phone/pad/motion";
import { SwingBuffer } from "../src/phone/pad/throw-detect";

/** Yaw is the heading of the top edge, positive to the right: a negative turn about world z. */
const quat = (yaw: number): MotionSample["q"] => [0, 0, -Math.sin(yaw / 2), Math.cos(yaw / 2)];

const sample = (t: number, accel: number, yaw = 0): MotionSample => ({
  t, rot: 0, q: quat(yaw), g: [0, 0, -9.81], a: [0, accel, 0], r: [0, 0, 0],
});

test("a_hard_swing_is_strong", () => {
  const b = new SwingBuffer();
  b.push(sample(900, 5));
  b.push(sample(950, 20));
  b.push(sample(1000, 3));
  expect(b.release(1000, 0).strength).toBeCloseTo(0.8);
});

test("no_swing_is_a_weak_lob", () => {
  const b = new SwingBuffer();
  b.push(sample(900, 0.5));
  b.push(sample(1000, 1));
  const t = b.release(1000, 0);
  expect(t.strength).toBeCloseTo(0.1);
  expect(t.angle).toBeCloseTo(0);
});

test("old_samples_do_not_count", () => {
  const b = new SwingBuffer();
  b.push(sample(400, 30));
  b.push(sample(900, 1));
  b.push(sample(1000, 1));
  expect(b.release(1000, 0).strength).toBeCloseTo(0.1);
});

test("released_to_the_right_throws_right", () => {
  const b = new SwingBuffer();
  b.push(sample(1000, 10, Math.PI / 8));
  expect(b.release(1000, 0).angle).toBeCloseTo(0.5);
  expect(b.release(1000, Math.PI / 8).angle).toBeCloseTo(0);
});
