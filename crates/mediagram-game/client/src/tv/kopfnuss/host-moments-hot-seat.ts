// The walnut and the Hot Seat. He keeps quiet through the betting and the seat's half minute, and has one word
// when the answers come up and the run was a poor one.

import type { HotSeatScene } from "../../protocol/HotSeatScene";
import type { HostMoment } from "./host-moments";

/** A run with this many right answers or fewer is a poor one. */
const POOR = 2;

/** His moment on the Hot Seat, coming from `was` (null when the round has only just begun). */
export function hotSeatMoment(was: HotSeatScene | null, now: HotSeatScene): HostMoment | null {
  const m = now.moment;
  const entered = was?.moment.moment !== "resolve" || was.seat !== now.seat;
  if (m.moment !== "resolve" || !entered || m.right > POOR) return null;
  return { groups: ["Hot Seat, after a poor half minute"], until: m.ends_at, key: `hot seat ${m.ends_at}` };
}

/** The seat's time on the clock, and the others' time to bet: nobody is to be talked to then. */
export const hotSeatBusy = (scene: HotSeatScene) => scene.moment.moment === "run" || scene.moment.moment === "bets";
