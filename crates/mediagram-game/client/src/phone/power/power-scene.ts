// Where the answer keys sit under power plays, and which power plays are on.

import type { PowerLoad } from "../../protocol/PowerLoad";
import type { PowerPlay } from "../../protocol/PowerPlay";
import { darkCells, type Rect } from "./power-rules";

export const loadOf = (loads: PowerLoad[], play: PowerPlay) => loads.find((l) => l.play === play);

/** Where the buttons sit: a 2×2 grid as on the TV, or cells of a 3×3 grid in the dark. */
export function buttonRects(n: number, loads: PowerLoad[], opensAt: number): Rect[] {
  // the keys' share of the block that is left free around each: a little more between the four large keys
  const pad = loadOf(loads, "lichtkegel") ? 0.015 : 0.02;
  if (loadOf(loads, "lichtkegel")) {
    return darkCells(opensAt).slice(0, n).map((c) => ({ x: (c % 3) / 3 + pad, y: Math.floor(c / 3) / 3 + pad, w: 1 / 3 - 2 * pad, h: 1 / 3 - 2 * pad }));
  }
  return [...Array(n).keys()].map((i) => ({ x: (i % 2) / 2 + pad, y: Math.floor(i / 2) / 2 + pad, w: 0.5 - 2 * pad, h: 0.5 - 2 * pad }));
}
