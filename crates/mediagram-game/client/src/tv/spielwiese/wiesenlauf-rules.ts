import { PAD } from "../../phone/pad/pad-buttons";
import { seeded } from "../fluechtig/stadtplan-art";
import type { MinigameRules, Places, RumbleOut } from "./minigame";
import type { PadState } from "./pad-state";

/** Metres per second at full stick. */
export const SPEED = 4;
/** A dash runs at this multiple of SPEED for DASH_TIME; the next may start DASH_COOLDOWN after it began. */
const DASH_FACTOR = 2;
const DASH_TIME = 0.4;
const DASH_COOLDOWN = 2;
/** A flower is picked by getting this close. */
export const PICK_RADIUS = 0.8;
/** The fence is a square 20 m across, centred on the origin: room to chase, small enough to see everyone. */
export const HALF_FIELD = 10;
/** Flowers stay this far inside the fence so none sits where a pick would be half over it. */
const MARGIN = 1;

type Player = { id: number; x: number; y: number; flowers: number; dashLeft: number; cooldown: number };
type Flower = { x: number; y: number };

export class WiesenlaufRules implements MinigameRules {
  /** Always this many flowers on the meadow: a picked one grows back elsewhere, so the race never starves. */
  static readonly FLOWERS = 8;
  readonly players: Player[];
  readonly flowers: Flower[] = [];
  private rnd: () => number;

  constructor(playerIds: number[], seed: number) {
    this.rnd = seeded(seed);
    // Start on a ring so nobody begins on top of someone else.
    this.players = playerIds.map((id, i) => {
      const a = (i / playerIds.length) * Math.PI * 2;
      return { id, x: Math.cos(a) * 3, y: Math.sin(a) * 3, flowers: 0, dashLeft: 0, cooldown: 0 };
    });
    while (this.flowers.length < WiesenlaufRules.FLOWERS) this.flowers.push(this.newFlower());
  }

  private newFlower(): Flower {
    const span = (HALF_FIELD - MARGIN) * 2;
    return { x: (this.rnd() - 0.5) * span, y: (this.rnd() - 0.5) * span };
  }

  step(dt: number, pads: PadState, now: number): RumbleOut[] {
    const out: RumbleOut[] = [];
    for (const p of this.players) {
      const pad = pads.latest(p.id, now);
      if (pad.buttons & PAD.a && p.cooldown === 0 && p.dashLeft === 0) {
        p.dashLeft = DASH_TIME;
        p.cooldown = DASH_COOLDOWN;
      }
      p.cooldown = Math.max(0, p.cooldown - dt); // ticks from the step the dash began in
      // The dash is time-sliced so a long step still gives exactly DASH_TIME of double speed.
      const fast = Math.min(dt, p.dashLeft);
      p.dashLeft -= fast;
      const reach = SPEED * (fast * DASH_FACTOR + (dt - fast));
      const len = Math.hypot(pad.x, pad.y);
      const k = len > 1 ? 1 / len : 1;
      p.x = clamp(p.x + pad.x * k * reach);
      p.y = clamp(p.y + pad.y * k * reach);
      for (let i = 0; i < this.flowers.length; i++) {
        if (Math.hypot(this.flowers[i].x - p.x, this.flowers[i].y - p.y) > PICK_RADIUS) continue;
        p.flowers++;
        this.flowers[i] = this.newFlower();
        out.push({ player: p.id, kind: "hit" });
      }
    }
    return out;
  }

  places(): Places {
    const groups = new Map<number, number[]>();
    for (const p of this.players) groups.set(p.flowers, [...(groups.get(p.flowers) ?? []), p.id]);
    return [...groups.entries()].sort((a, b) => b[0] - a[0]).map(([, ids]) => ids);
  }
}

const clamp = (v: number) => Math.max(-HALF_FIELD, Math.min(HALF_FIELD, v));
