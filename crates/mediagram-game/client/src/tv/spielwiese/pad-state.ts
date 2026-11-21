import type { PadThrow } from "../../protocol/PadThrow";
import type { ServerMsg } from "../../protocol/ServerMsg";
import { DelayStats } from "./pad-delay";

export type PadFrame = { x: number; y: number; buttons: number; at: number };
type PadMsg = Extract<ServerMsg, { t: "pad" }>;

/** A phone that stays silent this long has let go of its stick. */
const STALE_MS = 500;
/** A frame this much newer than the last is a reloaded phone whose counter restarted. */
const RELOAD_MS = 1000;

type Entry = { seq: number; at: number; receivedAt: number; frame: PadFrame };

/** The newest stick position of every player, and the throws not yet taken. */
export class PadState {
  readonly delay = new DelayStats();
  private players = new Map<number, Entry>();
  private throws: { player: number; at: number; throw: PadThrow }[] = [];

  /** `receivedAt` is the TV's estimate of the host clock on arrival. */
  apply(m: PadMsg, receivedAt: number) {
    const last = this.players.get(m.player);
    if (last && m.seq <= last.seq && m.at <= last.at + RELOAD_MS) return;
    this.players.set(m.player, {
      seq: m.seq,
      at: m.at,
      receivedAt,
      frame: { x: m.x, y: m.y, buttons: m.buttons, at: m.at },
    });
    this.delay.add(receivedAt - m.at);
    if (m.throw) this.throws.push({ player: m.player, at: m.at, throw: m.throw });
  }

  latest(player: number, now: number): PadFrame {
    const e = this.players.get(player);
    if (!e || now - e.receivedAt > STALE_MS) return { x: 0, y: 0, buttons: 0, at: 0 };
    return e.frame;
  }

  takeThrows() {
    const t = this.throws;
    this.throws = [];
    return t;
  }
}
