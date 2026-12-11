// Whether a double tap on a button counts: only on a freed button. Frost and slime wiped from most of it, all of
// its ropes cut, and not burnt down. Lichtkegel has nothing to free: the light only helps the player find it.

import type { PowerLoad } from "../../protocol/PowerLoad";
import type { PowerPlay } from "../../protocol/PowerPlay";
import { slimeBackMs, WIPED, type Rect, type Rope } from "./power-rules";
import type { WipeMask } from "./wipe-mask";

/** What the finger has done to the covers this question, and where the buttons sit. */
export type PowerState = { rects: Rect[]; ropes: Rope[]; cut: Set<number>; frost: WipeMask | null; slime: WipeMask | null };

export function freed(button: number, loads: PowerLoad[], state: PowerState, now: number): boolean {
  const on = (play: PowerPlay) => loads.find((l) => l.play === play);
  const fire = on("lauffeuer");
  if (fire?.burns_at != null && now >= fire.burns_at) return false;
  const rect = state.rects[button];
  if (on("eiszeit") && (!state.frost || state.frost.cleared(rect) < WIPED)) return false;
  const slime = on("glibber");
  if (slime) {
    if (!state.slime) return false;
    state.slime.refill(now, slimeBackMs(slime.count));
    if (state.slime.cleared(rect) < WIPED) return false;
  }
  if (on("verschnuert") && state.ropes.some((r, i) => r.button === button && !state.cut.has(i))) return false;
  return true;
}
