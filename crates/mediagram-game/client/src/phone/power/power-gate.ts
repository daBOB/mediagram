// Whether a double tap on a button counts: only on a freed button. Its ice tapped off, slime wiped from most of
// it, all of its ropes cut, and not burnt down. Lichtkegel has nothing to free: the light only helps the player
// find it.

import type { PowerLoad } from "../../protocol/PowerLoad";
import type { PowerPlay } from "../../protocol/PowerPlay";
import type { Ice } from "./ice";
import { ICE_REST_MS, slimeBackMs, WIPED, type Rect, type Rope } from "./power-rules";
import type { WipeMask } from "./wipe-mask";

/** What the finger has done to the covers this question, and where the buttons sit. */
export type PowerState = {
  rects: Rect[];
  ropes: Rope[];
  cut: Set<number>;
  /** When each cut rope was cut and how far along it (0 at its top), for its ends falling. */
  cutAt: Map<number, { at: number; u: number }>;
  ice: Ice | null;
  slime: WipeMask | null;
};

export function freed(button: number, loads: PowerLoad[], state: PowerState, now: number): boolean {
  const on = (play: PowerPlay) => loads.find((l) => l.play === play);
  const fire = on("lauffeuer");
  if (fire?.burns_at != null && now >= fire.burns_at) return false;
  const rect = state.rects[button];
  if (on("eiszeit")) {
    // the tapping that broke the last layer runs on for a moment: those taps must not answer
    const broke = state.ice?.brokeAt(button) ?? null;
    if (broke === null || now < broke + ICE_REST_MS) return false;
  }
  const slime = on("glibber");
  // with ice on the keys the goo is in the ice: there is nothing to rub
  if (slime && !on("eiszeit")) {
    if (!state.slime) return false;
    state.slime.refill(now, slimeBackMs(slime.count));
    if (state.slime.cleared(rect) < WIPED) return false;
  }
  if (on("verschnuert") && state.ropes.some((r, i) => r.button === button && !state.cut.has(i))) return false;
  return true;
}
