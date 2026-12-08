// Small rules of the tap set screens (Gleich und Gleich, Der Reihe nach), kept apart from the drawing.

/** The time left as the phone shows it: 28_000 → "0:28". */
export function clockText(leftMs: number): string {
  const seconds = Math.max(0, Math.ceil(leftMs / 1000));
  return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}`;
}

/**
 * Whether a tap may go out from `screen`: not while the tap sent from this very screen is still on
 * its way. Every screen the host sends is a new one, also the same step again after a reconnect
 * that lost the tap, so the keys never stay dead.
 */
export function mayTap<Screen extends object>(screen: Screen, sentFrom: Screen | null): boolean {
  return screen !== sentFrom;
}

/** How long a new name's keys rest: as long as every table of the game lets a tap settle before the next question opens. */
const NAME_REST_MS = 400;

/**
 * Whether a name shown at `shownAt` takes taps yet. The next name appears under the same two keys, so
 * without the rest the second tap of a double tap would place it before the player has read it.
 */
export function rested(now: number, shownAt: number): boolean {
  return now - shownAt >= NAME_REST_MS;
}

/** The share of the play time left, from 1 down to 0, for the time bar. */
export function shareLeft(now: number, opensAt: number, closesAt: number): number {
  return Math.min(1, Math.max(0, (closesAt - now) / (closesAt - opensAt)));
}

/** Whether a word of `text` is longer than `max` letters and would not fit its key or card at full size. */
export function hasLongWord(text: string, max: number): boolean {
  return text.split(/\s+/).some((word) => [...word].length > max);
}
