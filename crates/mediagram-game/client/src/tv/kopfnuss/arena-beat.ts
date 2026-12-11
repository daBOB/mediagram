// One move per question: each world of the Kopfnuss arena has a single prop that moves once when the round on it
// reaches a new item (the barrier lifts, a pear drops, the chair turns). What counts as an item, and when a move
// is due.

import type { KopfnussScene } from "../../protocol/KopfnussScene";

/** The number of the item a round is on: a guest round's question or turn, the hill's round; 0 where nothing counts. */
export function beatOf(scene: KopfnussScene): number {
  const stage = scene.stage;
  if (stage.stage === "hill") return stage.round;
  if (stage.stage !== "guest") return 0;
  const guest = stage.scene;
  switch (guest.kind) {
    case "quiz":
    case "poster":
    case "tap_set":
    case "letztes_wort":
    case "preisfrage":
    case "buzz_round":
      return guest.scene.round;
    case "kritzelei":
      return guest.scene.turn;
    default:
      return 0;
  }
}

/** Says when the world's move is due: each time the count goes up. Not on the first look (a TV that joins in
 *  the middle of a round plays no old moves), and not when the count falls back as a new round begins. */
export class BeatPlayer {
  private last: number | null = null;

  next(beat: number): boolean {
    const moved = this.last !== null && beat > this.last;
    this.last = beat;
    return moved;
  }
}
