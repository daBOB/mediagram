// When the TV plays a round's bumper film, and when it shows the round's name instead.

import { effectsGain, type TvSettings } from "../settings/tv-settings";

/** The film's length; the host's stage lasts a moment longer. */
export const FILM_MS = 5800;
/** A page that comes to the stage later than this shows the name: a film started now would run into the round. */
export const LATE_MS = 500;

export const bumperUrl = (film: string) => `/kopfnuss-bumpers/${film}.mp4`;

export function bumperFace(endsAt: number, now: number, failed: boolean): "film" | "card" {
  return failed || endsAt - now < FILM_MS - LATE_MS ? "card" : "film";
}

/** As loud as the TV's effects. The effects' gain passes 1 at the top levels; a film's volume may not. */
export function bumperVolume(s: TvSettings): { muted: boolean; volume: number } {
  const volume = Math.min(1, effectsGain(s));
  return { muted: volume === 0, volume };
}
