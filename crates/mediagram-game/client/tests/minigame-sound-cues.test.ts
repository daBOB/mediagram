// Run with `bun test` in crates/mediagram-game/client.
import { expect, test } from "bun:test";
import { newSoundState, type Cue, type SoundState } from "../src/tv/kopfnuss/kopfnuss-sound-cues";
import {
  buzzRoundSoundsDue,
  dreifelderSoundsDue,
  kritzeleiSoundsDue,
  letztesWortSoundsDue,
  posterSoundsDue,
  quizSoundsDue,
  tapSetSoundsDue,
} from "../src/tv/minigame-sound-cues";

type Due<S> = (state: SoundState, scene: S, now: number, lookaheadMs?: number) => (Cue & { at: number })[];

/** The sounds a TV plays that sees `frames` one after another, each as `time sound`. */
function heard<S>(due: Due<S>, frames: [number, unknown][]): string[] {
  const state = newSoundState();
  return frames.flatMap(([now, scene]) => due(state, scene as S, now, 0).map((c) => `${c.at} ${c.sound}`));
}

const question = {};

test("a quiz question chimes, beeps as the buttons open, clicks per answer, ticks its last seconds and rings at the answer", () => {
  const ask = (stage: object) => ({ round: 2, rounds: 8, stage: { question, opens_at: 3000, closes_at: 13000, ...stage } });
  const sounds = heard(quizSoundsDue, [
    [0, ask({ stage: "intro" })],
    [3000, ask({ stage: "open", answered: [] })],
    [5000, ask({ stage: "open", answered: [7] })],
    [10000, ask({ stage: "open", answered: [7] })],
    [11000, ask({ stage: "open", answered: [7, 8] })],
    [12000, ask({ stage: "open", answered: [7, 8] })],
    [12500, { round: 2, rounds: 8, stage: { stage: "reveal", question, correct: 1, results: [], ends_at: 17000 } }],
    [12600, { round: 2, rounds: 8, stage: { stage: "reveal", question, correct: 1, results: [], ends_at: 17000 } }],
  ]);
  expect(sounds).toEqual(["0 round", "3000 go", "5000 pickDone", "10000 tick", "11000 pickDone", "11000 tick", "12000 tick", "12500 reveal"]);
});

test("a TV that joins a running question hears no clicks for answers already in", () => {
  const scene = { round: 1, rounds: 8, stage: { stage: "open", question, opens_at: 0, closes_at: 60000, answered: [1, 2] } };
  expect(heard(quizSoundsDue, [[20000, scene]])).toEqual(["20000 round"]);
});

test("a poster chimes, zaps a wrong guess and cheers its winner", () => {
  const showing = (locked: number[]) => ({ round: 1, rounds: 5, stage: { stage: "showing", image: "", started_at: 0, step_ms: 2000, steps: 8, locked } });
  const reveal = (winner: number | null) => ({ round: 1, rounds: 5, stage: { stage: "reveal", image: "", title: "", winner, points: 0, ends_at: 9000 } });
  expect(heard(posterSoundsDue, [[0, showing([])], [4000, showing([3])], [6000, reveal(2)]])).toEqual(["0 round", "4000 zap", "6000 chosen"]);
  expect(heard(posterSoundsDue, [[0, showing([])], [6000, reveal(null)]])).toEqual(["0 round", "6000 reveal"]);
});

test("a buzz round sounds the buzzer for each buzz and beeps when the buzzers reopen", () => {
  const at = (stage: object) => ({ title: "Im Bilde", ask: "", category: null, image: "", round: 3, rounds: 8, seats: [], stage });
  const sounds = heard(buzzRoundSoundsDue, [
    [0, at({ stage: "open", opens_at: 1000, closes_at: 30000 })],
    [1000, at({ stage: "open", opens_at: 1000, closes_at: 30000 })],
    [5000, at({ stage: "floor", player: 4 })],
    [8000, at({ stage: "open", opens_at: 8400, closes_at: 30000 })],
    [8400, at({ stage: "open", opens_at: 8400, closes_at: 30000 })],
    [9000, at({ stage: "floor", player: 4 })],
    [11000, at({ stage: "solution", answer: "", also: [], winner: 4 })],
  ]);
  expect(sounds).toEqual(["0 round", "1000 go", "5000 buzz", "8400 go", "9000 buzz", "11000 chosen"]);
});

