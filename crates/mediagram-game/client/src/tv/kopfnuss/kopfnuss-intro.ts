// The show's opening on the TV: the intro film, then each player walks in on their beat, called by the announcer.
// The host's intro stage times it; this says what is on at a given moment.

import type { KopfnussStage } from "../../protocol/KopfnussStage";

export type IntroStage = Extract<KopfnussStage, { stage: "intro" }>;

/** The intro film's length: it has to start within about 2 s to be over by the walk-in (the host allows 31.5 s). */
export const INTRO_FILM_MS = 30_040;
export const introUrl = (film: string) => `/kopfnuss-intro/${film}.mp4`;
/** The announcer's call, with the sting and the cheer, for a player with this avatar. */
export const entranceUrl = (avatar: string | null) => `/kopfnuss-intro/entrance-${avatar ?? "anyone"}.ogg`;
/** A beat's sound that has not started this long after its beat is left out: it would call the next one on. */
export const LATE_SOUND_MS = 400;

/** Who walks in at server time `now`, and how far into their beat (ms); null under the film and once all are in. */
export function walkerAt(stage: IntroStage, now: number): { id: number; index: number; into: number } | null {
  const index = Math.floor((now - stage.walk_from) / stage.walk_ms);
  if (now < stage.walk_from || index >= stage.order.length) return null;
  return { id: stage.order[index], index, into: now - stage.walk_from - index * stage.walk_ms };
}
