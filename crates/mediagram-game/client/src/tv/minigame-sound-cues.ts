// Which sound each mini game makes when, worked out from its scene alone, in Kopfnuss's game-show
// voices and with its once-per-key bookkeeping, as Preisfrage does. The same moments sound the same
// in every game: a chime for something new on the TV, a beep as the phones open, a click for each
// player who is done, the last three seconds ticking, a bell for a solution, a ta-da for a winner,
// a falling zap for someone who is out, the buzzer for a buzz. The final ranking has the ceremony's
// jingle. A game played as a round of the Kopfnuss show brings these sounds along.

import type { BuzzRoundScene } from "../protocol/BuzzRoundScene";
import type { DreifelderScene } from "../protocol/DreifelderScene";
import type { KritzeleiScene } from "../protocol/KritzeleiScene";
import type { LetztesWortScene } from "../protocol/LetztesWortScene";
import type { PosterScene } from "../protocol/PosterScene";
import type { QuizScene } from "../protocol/QuizScene";
import type { TapSetScene } from "../protocol/TapSetScene";
import { cuesDue, type Cue, type SoundState } from "./kopfnuss/kopfnuss-sound-cues";

type Due<S> = (state: SoundState, scene: S, now: number, lookaheadMs?: number) => (Cue & { at: number })[];

/** A game's picker from what names its stage on the TV and the cues that stage has. */
const due =
  <S>(stage: (scene: S) => string, cues: (scene: S, since: number) => Cue[]): Due<S> =>
  (state, scene, now, lookaheadMs) =>
    cuesDue(state, stage(scene), (since) => cues(scene, since), now, lookaheadMs);

const ticks = (id: string | number, closesAt: number): Cue[] => [3, 2, 1].map((s) => ({ key: `tick ${id} ${s}`, sound: "tick", at: closesAt - s * 1000 }));
/** One click for each of `players` who gets done while the TV watches. */
const clicks = (id: string | number, players: number[]): Cue[] => players.map((p) => ({ key: `done ${id} ${p}`, sound: "pickDone", onlyChanges: true }));

/** The quiz, and Grenzfall and Spruchreif, which are asked as quiz questions. */
export const quizSoundsDue = due<QuizScene>(
  // the question's reading time and its open buttons are one stage here: its chime plays once
  (s) => `${s.round} ${s.stage.stage === "intro" || s.stage.stage === "open" ? "ask" : s.stage.stage}`,
  ({ round: r, stage: st }, since) => {
    if (st.stage === "reveal") return [{ key: `reveal ${r}`, sound: "reveal", at: since }];
    if (st.stage === "final") return [];
    return [
      { key: `question ${r}`, sound: "round", at: since },
      { key: `go ${r}`, sound: "go", at: st.opens_at },
      ...(st.stage === "open" ? clicks(r, st.answered) : []),
      ...ticks(r, st.closes_at),
    ];
  },
);

export const posterSoundsDue = due<PosterScene>(
  (s) => `${s.round} ${s.stage.stage}`,
  ({ round: r, stage: st }, since) => {
    switch (st.stage) {
      case "showing":
        return [{ key: `poster ${r}`, sound: "round", at: since }, ...st.locked.map((p): Cue => ({ key: `wrong ${r} ${p}`, sound: "zap", onlyChanges: true }))];
      case "reveal":
        return [{ key: `reveal ${r}`, sound: st.winner === null ? "reveal" : "chosen", at: since }];
      case "final":
        return [];
    }
  },
);

/** Eulenspiegel and Im Bilde. */
export const buzzRoundSoundsDue = due<BuzzRoundScene>(
  (s) => `${s.round} ${s.stage.stage}${s.stage.stage === "floor" ? ` ${s.stage.player}` : ""}`,
  ({ round: r, stage: st }, since) => {
    switch (st.stage) {
      case "open":
        // the buzzers open again after a wrong answer: each opening beeps, the picture chimes once
        return [{ key: `picture ${r}`, sound: "round", at: since }, { key: `go ${r} ${st.opens_at}`, sound: "go", at: st.opens_at }, ...ticks(`${r} ${st.closes_at}`, st.closes_at)];
      case "floor":
        // keyed by when the TV saw it: the same player may buzz twice for one picture
        return [{ key: `buzz ${r} ${st.player} ${since}`, sound: "buzz", at: since }];
      case "solution":
        return [{ key: `solution ${r}`, sound: st.winner === null ? "reveal" : "chosen", at: since }];
      case "final":
        return [];
    }
  },
);

/** Gleich und Gleich and Der Reihe nach. */
export const tapSetSoundsDue = due<TapSetScene>(
  (s) => `${s.round} ${s.stage.stage}`,
  ({ round: r, stage: st }, since) => {
    switch (st.stage) {
      case "announce":
        return [{ key: `set ${r}`, sound: "round", at: since }];
      case "play":
        return [{ key: `go ${r}`, sound: "go", at: st.opens_at }, ...clicks(r, st.done), ...ticks(r, st.closes_at)];
      case "solution":
        return [{ key: `solution ${r}`, sound: "reveal", at: since }];
      case "scores":
        return [{ key: `scores ${r}`, sound: "chosen", at: since }];
      case "final":
        return [];
    }
  },
);

/** How long after the answer's bell the fall of those who stood wrong is heard. */
const OUT_AFTER_MS = 500;

export const dreifelderSoundsDue = due<DreifelderScene>(
  (s) => `${s.round} ${s.stage.stage}`,
  ({ round: r, stage: st }, since) => {
    switch (st.stage) {
      case "question":
        return [{ key: `question ${r}`, sound: "round", at: since }, { key: `go ${r}`, sound: "go", at: st.opens_at }, ...clicks(r, st.answered), ...ticks(r, st.closes_at)];
      case "reveal":
        return [{ key: `reveal ${r}`, sound: "reveal", at: since }, ...(st.eliminated.length ? [{ key: `out ${r}`, sound: "zap", at: since + OUT_AFTER_MS } satisfies Cue] : [])];
      case "final":
        return [];
    }
  },
);

export const kritzeleiSoundsDue = due<KritzeleiScene>(
  (s) => `${s.turn} ${s.stage.stage}`,
  ({ turn: t, stage: st }, since) => {
    switch (st.stage) {
      case "handover":
        return [{ key: `turn ${t}`, sound: "round", at: since }];
      case "drawing":
        // once a turn: coming back from "who got it?" starts no new drawing
        return [{ key: `draw ${t}`, sound: "go", at: since }, ...(st.clock.ends_at === null ? [] : ticks(`${t} ${st.clock.ends_at}`, st.clock.ends_at))];
      case "reveal":
        return [{ key: `reveal ${t}`, sound: st.guesser === null ? "reveal" : "chosen", at: since }];
      case "look":
      case "picking":
      case "final":
        return [];
    }
  },
);

/** A buzz itself is the buzzer, which Letztes Wort's screen plays on its own. */
export const letztesWortSoundsDue = due<LetztesWortScene>(
  (s) => `${s.round} ${s.host} ${s.stage.stage}`,
  ({ round: r, host, stage: st }, since) => {
    switch (st.stage) {
      case "host_up":
        return [{ key: `host ${r} ${host}`, sound: "round", at: since }];
      case "open":
        return [{ key: `go ${r} ${st.opens_at}`, sound: "go", at: st.opens_at }];
      case "round_end":
        return [{ key: `end ${r}`, sound: st.winner === null ? "reveal" : "chosen", at: since }];
      case "floor":
      case "final":
        return [];
    }
  },
);
