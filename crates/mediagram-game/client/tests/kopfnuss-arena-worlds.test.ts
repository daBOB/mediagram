// Run with `bun test` in crates/mediagram-game/client. The worlds the Kopfnuss arena holds: the one on show and
// the ones the running step asks for, each fetched once while it is held; every other world is given back, and a
// world that has not arrived yet never empties the stage.
import { expect, test } from "bun:test";
import { WorldCache } from "../src/tv/kopfnuss/arena-worlds";

function cache() {
  const loads: string[] = [];
  const released: string[] = [];
  const arrive = new Map<string, (root: string) => void>();
  const worlds = new WorldCache<string>(
    (set) => {
      loads.push(set);
      return new Promise((done) => arrive.set(set, done));
    },
    (root) => released.push(root),
  );
  const land = async (set: string) => {
    arrive.get(set)!(`root of ${set}`);
    await Promise.resolve();
  };
  return { worlds, loads, released, land };
}

test("a world not yet loaded keeps the last one", async () => {
  const { worlds, released, land } = cache();
  worlds.want(["Doors"]);
  await land("Doors");
  expect(worlds.shown("Doors")).toBe("root of Doors");
  worlds.want(["Orchard"]);
  expect(worlds.get("Orchard")).toBeNull();
  expect(worlds.shown("Orchard")).toBe("root of Doors"); // still the door hall: no empty stage while the orchard loads
  expect(released).toEqual([]);
  await land("Orchard");
  expect(worlds.shown("Orchard")).toBe("root of Orchard");
  worlds.want(["Orchard"]);
  expect(released).toEqual(["root of Doors"]); // one world at a time: the hall goes once the orchard shows
  expect(worlds.get("Doors")).toBeNull();
});

test("a held world is fetched once, and neither the world on show nor a held one is given up", async () => {
  const { worlds, loads, released, land } = cache();
  worlds.want(["Orchard"]);
  worlds.want(["Orchard"]);
  await land("Orchard");
  worlds.shown("Orchard");
  worlds.want(["Orchard", "Border"]);
  await land("Border");
  worlds.want(["Border", "Depot"]); // the orchard is no longer asked for, but it is still on show
  expect(released).toEqual([]);
  worlds.shown("Border");
  worlds.want(["Border", "Depot"]);
  expect(released).toEqual(["root of Orchard"]);
  expect(loads).toEqual(["Orchard", "Border", "Depot"]);
});

test("a world given up while still on its way is given back when it lands", async () => {
  const { worlds, released, land } = cache();
  worlds.want(["Orchard"]);
  worlds.want([]);
  await land("Orchard");
  expect(released).toEqual(["root of Orchard"]);
  expect(worlds.get("Orchard")).toBeNull();
});

test("when the show ends every world is given back, the one on show too", async () => {
  const { worlds, released, land } = cache();
  worlds.want(["Doors", "Quiz"]);
  await land("Doors");
  await land("Quiz");
  worlds.shown("Doors");
  worlds.dispose();
  expect(released.sort()).toEqual(["root of Doors", "root of Quiz"]);
  expect(worlds.shown("Doors")).toBeNull();
});

test("a world that fails to load is asked for again, after a pause", async () => {
  const loads: string[] = [];
  const offline = (set: string) => (loads.push(set), Promise.reject(new Error("offline")));
  const patient = new WorldCache<string>(offline, () => {});
  patient.want(["Orchard"]);
  await Promise.resolve();
  await Promise.resolve();
  expect(patient.get("Orchard")).toBeNull();
  patient.want(["Orchard"]);
  expect(loads).toEqual(["Orchard"]); // not again on the very next frame: an offline box is left in peace for a while
  const eager = new WorldCache<string>(offline, () => {}, 0);
  eager.want(["Border"]);
  await Promise.resolve();
  await Promise.resolve();
  eager.want(["Border"]);
  expect(loads).toEqual(["Orchard", "Border", "Border"]);
});
