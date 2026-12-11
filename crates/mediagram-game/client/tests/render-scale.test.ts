// Run with `bun test` in crates/mediagram-game/client.
import { beforeEach, expect, test } from "bun:test";
import type * as THREE from "three";
import { renderScale } from "../src/tv/render-scale";

let ratio = 0;
const renderer = { setPixelRatio: (v: number) => void (ratio = v) } as unknown as THREE.WebGLRenderer;
/** Feeds `seconds` of frames at `fps` from `t0` (ms); returns whether any frame changed the scale, and the end time. */
const run = (s: ReturnType<typeof renderScale>, fps: number, seconds: number, t0 = 0) => {
  let changed = false, t = t0;
  for (let i = 0; i <= fps * seconds; i++) changed = s.frame((t = t0 + (i * 1000) / fps)) || changed;
  return { changed, t };
};

beforeEach(() => {
  (globalThis as { devicePixelRatio?: number }).devicePixelRatio = 4;
});

test("it starts at the screen's own resolution", () => {
  const s = renderScale(renderer);
  expect(s.value).toBe(4);
  expect(ratio).toBe(4);
});

test("frames above the floor never lower it", () => {
  const s = renderScale(renderer);
  expect(run(s, 60, 10).changed).toBe(false);
  expect(s.value).toBe(4);
});

test("a slow stretch drops at once to the scale its frames fit, in quarter steps", () => {
  const s = renderScale(renderer);
  // 12 fps at 4: pixels must shrink by 12/32, the scale by its root: 4 · 0.61 = 2.45 → 2.25
  expect(run(s, 12, 3).changed).toBe(true);
  expect(s.value).toBe(2.25);
  expect(ratio).toBe(2.25);
});

test("just under the floor still costs a quarter step, and the floor is `min`", () => {
  const s = renderScale(renderer, 3.5);
  run(s, 31, 3);
  expect(s.value).toBe(3.75);
  run(s, 5, 6, 10_000); // the 7 s before it are a pause, so a fresh window of at least 20 frames
  expect(s.value).toBe(3.5);
});

test("a few hitches, the slowest tenth, are no measure", () => {
  const s = renderScale(renderer);
  let t = 0;
  for (let i = 0; i < 200; i++) s.frame((t += i % 20 === 0 ? 400 : 1000 / 60));
  expect(s.value).toBe(4);
});

test("restart forgets the frames so far", () => {
  const s = renderScale(renderer);
  const { t } = run(s, 12, 2);
  s.restart();
  run(s, 60, 3, t + 1000);
  expect(s.value).toBe(4);
});

test("a pause between frames does not lower the scale on its own", () => {
  const s = renderScale(renderer);
  // The stage's first frame, a minute in the background, a few slow frames on the way back, then 45 fps: the
  // minute alone would fill a window, which would then close after 20 frames with the slow ones in it.
  s.frame(0);
  s.frame(60_000);
  for (let i = 1; i <= 3; i++) s.frame(60_000 + i * 150);
  expect(run(s, 45, 5, 60_450).changed).toBe(false);
  expect(s.value).toBe(4);
});

test("loads in a row count as hitches, not as a slow stage", () => {
  const s = renderScale(renderer);
  // 45 fps with six 500 ms stalls back to back, as when avatars arrive one after another: counted in full,
  // they would outweigh the frames around them.
  let { t } = run(s, 45, 2);
  for (let i = 0; i < 6; i++) s.frame((t += 500));
  expect(run(s, 45, 5, t + 1000 / 45).changed).toBe(false);
  expect(s.value).toBe(4);
});
