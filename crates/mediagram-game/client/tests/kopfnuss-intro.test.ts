// Run with `bun test kopfnuss-intro` in crates/mediagram-game/client.
import { expect, test } from "bun:test";
import * as THREE from "three";
import { PORTAL_S, RING_S, beatOf, walkAt, walkIn, type Vec3 } from "../src/tv/kopfnuss/arena-entrance";
import { entranceUrl, introUrl, walkerAt, type IntroStage } from "../src/tv/kopfnuss/kopfnuss-intro";

const stage: IntroStage = { stage: "intro", film: "intro", order: [7, 3], walk_from: 30_000, walk_ms: 4500, ends_at: 41_500 };
// the portal up the stairs, the top step, the foot, the ring
const path: Vec3[] = [[0, 3.4, -10], [0, 3.4, -9], [0, 0, -2], [3, 0, 1.5]];

test("the film and the walk-in sounds are asked for in the intro folder", () => {
  expect(introUrl("intro")).toBe("/kopfnuss-intro/intro.mp4");
  expect(entranceUrl("fox")).toBe("/kopfnuss-intro/entrance-fox.ogg");
  expect(entranceUrl(null)).toBe("/kopfnuss-intro/entrance-anyone.ogg");
});

test("nobody walks under the film, each in turn after it, and nobody once all are in", () => {
  expect(walkerAt(stage, 29_999)).toBeNull();
  expect(walkerAt(stage, 30_000)).toEqual({ id: 7, index: 0, into: 0 });
  expect(walkerAt(stage, 36_000)).toEqual({ id: 3, index: 1, into: 1500 });
  expect(walkerAt(stage, 39_000)).toBeNull();
});

test("a player's beat counts from their turn; one not walking in has none", () => {
  const entrance = { order: stage.order, walkFrom: stage.walk_from, walkMs: stage.walk_ms, now: () => 0 };
  expect(beatOf(entrance, 3, 35_500)).toBe(1);
  expect(beatOf(entrance, 3, 34_000)).toBeLessThan(0);
  expect(beatOf(entrance, 9, 35_500)).toBeNull();
});

test("a walker is nowhere before their beat, stands in the portal, runs down, and ends on their ring", () => {
  expect(walkAt(path, -0.1)).toBeNull();
  expect(walkAt(path, 0.2)).toEqual({ at: path[0], phase: "portal", heading: 0 });
  const half = walkAt(path, (PORTAL_S + RING_S) / 2)!;
  expect(half.phase).toBe("run");
  expect(half.at[1]).toBeGreaterThan(0); // on the stairs, between the top and the foot
  expect(half.at[1]).toBeLessThan(3.4);
  expect(walkAt(path, RING_S)).toEqual({ at: path[3], phase: "ring", heading: 0 });
  expect(walkAt(path, 9)?.at).toEqual(path[3]);
});

test("the run keeps one speed from the portal to the ring", () => {
  const at = (t: number) => walkAt(path, t)!.at;
  const step = (t: number) => Math.hypot(...([0, 1, 2] as const).map((i) => at(t + 0.1)[i] - at(t)[i]));
  expect(step(1)).toBeCloseTo(step(2.5), 5);
});

test("a walker is hidden before their beat, and a viewer who asked for stillness sees them arrive, not slide", () => {
  const holder = new THREE.Object3D();
  const camera = new THREE.PerspectiveCamera();
  camera.position.set(0, 5, 18);
  walkIn(holder, null, path, -0.5, camera, false);
  expect(holder.visible).toBe(false);
  walkIn(holder, null, path, 1.5, camera, false);
  expect(holder.visible).toBe(true);
  expect(holder.position.y).toBeGreaterThan(0); // on the stairs
  walkIn(holder, null, path, 0.2, camera, true);
  expect(holder.position.toArray()).toEqual([...path[3]]);
});
