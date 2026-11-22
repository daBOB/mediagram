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

export const resultLine = (points: number): string => `+${points} ${points === 1 ? "Punkt" : "Punkte"}`;

/** Competition place per group of tied players: after a tie for 1st the next group is 3rd, as the host scores it. */
export function places(order: number[][]): number[] {
  let better = 0;
  return order.map((group) => {
    const place = better + 1;
    better += group.length;
    return place;
  });
}

/** Whole seconds left until `startsAt` (server ms), or null once it has begun. */
export function countdownText(startsAt: number, now: number): string | null {
  return now < startsAt ? String(Math.ceil((startsAt - now) / 1000)) : null;
}
