// What a finger that lifts from a key under a power play did.

import type { DoubleTap } from "./double-tap";
import type { Ice } from "./ice";
import { ICE_REST_MS } from "./power-rules";

type Point = [number, number];

/**
 * Touch `id` lifts at `now` over key `on` (or beside the keys), at `at` in the answer area.
 * A tap on a key with ice left goes to the ice: "crack", or "break" when that layer gave way. Otherwise the
 * number of the key the lift answers with, when it completes a double tap, or null. For a moment after a key's
 * last layer broke the tapping runs on: those taps count for nothing, not even as half of a double tap.
 */
export function lifted(taps: DoubleTap, ice: Ice | null, id: number, on: number | null, now: number, at: Point): "crack" | "break" | number | null {
  if (on !== null && ice && taps.wasTap(id, now)) {
    // a tap on ice is spent on the ice, and is never the first half of a double tap
    if (ice.left(on) > 0) {
      const hit = ice.tap(on, now, at);
      taps.forget(id);
      return hit;
    }
    const broke = ice.brokeAt(on);
    if (broke !== null && now < broke + ICE_REST_MS) {
      taps.forget(id);
      return null;
    }
  }
  return taps.up(id, now, on);
}
