import { afterEach, expect, test } from "bun:test";
import type { AimMap, Angles } from "../src/phone/pad/aim-map";

const g = globalThis as Record<string, unknown>;
const corners: [Angles, Angles] = [{ yaw: -0.2, pitch: 0.1 }, { yaw: 0.3, pitch: -0.15 }];

function fakeStorage(): Storage {
  const m = new Map<string, string>();
  return {
    getItem: (k: string) => m.get(k) ?? null,
    setItem: (k: string, v: string) => void m.set(k, v),
    removeItem: (k: string) => void m.delete(k),
  } as Storage;
}

afterEach(() => delete g.sessionStorage);

test("corners_survive_a_reload", async () => {
  g.sessionStorage = fakeStorage();
  const first = await import("../src/phone/pad/aim-store?first");
  first.saveCorners(corners);
  // a reload is a fresh module over the same sessionStorage
  const second = await import("../src/phone/pad/aim-store?second");
  expect(second.loadCorners()).toEqual(corners);
  second.saveCorners(null);
  expect(second.loadCorners()).toBeNull();
});

test("a_store_that_throws_reads_null", async () => {
  const boom = () => {
    throw new Error("blocked");
  };
  g.sessionStorage = { getItem: boom, setItem: boom, removeItem: boom };
  const { loadCorners, saveCorners } = await import("../src/phone/pad/aim-store");
  expect(loadCorners()).toBeNull();
  expect(() => saveCorners(corners)).not.toThrow();
  expect(() => saveCorners(null)).not.toThrow();
});

test("a_malformed_entry_reads_null", async () => {
  g.sessionStorage = fakeStorage();
  sessionStorage.setItem("spielwiese.aim.corners", '[{"yaw":1}]');
  const { loadCorners } = await import("../src/phone/pad/aim-store");
  expect(loadCorners()).toBeNull();
});

test("remember_and_current_map_round_trip", async () => {
  const { rememberMap, currentMap } = await import("../src/phone/pad/aim-store");
  const map: AimMap = { yaw0: 1, pitch0: 0.2, yawSpan: 0.6, pitchSpan: 0.3 };
  rememberMap(map);
  expect(currentMap()).toEqual(map);
});
