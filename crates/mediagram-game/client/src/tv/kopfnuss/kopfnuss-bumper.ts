// When the TV plays a round's bumper film, and when it shows the round's name instead.

import { effectsGain, type TvSettings } from "../settings/tv-settings";

/** The film's length; the host's stage lasts a moment longer. */
export const FILM_MS = 5800;
/** A page that comes to the stage later than this shows the name: a film started now would run into the round. */
export const LATE_MS = 500;

export const bumperUrl = (film: string) => `/kopfnuss-bumpers/${film}.mp4`;

/** How long a film of `length` ms still has to start; one that starts later would run into what follows it. */
const startBy = (endsAt: number, now: number, length: number) => endsAt - now - (length - LATE_MS);

export function bumperFace(endsAt: number, now: number, failed: boolean, length = FILM_MS): "film" | "card" {
  return failed || startBy(endsAt, now, length) < 0 ? "card" : "film";
}

/** As loud as the TV's effects. The effects' gain passes 1 at the top levels; a film's volume may not. */
export function bumperVolume(s: TvSettings): { muted: boolean; volume: number } {
  const volume = Math.min(1, effectsGain(s));
  return { muted: volume === 0, volume };
}

type Started = { currentTime: number };
type Counted = {
  requestVideoFrameCallback(shown: () => void): unknown;
  getVideoPlaybackQuality(): { totalVideoFrames: number; droppedVideoFrames: number };
};

/** A film that hangs while loading shows nothing and reports nothing: when its time to start is up and it is
 * still at its first moment, `giveUp` puts the round's name there instead. Returns the cancel. */
export function watchStart(film: Started, endsAt: number, now: number, giveUp: () => void, length = FILM_MS): () => void {
  const timer = setTimeout(() => film.currentTime === 0 && giveUp(), startBy(endsAt, now, length));
  return () => clearTimeout(timer);
}

/** One playback's numbers: the wait for the first picture when it comes, and the frame counts from the cancel,
 * which the end of the stage calls. A film that started too late never reaches its own end. */
export function watchStats(film: Counted, name: string, show: (line: string) => void): () => void {
  const asked = performance.now();
  film.requestVideoFrameCallback(() => show(`${name}: Start ${Math.round(performance.now() - asked)} ms`));
  return () => {
    const q = film.getVideoPlaybackQuality();
    show(`${name}: ${q.totalVideoFrames} Bilder · ${q.droppedVideoFrames} verloren`);
  };
}
