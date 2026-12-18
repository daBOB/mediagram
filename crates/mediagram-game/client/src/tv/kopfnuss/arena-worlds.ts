// The worlds the Kopfnuss arena plays in: which file each is, how its sky and its host's light look, where the
// host hovers, and the cache that holds only the running step's worlds (a set's picture alone is some 20 MB on
// the graphics card, and as much again in memory).

import type { Object3D } from "three";
import type { ArenaKind, ArenaSet } from "./arena-view";

/** Where the host hovers, by what the stage is doing (three.js coordinates). During a guest round he is off the
 *  stage's back: its cards fill the upper part of the picture, so he stands beside the players (see `placeHost`). */
export const HOST_POS: Record<ArenaKind, readonly [number, number, number] | null> = {
  pick: [5.6, 1.2, 1.0], // at the doors he stands in the row with the players, small as they are
  resolve: [-5.6, 1.2, 1.0],
  question: [0, 3.6, -2.3],
  reveal: [0, 3.6, -2.3],
  climb: [9.5, 9, 1], // right of the hill: its puzzle card stands on the left
  fact: [5.4, 3.6, -0.9],
  guest: null,
  entrance: [-5.6, 2.6, -3.2], // beside the foot of the staircase, above the heads on the rings
};
/** While a question's answers lie on the studio floor the camera stands high, and from there his usual place
 *  is behind the question card: he floats right of the players instead, where he can be seen talking. */
const HOST_BY_FIELDS: readonly [number, number, number] = [6.9, 1.0, 0.6];

/** How far above a place on the floor he floats when he stands in a row with the players. */
const HOST_OVER_FLOOR = 1.2;

/** Puts the host where this moment of the show has him, `bob` above or below it; hides him where he has no place.
 *  `byFields` is the high view over the answers on the floor: there he is smaller and turns to the players.
 *  `side` is the free place beside the players in a guest round's world: there he stands in their row. */
export function placeHost(host: Object3D, kind: ArenaKind, byFields: boolean, bob: number, side: { x: number; y: number; z: number } | null) {
  const at = byFields ? HOST_BY_FIELDS : side ? ([side.x, side.y + HOST_OVER_FLOOR, side.z] as const) : HOST_POS[kind];
  host.visible = at !== null;
  if (at) host.position.set(at[0], at[1] + bob, at[2]);
  host.rotation.y = byFields || side ? -0.5 : kind === "entrance" ? 0.45 : 0; // on the stairs he turns to who comes down
  host.scale.setScalar(byFields ? 0.72 : side || kind === "pick" || kind === "resolve" ? 0.55 : kind === "entrance" ? 0.8 : 1);
}
/** The stage groups a world may carry are named for what the stage is doing: `Resolve_Stage`. */
export const PRETTY: Record<ArenaKind, string> = {
  pick: "Pick", resolve: "Resolve", question: "Question", reveal: "Reveal", climb: "Climb", fact: "Fact", guest: "Guest",
  entrance: "Entrance",
};

type Mood = { sky: string[]; fill: number; rim: number };
const STUDIO: Mood = { sky: ["#020308"], fill: 1.25, rim: 24 }; // the dark house of the studio arena
/** Per world: what shows past the set's edge (the hill stands in open sky, painted top to bottom), and how
 *  brightly the host, the one lit thing, is lit there. */
export const MOOD: Record<ArenaSet, Mood> = {
  Doors: { sky: ["#ddd4e9"], fill: 2.1, rim: 8 },
  Quiz: { sky: ["#05061a"], fill: 1.25, rim: 28 },
  Pyramid: { sky: ["#93a8ff", "#cdb8f4", "#f7bcdc", "#ffd9c4"], fill: 2.3, rim: 6 },
  Winner: { sky: ["#1c0508"], fill: 1.1, rim: 20 },
  Evening: { sky: ["#0c0818"], fill: 1.3, rim: 16 },
  Chamber: { sky: ["#061a1f"], fill: 1.6, rim: 14 },
  Entrance: { sky: ["#05040f"], fill: 1.3, rim: 24 },
  Desk: STUDIO, Orchard: STUDIO, Billboard: STUDIO, Border: STUDIO, Council: STUDIO, Depot: STUDIO, Mirrors: STUDIO, Darkroom: STUDIO, HotSeat: STUDIO,
};

export const worldUrl = (set: ArenaSet) => `/kopfnuss/world-${set.toLowerCase()}.glb`;

/** The worlds the arena holds: the one on show and those asked for with `want`, each fetched once while it is
 *  held. Any other is handed to `release` and forgotten, so the TV carries one step's worlds at a time. */
export class WorldCache<T> {
  private readonly roots = new Map<string, T>();
  private readonly pending = new Set<string>();
  private readonly failedAt = new Map<string, number>();
  private wanted = new Set<string>();
  private last: T | null = null;

  constructor(
    private readonly load: (set: string) => Promise<T>,
    private readonly release: (root: T) => void,
    private readonly retryMs = 5000,
  ) {}

  want(sets: string[]) {
    this.wanted = new Set(sets);
    for (const [set, root] of this.roots) {
      if (this.wanted.has(set) || root === this.last) continue;
      this.roots.delete(set);
      this.release(root);
    }
    for (const set of this.wanted) {
      if (this.roots.has(set) || this.pending.has(set)) continue;
      if (Date.now() - (this.failedAt.get(set) ?? -Infinity) < this.retryMs) continue; // an offline box is not asked every frame
      this.pending.add(set);
      this.load(set)
        .then(
          // a world no longer asked for by the time it lands goes straight back
          (root) => (this.wanted.has(set) ? void this.roots.set(set, root) : this.release(root)),
          () => void this.failedAt.set(set, Date.now()),
        )
        .finally(() => this.pending.delete(set));
    }
  }

  /** The held world, or null while it is still on its way. */
  get(set: string): T | null {
    return this.roots.get(set) ?? null;
  }

  /** The world to draw when `set` is asked for: itself once it has arrived, until then the one drawn last, so the
   *  stage is never empty while a world loads. */
  shown(set: string): T | null {
    this.last = this.get(set) ?? this.last;
    return this.last;
  }

  /** Gives every world back, the one on show too. */
  dispose() {
    this.last = null;
    this.want([]);
  }
}
