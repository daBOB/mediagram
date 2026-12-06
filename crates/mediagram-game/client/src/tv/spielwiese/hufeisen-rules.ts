import type { MinigameRules, Places, RumbleOut } from "./minigame";
import type { PadState } from "./pad-state";

/** The post stands this far down the lane; a throw of full strength overshoots it. */
export const POST = 8;
/** Metres a full-strength throw flies. */
const MAX_THROW = 12;
/** Degrees a full-left or full-right aim turns the throw away from the lane. */
const MAX_ANGLE = 25;
/** A shoe this close to the post has looped it. */
const RINGER = 0.15;
export const THROWS = 3;

export type Shoe = { x: number; y: number };
type Player = { id: number; shoes: Shoe[] };

/**
 * Coordinates: the thrower stands at the origin, y runs down the lane toward the post at (0, POST),
 * x is positive to the thrower's right. Nothing here is random, so there is no seed.
 * The phone buzzes its own throw, so the TV sends no rumble.
 */
export class HufeisenRules implements MinigameRules {
  private players: Player[];

  constructor(playerIds: number[]) {
    this.players = playerIds.map((id) => ({ id, shoes: [] }));
  }

  step(_dt: number, pads: PadState, _now: number): RumbleOut[] {
    for (const { player, throw: t } of pads.takeThrows()) {
      const p = this.players.find((q) => q.id === player);
      if (!p || p.shoes.length >= THROWS) continue;
      const reach = t.strength * MAX_THROW;
      const a = (t.angle * MAX_ANGLE * Math.PI) / 180;
      p.shoes.push({ x: reach * Math.sin(a), y: reach * Math.cos(a) });
    }
    return [];
  }

  /** The landed shoes of a player, in throwing order. */
  shoes(id: number): readonly Shoe[] {
    return this.players.find((p) => p.id === id)?.shoes ?? [];
  }

  /** Metres each landed shoe counts: its distance to the post, or 0 for a ringer. */
  distances(id: number): number[] {
    return this.shoes(id).map((s) => {
      const d = Math.hypot(s.x, s.y - POST);
      return d <= RINGER ? 0 : d;
    });
  }

  /** Throws not yet made count a full post distance, so a round cut short is read the same as a played one. */
  total(id: number): number {
    const d = this.distances(id);
    return d.reduce((a, b) => a + b, 0) + (THROWS - d.length) * POST;
  }

  places(): Places {
    const groups = new Map<number, number[]>();
    for (const p of this.players) {
      // Rounded so sums that differ only by float noise still tie.
      const key = Math.round(this.total(p.id) * 1e6);
      groups.set(key, [...(groups.get(key) ?? []), p.id]);
    }
    return [...groups.entries()].sort((a, b) => a[0] - b[0]).map(([, ids]) => ids);
  }
}
