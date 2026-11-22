import { PAD } from "../../phone/pad/pad-buttons";
import { seeded } from "../seeded";
import type { MinigameRules, Places, RumbleOut } from "./minigame";
import type { PadState } from "./pad-state";

/** Metres down the hill. A clean line takes about 50 s, so a few bumps still fit the 60 s round. */
export const TRACK_LENGTH = 800;
/** Metres from the centreline to either edge. */
export const HALF_WIDTH = 4;
/** The hill's pull in m/s^2. */
const SLOPE = 4;
/** Drag per second; slope / drag caps a cart near 16 m/s, so the round is decided by the line, not by the hill. */
const DRAG = 0.25;
/** Extra drag per second off the track: grass and ruts, roughly a quarter of the speed left after a second. */
const OFF_TRACK_DRAG = 1.4;
/** m/s^2 of braking; a cart at full speed stops in under two seconds. */
const BRAKE = 10;
/** Sideways m/s at top speed with the wheel hard over. */
const STEER = 6;
/** Seconds a cart stands still after a hay bale. */
export const BALE_STOP = 1;
/** A cart this close to a bale's middle (metres along, metres across) has hit it. */
const BALE_REACH = { s: 1.5, d: 1.2 };
const BALES = 8;
/** The first bales sit well down the hill so every cart has picked up speed, the last well before the line. */
const BALE_FROM = 80;
const BALE_TO = TRACK_LENGTH - 40;

export type Bale = { s: number; d: number };
export type Cart = {
  id: number;
  /** Metres along the track. */
  s: number;
  /** Metres right of the centreline. */
  d: number;
  v: number;
  /** Seconds of standing still left after a bale. */
  stopped: number;
  off: boolean;
  /** Round time at the line, or null while still on the hill. */
  finishedAt: number | null;
  /** Metres past the line at that step: how far ahead of a same-step finisher. */
  over: number;
};

/**
 * A track model, not free space: each cart is a distance `s` down a winding centreline, a lateral
 * offset `d` from it and a speed `v`. The wheel changes `d`, so the bends only show in the drawing;
 * they do not push the cart. Carts do not collide with each other: nobody is blocked by a rival.
 * A cart that hits a bale stops, then hops it and rolls on.
 */
export class SeifenkisteRules implements MinigameRules {
  readonly bales: Bale[] = [];
  private carts: Cart[];
  private time = 0;
  private bends: { amp: number; freq: number; phase: number }[];

  constructor(playerIds: number[], seed: number) {
    const rnd = seeded(seed);
    this.bends = [0, 1, 2].map((i) => ({ amp: 14 / (i + 1), freq: (0.012 + 0.01 * i) * (0.8 + rnd() * 0.4), phase: rnd() * 6.28 }));
    for (let i = 0; i < BALES; i++) {
      this.bales.push({ s: BALE_FROM + rnd() * (BALE_TO - BALE_FROM), d: (rnd() * 2 - 1) * (HALF_WIDTH - 1) });
    }
    this.carts = playerIds.map((id) => ({ id, s: 0, d: 0, v: 0, stopped: 0, off: false, finishedAt: null, over: 0 }));
  }

  /** Where the centreline lies sideways at distance `s`, for drawing; the same for every cart. */
  centre(s: number): number {
    return this.bends.reduce((x, b) => x + b.amp * Math.sin(b.freq * s + b.phase), 0);
  }

  cart(id: number): Cart {
    const c = this.carts.find((q) => q.id === id);
    if (!c) throw new Error(`no cart ${id}`);
    return c;
  }

  step(dt: number, pads: PadState, now: number): RumbleOut[] {
    this.time += dt;
    const out: RumbleOut[] = [];
    for (const c of this.carts) {
      if (c.finishedAt !== null) continue;
      const pad = pads.latest(c.id, now);
      if (c.stopped > 0) {
        c.stopped -= dt;
        c.v = 0;
        continue;
      }
      let accel = SLOPE - (c.off ? DRAG + OFF_TRACK_DRAG : DRAG) * c.v;
      if (pad.buttons & PAD.brake) accel -= BRAKE;
      c.v = Math.max(0, c.v + accel * dt);
      c.d += pad.x * STEER * (c.v / (SLOPE / DRAG)) * dt;
      const prev = c.s;
      c.s += c.v * dt;
      const off = Math.abs(c.d) > HALF_WIDTH;
      if (off && !c.off) out.push({ player: c.id, kind: "bump" });
      c.off = off;
      // Hit on the step that carries the cart across the bale, so a fast cart cannot skip over it.
      const bale = this.bales.find((b) => b.s >= prev - BALE_REACH.s && b.s <= c.s + BALE_REACH.s && Math.abs(b.d - c.d) < BALE_REACH.d);
      if (bale) {
        c.s = bale.s + BALE_REACH.s + 0.01;
        c.stopped = BALE_STOP;
        c.v = 0;
        out.push({ player: c.id, kind: "crash" });
      }
      if (c.s >= TRACK_LENGTH) {
        c.finishedAt = this.time;
        c.over = c.s - TRACK_LENGTH;
      }
    }
    return out;
  }

  /** Finishers in finishing order (earlier step, then further past the line), then everyone else by distance. */
  places(): Places {
    const done = this.carts.filter((c) => c.finishedAt !== null).sort((a, b) => a.finishedAt! - b.finishedAt! || b.over - a.over);
    const rest = this.carts.filter((c) => c.finishedAt === null).sort((a, b) => b.s - a.s);
    const groups: Places = [];
    let prev: Cart | undefined;
    for (const c of [...done, ...rest]) {
      const tie = prev && prev.finishedAt === c.finishedAt && (c.finishedAt === null ? prev.s === c.s : prev.over === c.over);
      if (tie) groups[groups.length - 1].push(c.id);
      else groups.push([c.id]);
      prev = c;
    }
    return groups;
  }
}
