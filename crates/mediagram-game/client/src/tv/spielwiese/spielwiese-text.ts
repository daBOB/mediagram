import type { Minigame } from "../../protocol/Minigame";

/** The minigames in play order, as the TV names them. */
export const MINIGAMES: Minigame[] = ["wiesenlauf", "kraehenschreck", "hufeisen", "seifenkiste"];

const NAMES: Record<Minigame, string> = {
  wiesenlauf: "Wiesenlauf",
  kraehenschreck: "Krähenschreck",
  hufeisen: "Hufeisen",
  seifenkiste: "Seifenkiste",
};

export const minigameName = (m: Minigame): string => NAMES[m];

export const resultLine = (_place: number, points: number): string =>
  `+${points} ${points === 1 ? "Punkt" : "Punkte"}`;

/** Whole seconds left until `startsAt` (server ms), or null once it has begun. */
export function countdownText(startsAt: number, now: number): string | null {
  return now < startsAt ? String(Math.ceil((startsAt - now) / 1000)) : null;
}
