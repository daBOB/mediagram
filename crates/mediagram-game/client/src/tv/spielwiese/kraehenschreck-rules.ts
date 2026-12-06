import { PAD } from "../../phone/pad/pad-buttons";
import { seeded } from "../seeded";
import type { MinigameRules, Places, RumbleOut } from "./minigame";
import type { PadState } from "./pad-state";

/** A shot scares a crow whose centre is this close, in screen units (0..1): generous, since a phone aims by tilt. */
export const RADIUS = 0.07;
/** A crow that is not scared off leaves by itself after this many seconds: long enough to aim, short enough to be a race. */
export const LIFETIME = 3.5;
/** A new crow rises this often, so there is always something to shoot at without a crowd. */
const SPAWN_EVERY = 1.1;
/** At most this many at once, so one shot rarely has two crows to choose between. */
const MAX_CROWS = 4;
/** Crows rise away from the screen edge, where a cursor is hard to hold. */
const MARGIN = 0.1;

type Player = { id: number; crows: number; fire: boolean };
export type Crow = { x: number; y: number; left: number };

/** Crows live in screen space, so the rules know nothing of the 3D camera; the view places them. */
export class KraehenschreckRules implements MinigameRules {
  readonly players: Player[];
  readonly crows: Crow[] = [];
  private rnd: () => number;
  private untilSpawn = SPAWN_EVERY;

  constructor(playerIds: number[], seed: number) {
    this.rnd = seeded(seed);
    this.players = playerIds.map((id) => ({ id, crows: 0, fire: false }));
    this.crows.push(this.newCrow());
  }

  private newCrow(): Crow {
    const span = 1 - MARGIN * 2;
    return { x: MARGIN + this.rnd() * span, y: MARGIN + this.rnd() * span, left: LIFETIME };
  }

  step(dt: number, pads: PadState, now: number): RumbleOut[] {
    for (const c of this.crows) c.left -= dt;
    for (let i = this.crows.length - 1; i >= 0; i--) if (this.crows[i].left <= 0) this.crows.splice(i, 1);
    this.untilSpawn -= dt;
    if (this.untilSpawn <= 0) {
      this.untilSpawn += SPAWN_EVERY;
      if (this.crows.length < MAX_CROWS) this.crows.push(this.newCrow());
    }

    // A shot is the rising edge of fire; a stale phone reads buttons 0, which also re-arms it.
    const shots: { p: Player; x: number; y: number; at: number }[] = [];
    for (const p of this.players) {
      const f = pads.latest(p.id, now);
      const down = (f.buttons & PAD.fire) !== 0;
      if (down && !p.fire) shots.push({ p, x: f.x, y: f.y, at: f.at });
      p.fire = down;
    }
    // Earliest frame first, so two shots at one crow in one step go to whoever pressed first (sort is stable).
    shots.sort((a, b) => a.at - b.at);

    const out: RumbleOut[] = [];
    for (const s of shots) {
      let best = -1;
      let bestD = RADIUS;
      this.crows.forEach((c, i) => {
        const d = Math.hypot(c.x - s.x, c.y - s.y);
        if (d <= bestD) [best, bestD] = [i, d];
      });
      if (best < 0) {
        out.push({ player: s.p.id, kind: "miss" });
        continue;
      }
      this.crows.splice(best, 1);
      s.p.crows++;
      out.push({ player: s.p.id, kind: "hit" });
    }
    return out;
  }

  places(): Places {
    const groups = new Map<number, number[]>();
    for (const p of this.players) groups.set(p.crows, [...(groups.get(p.crows) ?? []), p.id]);
    return [...groups.entries()].sort((a, b) => b[0] - a[0]).map(([, ids]) => ids);
  }
}
