import type { GameKind } from "../protocol/GameKind";
import { HOW_TO, POWER_PLAYS_INTRO, SHOW_PART_HOW_TO } from "./how-to";

/** The announcement before the practice round names this; the host calls it the same (kopfnuss_show_views.rs). */
export const POWER_PLAYS = "Power-Plays";

/** How a step of a show goes: a guest round's game, one of the show's own parts by its title, or the power plays. */
export function howToOf(title: string, game: GameKind | null): readonly string[] {
  if (game) return HOW_TO[game];
  if (title === POWER_PLAYS) return POWER_PLAYS_INTRO;
  return (SHOW_PART_HOW_TO as Record<string, readonly string[]>)[title] ?? [];
}
