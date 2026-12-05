// Run with `bun test wheel` in crates/mediagram-game/client.
import { expect, test } from "bun:test";
import { steer } from "../src/phone/pad/wheel";

const G = 9.81;
const rad = (deg: number) => (deg * Math.PI) / 180;

test("level_is_straight", () => {
  expect(steer([-G, 0, 0], 90)).toBeCloseTo(0, 6);
});

test("turned_clockwise_steers_right", () => {
  const t = rad(30);
  expect(steer([-G * Math.cos(t), -G * Math.sin(t), 0], 90)).toBeCloseTo(0.634, 3);
});

test("held_the_other_way_round_steers_the_same", () => {
  const t = rad(30);
  expect(steer([G * Math.cos(t), G * Math.sin(t), 0], 270)).toBeCloseTo(0.634, 3);
});

test("inside_the_dead_zone_is_straight", () => {
  const t = rad(3);
  expect(steer([-G * Math.cos(t), -G * Math.sin(t), 0], 90)).toBe(0);
});

test("past_full_lock_is_one", () => {
  const t = rad(60);
  expect(steer([-G * Math.cos(t), -G * Math.sin(t), 0], 90)).toBe(1);
});

test("no_reading_is_straight", () => {
  expect(steer([0, 0, 0], 90)).toBe(0);
  expect(steer([0, 0, 0], 270)).toBe(0);
});

test("turned_anticlockwise_steers_left", () => {
  const t = rad(30);
  expect(steer([-G * Math.cos(t), G * Math.sin(t), 0], 90)).toBeCloseTo(-0.634, 3);
  expect(steer([G * Math.cos(t), -G * Math.sin(t), 0], 270)).toBeCloseTo(-0.634, 3);
});
