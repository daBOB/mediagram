// Small rules of the picture rounds' TV screen (Eulenspiegel, Im Bilde), kept apart from the drawing.
import type { BuzzSeatState } from "../protocol/BuzzSeatState";

const NOTES: Record<BuzzSeatState, string> = { waiting: "", passed: "passt", out: "raus", answering: "antwortet", right: "richtig!" };

/** What the TV writes under a player's token. */
export function seatNote(state: BuzzSeatState): string {
  return NOTES[state];
}
