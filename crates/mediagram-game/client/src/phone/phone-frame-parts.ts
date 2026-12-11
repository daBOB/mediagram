// What the controller's left grip shows, worked out apart from the drawing so it can be tested.

import type { PowerPlay } from "../protocol/PowerPlay";

/** The bag's three slots: a power play or an empty slot. */
export function slots(bag: PowerPlay[]): (PowerPlay | null)[] {
  return [0, 1, 2].map((i) => bag[i] ?? null);
}

/** "2.400 Punkte". */
export function points(score: number): string {
  return `${score.toLocaleString("de-DE")} ${score === 1 ? "Punkt" : "Punkte"}`;
}

/** The ink for writing on a grip of `color` (`#rrggbb`): white, or dark ink where the colour is light. */
export function gripInk(color: string): "#ffffff" | "#1b2440" {
  const [r, g, b] = [1, 3, 5].map((i) => parseInt(color.slice(i, i + 2), 16) / 255);
  return 0.2126 * r + 0.7152 * g + 0.0722 * b > 0.55 ? "#1b2440" : "#ffffff";
}
