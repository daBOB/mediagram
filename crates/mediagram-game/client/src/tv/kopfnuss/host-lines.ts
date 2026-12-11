// Which of the walnut's recorded lines he says at a moment. A line he has said does not come back before
// the third game night after it; when a moment has no line left he says nothing rather than repeat himself.

import type { HostMoment } from "./host-moments";

/** One recorded line, as the lines' list (`/kopfnuss-host/manifest.json`) names it. */
export type HostLine = { id: string; file: string; moment: string; label: string; seconds: number };
/** The lines he has said, each with the night (a date, year first) it was last said on. */
export type Said = Record<string, string>;

/** A line rests for this many game nights after the one it was said on. */
const REST_NIGHTS = 3;

/** Whether a line labelled `label` fits what the moment asks for: unlabelled lines fit any, a labelled one only
 *  its own (a pack names its categories with the pack's name in brackets). */
const fits = (label: string, wanted: string | undefined) =>
  wanted === undefined || label === "" || label === wanted || label === `${wanted} (Outquizzed)`;

/**
 * The line for `moment` on the night `night`, or null when he keeps quiet: no line of its groups is free,
 * none is short enough for the `roomMs` before the show moves on, or its joke was already told tonight.
 * Of the free lines one he has never said comes first. `draw` is a random number from 0 to 1.
 */
export function pickLine(lines: HostLine[], moment: HostMoment, said: Said, night: string, roomMs: number | null, draw: () => number): HostLine | null {
  const nights = [...new Set([...Object.values(said), night])];
  const free = (line: HostLine) => {
    const last = said[line.id];
    return last === undefined || nights.filter((other) => other > last).length >= REST_NIGHTS;
  };
  // a door's joke needs a line of its own: an unlabelled one would be about nothing
  const wanted = (line: HostLine) => (moment.oncePerNight ? line.label !== "" : true) && fits(line.label, moment.label);
  if (moment.oncePerNight && lines.some((line) => wanted(line) && said[line.id] === night)) return null;
  for (const group of moment.groups) {
    const ready = lines.filter((line) => line.moment === group && wanted(line) && free(line) && (roomMs === null || line.seconds * 1000 <= roomMs));
    const fresh = ready.filter((line) => !(line.id in said));
    const from = fresh.length > 0 ? fresh : ready;
    if (from.length > 0) return from[Math.min(from.length - 1, Math.floor(draw() * from.length))];
  }
  return null;
}

/** `said` with `line` said on `night`. */
export const remember = (said: Said, line: HostLine, night: string): Said => ({ ...said, [line.id]: night });
