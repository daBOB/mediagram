import type { PadThrow } from "../../protocol/PadThrow";
import { pointing, wrap } from "./aim-map";
import type { MotionSample } from "./motion";

const WINDOW_MS = 500;
const FULL_STRENGTH = 25; // m/s2 of peak acceleration that counts as a full throw
const WEAK_BELOW = 2.5; // a peak under this is a hand drifting, not a swing

const clamp = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, v));

/** The last half second of motion; `release` turns it into one throw. */
export class SwingBuffer {
  private samples: MotionSample[] = [];

  push(s: MotionSample): void {
    this.samples.push(s);
    const cutoff = s.t - WINDOW_MS;
    while (this.samples.length && this.samples[0].t < cutoff) this.samples.shift();
  }

  release(now: number, reference: number): PadThrow {
    const recent = this.samples.filter((s) => s.t >= now - WINDOW_MS && s.t <= now);
    const latest = this.samples[this.samples.length - 1];
    const peak = Math.max(0, ...recent.map((s) => Math.hypot(...s.a)));
    const strength = peak < WEAK_BELOW ? 0.1 : clamp(peak / FULL_STRENGTH, 0.1, 1);
    const angle = latest ? clamp(wrap(pointing(latest.q).yaw - reference) / (Math.PI / 4), -1, 1) : 0;
    return { strength, angle };
  }
}
