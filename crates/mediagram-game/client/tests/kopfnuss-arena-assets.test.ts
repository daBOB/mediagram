// Run with `bun test` in crates/mediagram-game/client. Pins what the TV engine looks up by name in the shipped
// Kopfnuss stages (public/kopfnuss/*.glb, from tools/kopfnuss-arena): one file per world with its baked set, its cameras,
// every spot the cast stands on, and the effect tags the shaders are chosen by.
import { expect, test } from "bun:test";
import { EFFECTS } from "../src/tv/kopfnuss/arena-fx";

interface Node {
  name?: string;
  mesh?: number;
  camera?: number;
  children?: number[];
  extras?: { fx?: string; color?: string };
}
interface Gltf {
  nodes: Node[];
  materials: { name?: string; emissiveTexture?: unknown }[];
  images?: unknown[];
  animations?: { name?: string; samplers?: { input: number }[] }[];
  accessors?: { max?: number[] }[];
}
const DIR = new URL("../public/kopfnuss/", import.meta.url).pathname;
const range = (n: number) => Array.from({ length: n }, (_, i) => i);
const eight = (set: string) => range(8).map((i) => `${set}Spot_${i + 1}`);
const GUEST = ["Desk", "Chamber", "Orchard", "Billboard", "Border", "Council", "Depot", "Mirrors", "Darkroom"];

/** What the engine looks up by name in each world's file: its cameras, the places its players stand, the groups
 *  it switches, and whether it has a move for the next question. */
const WORLDS: Record<string, { cameras: string[]; spots: string[]; groups?: string[]; beat?: boolean }> = {
  Doors: { cameras: ["Camera_Pick", "Camera_Resolve"], spots: range(6).map((i) => `CategorySpot_${i}`), groups: ["Resolve_Stage"] },
  Quiz: { cameras: ["Camera_Question", "Camera_Reveal"], spots: range(6).map((i) => `PlayerSpot_${i}`), groups: ["Reveal_Stage"] },
  Pyramid: { cameras: ["Camera_Climb"], spots: range(20).map((i) => `ClimbSpot_${i + 1}`), beat: true },
  Winner: { cameras: ["Camera_Fact"], spots: ["WinnerSpot"] },
  Evening: { cameras: ["Camera_Evening"], spots: eight("Evening"), groups: ["EveningResolve_Stage"] },
  // the show staircase: the players walk in from the portal over the top step and the foot to their rings
  Entrance: { cameras: ["Camera_Entrance"], spots: [...eight("Entrance"), "EntrancePortal", "EntranceTop", "EntranceFoot"] },
  ...Object.fromEntries(GUEST.map((set) => [set, { cameras: [`Camera_${set}`], spots: eight(set), beat: true }])),
};
const file = (set: string) => `world-${set.toLowerCase()}`;

async function glb(name: string): Promise<Gltf> {
  const b = new Uint8Array(await Bun.file(`${DIR}${name}.glb`).arrayBuffer());
  return JSON.parse(new TextDecoder().decode(b.subarray(20, 20 + new DataView(b.buffer).getUint32(12, true))));
}

test("every world ships as its own file, and the one file of all sets is gone", async () => {
  const missing = [];
  for (const set of Object.keys(WORLDS)) if (!(await Bun.file(`${DIR}${file(set)}.glb`).exists())) missing.push(set);
  expect(missing).toEqual([]);
  expect(await Bun.file(`${DIR}kopfnuss-arena.glb`).exists()).toBe(false);
});

test("each world carries its set, its spots and its groups", async () => {
  const missing: string[] = [];
  for (const [set, world] of Object.entries(WORLDS)) {
    const names = new Set((await glb(file(set))).nodes.map((n) => n.name));
    for (const want of [`Set_${set}`, ...world.spots, ...(world.groups ?? [])]) if (!names.has(want)) missing.push(`${set}: ${want}`);
  }
  expect(missing).toEqual([]);
});

test("each world's cameras are real cameras", async () => {
  const missing: string[] = [];
  for (const [set, world] of Object.entries(WORLDS)) {
    const { nodes } = await glb(file(set));
    for (const name of world.cameras) if (typeof nodes.find((n) => n.name === name)?.camera !== "number") missing.push(`${set}: ${name}`);
  }
  expect(missing).toEqual([]);
});

test("every mesh hangs under its set or a stage group, so hiding the group hides it", async () => {
  const stray: string[] = [];
  for (const set of Object.keys(WORLDS)) {
    const { nodes } = await glb(file(set));
    const parent = new Map<number, number>();
    nodes.forEach((n, i) => n.children?.forEach((c) => parent.set(c, i)));
    const grouped = (i: number): boolean => {
      for (let at: number | undefined = i; at !== undefined; at = parent.get(at)) {
        if (/^Set_|_Stage$/.test(nodes[at].name ?? "")) return true;
      }
      return false;
    };
    nodes.forEach((n, i) => typeof n.mesh === "number" && !grouped(i) && stray.push(`${set}: ${n.name}`));
  }
  expect(stray).toEqual([]);
});

test("each world ships as one baked picture and nothing of its source pieces", async () => {
  for (const set of Object.keys(WORLDS)) {
    const { materials, images } = await glb(file(set));
    expect(materials.map((m) => m.name)).toEqual([`KN_Baked_${set}`]);
    expect(materials.every((m) => m.emissiveTexture)).toBe(true);
    expect(images?.length).toBe(1);
  }
});

test("every effect mesh names an effect the engine has a shader for, and its colour", async () => {
  const tagged: Node[] = [];
  for (const set of Object.keys(WORLDS)) tagged.push(...(await glb(file(set))).nodes.filter((n) => n.extras?.fx));
  expect(tagged.length).toBeGreaterThan(20);
  expect(tagged.filter((n) => !(n.extras!.fx! in EFFECTS) || !/^#[0-9a-f]{6}$/.test(n.extras!.color ?? "")).map((n) => n.name)).toEqual([]);
});

test("a world with a move for the next question carries it as one clip named for the world", async () => {
  for (const [set, world] of Object.entries(WORLDS)) {
    const clips = ((await glb(file(set))).animations ?? []).map((a) => a.name);
    expect(clips).toEqual(world.beat ? [`Beat_${set}`] : []);
  }
});

test("a move takes as long in the file as the kit keys it: its seconds are seconds on the TV", async () => {
  const keyed: Record<string, number> = { Pyramid: 1.0, Council: 1.2, Orchard: 1.2, Chamber: 1.3, Depot: 1.4, Border: 1.5 };
  for (const [set, world] of Object.entries(WORLDS)) {
    if (!world.beat) continue;
    const gltf = await glb(file(set));
    const ends = gltf.animations![0].samplers!.map((s) => gltf.accessors![s.input].max![0]);
    const seconds = Math.max(...ends);
    expect([set, seconds <= 1.6]).toEqual([set, true]); // a move is a beat, not a scene
    if (keyed[set]) expect([set, Math.abs(seconds - keyed[set]) < 0.05]).toEqual([set, true]);
  }
});

test("no world is heavier than 3 MB", () => {
  const heavy = Object.keys(WORLDS).filter((set) => Bun.file(`${DIR}${file(set)}.glb`).size > 3_000_000);
  expect(heavy).toEqual([]);
});

test("the showmaster has the jaw the engine opens", async () => {
  const names = (await glb("showmaster")).nodes.map((n) => n.name);
  expect(names).toContain("Showmaster");
  expect(names).toContain("WalnutJaw");
});
