// Run with `bun test aim-map` in crates/mediagram-game/client.
import { expect, test } from "bun:test";
import { centred, cornersMap, DEFAULT_MAP, pointing, toScreen } from "../src/phone/pad/aim-map";

const rad = (d: number) => (d * Math.PI) / 180;

test("identity_points_straight_ahead", () => {
  const a = pointing([0, 0, 0, 1]);
  expect(a.yaw).toBeCloseTo(0, 6);
  expect(a.pitch).toBeCloseTo(0, 6);
});

test("pointing follows the top edge", () => {
  const s = Math.SQRT1_2;
  // 90 degrees about world z (counter-clockwise from above): the top edge swings to -x, i.e. left.
  expect(pointing([0, 0, s, s]).yaw).toBeCloseTo(-Math.PI / 2, 6);
  // 90 degrees about device x: the top edge tips up out of the screen plane.
  expect(pointing([s, 0, 0, s]).pitch).toBeCloseTo(Math.PI / 2, 6);
});

test("corners_map_the_screen", () => {
  const m = cornersMap({ yaw: -0.2, pitch: 0.1 }, { yaw: 0.2, pitch: -0.1 });
  const tl = toScreen(m, { yaw: -0.2, pitch: 0.1 });
  const br = toScreen(m, { yaw: 0.2, pitch: -0.1 });
  const mid = toScreen(m, { yaw: 0, pitch: 0 });
  expect(tl.x).toBeCloseTo(0, 6);
  expect(tl.y).toBeCloseTo(0, 6);
  expect(br.x).toBeCloseTo(1, 6);
  expect(br.y).toBeCloseTo(1, 6);
  expect(mid.x).toBeCloseTo(0.5, 6);
  expect(mid.y).toBeCloseTo(0.5, 6);
});

test("corners_across_the_yaw_wrap_stay_steady", () => {
  const m = cornersMap({ yaw: rad(170), pitch: 0.1 }, { yaw: rad(-170), pitch: -0.1 });
  expect(toScreen(m, { yaw: rad(180), pitch: 0 }).x).toBeCloseTo(0.5, 6);
  expect(toScreen(m, { yaw: rad(-175), pitch: 0 }).x).toBeCloseTo(0.75, 6);
  expect(toScreen(m, { yaw: rad(175), pitch: 0 }).x).toBeCloseTo(0.25, 6);
});

test("centre_press_moves_the_middle", () => {
  const m = centred(DEFAULT_MAP, { yaw: 0.05, pitch: 0 });
  expect(toScreen(m, { yaw: 0.05, pitch: 0 }).x).toBeCloseTo(0.5, 6);
  expect(m.yawSpan).toBe(DEFAULT_MAP.yawSpan);
  expect(m.pitchSpan).toBe(DEFAULT_MAP.pitchSpan);
});

test("off_screen_is_clamped", () => {
  const p = toScreen(DEFAULT_MAP, { yaw: 3, pitch: -1 });
  expect(p).toEqual({ x: 1, y: 1 });
  expect(toScreen(DEFAULT_MAP, { yaw: -1, pitch: 1 })).toEqual({ x: 0, y: 0 });
});

test("a degenerate map returns the centre", () => {
  const m = { yaw0: 0, pitch0: 0, yawSpan: 0, pitchSpan: 0 };
  expect(toScreen(m, { yaw: 1, pitch: 1 })).toEqual({ x: 0.5, y: 0.5 });
});
