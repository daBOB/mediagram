import type { ClientMsg } from "../../protocol/ClientMsg";
import type { PadThrow } from "../../protocol/PadThrow";

const MIN_GAP_MS = 1000 / 60;
const KEEPALIVE_MS = 250;

/**
 * Turns the pad's live state into a bounded stream of frames: at most 60 a second while
 * something changes, one every 250 ms while held still so the TV can tell a still hand
 * from a dead phone. `now` is any monotonic clock; `serverNow` stamps the frames.
 */
export class PadSender {
  private x = 0;
  private y = 0;
  private buttons = 0;
  private sent: { x: number; y: number; buttons: number } | null = null;
  private lastSendAt = -Infinity;
  private seq = 0;
  private stopped = false;

  constructor(
    private send: (m: ClientMsg) => void,
    private now: () => number,
    private serverNow: () => number,
  ) {}

  set(x: number, y: number, buttons: number) {
    this.x = x;
    this.y = y;
    this.buttons = buttons;
    this.tick();
  }

  /** Called every animation frame: flushes a held-back change, else the keepalive. */
  tick() {
    if (this.stopped) return;
    const since = this.now() - this.lastSendAt;
    const changed =
      !this.sent || this.sent.x !== this.x || this.sent.y !== this.y || this.sent.buttons !== this.buttons;
    if ((changed && since >= MIN_GAP_MS) || (!changed && since >= KEEPALIVE_MS)) this.emit();
  }

  throwNow(t: PadThrow) {
    if (!this.stopped) this.emit(t);
  }

  stop() {
    this.stopped = true;
  }

  private emit(t?: PadThrow) {
    const { x, y, buttons } = this;
    this.sent = { x, y, buttons };
    this.lastSendAt = this.now();
    this.send({ t: "pad", seq: this.seq++, at: this.serverNow(), x, y, buttons, ...(t && { throw: t }) });
  }
}
