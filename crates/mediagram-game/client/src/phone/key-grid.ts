// How the answer keys of a choice are laid out on the controller, so every option is on screen at once.

import type { ChoiceOption } from "../protocol/ChoiceOption";

/** Columns and rows for `count` keys: two by two for the usual four, three across from five on. */
export function keyGrid(count: number): { cols: number; rows: number } {
  if (count <= 1) return { cols: 1, rows: 1 };
  if (count === 2) return { cols: 2, rows: 1 };
  if (count <= 4) return { cols: 2, rows: 2 };
  return { cols: 3, rows: count <= 6 ? 2 : 3 };
}

/** How large an answer is written on its key: long answers smaller, and everything a step smaller once the
 *  keys themselves are small (five and more). */
export function keyText(label: string, count: number): "big" | "mid" | "small" {
  const step = (label.length > 18 ? 2 : label.length > 11 ? 1 : 0) + (count > 4 ? 1 : 0);
  return (["big", "mid", "small"] as const)[Math.min(2, step)];
}

/** The buzz round's screen: its first key is the buzzer, drawn as one big round button. The host sends it as
 *  a choice like any other, so its label is what tells it apart. */
export const isBuzz = (options: ChoiceOption[]) => options[0]?.label === "BUZZ!";
