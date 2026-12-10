// Run with `bun test motion` in crates/mediagram-game/client.
import { afterEach, expect, test } from "bun:test";
import { holdMotion, motionSupport, parseBatch } from "../src/phone/pad/motion";

const g = globalThis as Record<string, unknown>;
afterEach(() => {
  delete g.mediagramApp;
});

const sample = { t: 5, rot: 90, q: [0, 0, 0, 1], g: [0, 0, -9.81], a: [0, 0, 0], r: [0, 0, 0] };

test("support_is_null_without_a_bridge", () => {
  expect(motionSupport()).toBeNull();
  g.mediagramApp = { vibrate() {} };
  expect(motionSupport()).toBeNull();
});

test("support_reads_the_bridge", () => {
  g.mediagramApp = { motionSupport: () => "ok" };
  expect(motionSupport()).toBe("ok");
  g.mediagramApp = { motionSupport: () => "no_gyro" };
  expect(motionSupport()).toBe("no_gyro");
  g.mediagramApp = { motionSupport: () => "surprise" };
  expect(motionSupport()).toBeNull();
});

test("receive_parses_a_batch_and_ignores_garbage", () => {
  expect(parseBatch(JSON.stringify({ s: [sample, sample] }))).toHaveLength(2);
  expect(parseBatch("not json")).toEqual([]);
  expect(parseBatch("{}")).toEqual([]);
  expect(parseBatch(JSON.stringify({ s: [sample, { t: 1 }, null] }))).toHaveLength(1);
});

test("the hold on the screen is taken again when the app comes back", () => {
  // both apps let go of the orientation when they go to the background
  const calls: string[] = [];
  g.mediagramApp = { startMotion: (json: string) => calls.push(`start ${json}`), stopMotion: () => calls.push("stop") };
  const heard: (() => void)[] = [];
  const doc = {
    hidden: false,
    addEventListener: (_: string, f: () => void) => void heard.push(f),
    removeEventListener: (_: string, f: () => void) => void heard.splice(heard.indexOf(f), 1),
  };
  const release = holdMotion({ orientation: "landscape", rate: 0 }, doc);
  doc.hidden = true;
  heard.forEach((f) => f());
  doc.hidden = false;
  heard.forEach((f) => f());
  release();
  const start = 'start {"orientation":"landscape","rate":0}';
  expect(calls).toEqual([start, "stop", start, "stop"]);
  expect(heard).toEqual([]);
});