test("a tap set chimes, beeps at the start, clicks for each player done, and rings for solution and scores", () => {
  const at = (stage: object) => ({ title: "", task: "", round: 1, rounds: 3, topics: null, stage });
  const sounds = heard(tapSetSoundsDue, [
    [0, at({ stage: "announce", opens_at: 4000 })],
    [4000, at({ stage: "play", opens_at: 4000, closes_at: 34000, playing: [1, 2], done: [] })],
    [9000, at({ stage: "play", opens_at: 4000, closes_at: 34000, playing: [1, 2], done: [2] })],
    [20000, at({ stage: "solution", solution: {} })],
    [24000, at({ stage: "scores", solution: {}, rows: [], of: 5 })],
  ]);
  expect(sounds).toEqual(["0 round", "4000 go", "9000 pickDone", "20000 reveal", "24000 chosen"]);
});

test("Dreifelder zaps after the bell when someone falls out", () => {
  const ask = { round: 1, rounds: 12, alive: [1, 2], out: [], stage: { stage: "question", question, opens_at: 2000, closes_at: 12000, answered: [] } };
  const reveal = (eliminated: number[]) => ({ round: 1, rounds: 12, alive: [1], out: [], stage: { stage: "reveal", question, correct: 0, picks: [], eliminated, ends_at: 20000 } });
  expect(heard(dreifelderSoundsDue, [[0, ask], [2000, ask], [9500, reveal([2])], [10000, reveal([2])]])).toEqual(["0 round", "2000 go", "9500 reveal", "10000 zap"]);
  expect(heard(dreifelderSoundsDue, [[0, ask], [9500, reveal([])], [10000, reveal([])]])).toEqual(["0 round", "9500 reveal"]);
});

test("Kritzelei chimes for the new drawer, beeps once as the drawing starts, ticks to the end and cheers a guess", () => {
  const at = (stage: object) => ({ turn: 2, turns: 6, drawer: 1, board: true, topic: null, stage });
  const clock = { ends_at: 60000, left_ms: 0, total_ms: 50000 };
  const sounds = heard(kritzeleiSoundsDue, [
    [0, at({ stage: "handover" })],
    [5000, at({ stage: "look", clock })],
    [10000, at({ stage: "drawing", clock })],
    [30000, at({ stage: "picking", clock: { ends_at: null, left_ms: 30000, total_ms: 50000 } })],
    [33000, at({ stage: "drawing", clock: { ends_at: 63000, left_ms: 0, total_ms: 50000 } })],
    [60000, at({ stage: "drawing", clock: { ends_at: 63000, left_ms: 0, total_ms: 50000 } })],
    [61000, at({ stage: "reveal", word: "", guesser: 3, ends_at: 66000 })],
  ]);
  expect(sounds).toEqual(["0 round", "10000 go", "60000 tick", "61000 chosen"]);
});

test("Letztes Wort chimes for the round's host, beeps whenever the buzzers open and marks the round's end", () => {
  const at = (stage: object) => ({ round: 1, rounds: 6, question: "", host: 5, holder: null, out: [], stage });
  const sounds = heard(letztesWortSoundsDue, [
    [0, at({ stage: "host_up" })],
    [4000, at({ stage: "open", opens_at: 7000 })],
    [7000, at({ stage: "open", opens_at: 7000 })],
    [9000, at({ stage: "floor", player: 2, buzz: 1 })],
    [10000, at({ stage: "open", opens_at: 10400 })],
    [10400, at({ stage: "open", opens_at: 10400 })],
    [30000, at({ stage: "round_end", winner: 2, next_host: 6 })],
  ]);
  // the buzz itself is the buzzer, which the screen plays on its own
  expect(sounds).toEqual(["0 round", "7000 go", "10400 go", "30000 chosen"]);
});
