// Run with `bun test` in crates/mediagram-game/client. A world of the Kopfnuss arena makes its one move each time
// the round on it reaches a new question: what counts as a question in each kind of round, and when a move is due.
import { expect, test } from "bun:test";
import { BeatPlayer, beatOf } from "../src/tv/kopfnuss/arena-beat";
import { arenaView } from "../src/tv/kopfnuss/arena-view";
import type { KopfnussScene } from "../src/protocol/KopfnussScene";

const scene = (stage: unknown) => ({ round: 0, rounds: 5, part: "Spruchreif", double: false, stage }) as KopfnussScene;
const guest = (kind: string, inner: object) => scene({ stage: "guest", scene: { kind, scene: inner } });

test("a new question is one beat", () => {
  const beats = new BeatPlayer();
  expect(beats.next(1)).toBe(false); // the first look: nothing has changed yet
  expect(beats.next(1)).toBe(false);
  expect(beats.next(2)).toBe(true);
  expect(beats.next(2)).toBe(false); // once per question, not once per frame
});

test("a tv joining mid-round plays no old beats", () => {
  const beats = new BeatPlayer();
  expect(beats.next(5)).toBe(false);
  expect(beats.next(6)).toBe(true);
  expect(beats.next(6)).toBe(false);
});

test("a round that starts over begins quietly, and its first question is a beat again", () => {
  const beats = new BeatPlayer();
  beats.next(4);
  expect(beats.next(0)).toBe(false); // the result card between two rounds counts nothing
  expect(beats.next(1)).toBe(true);
  expect(beats.next(1)).toBe(false);
});

test("each guest kind counts its own items", () => {
  for (const kind of ["quiz", "poster", "tap_set", "letztes_wort", "preisfrage", "buzz_round"]) {
    expect([kind, beatOf(guest(kind, { round: 3, rounds: 5 }))]).toEqual([kind, 3]);
  }
  expect(beatOf(guest("kritzelei", { turn: 2, turns: 4 }))).toBe(2);
  expect(beatOf(scene({ stage: "hill", round: 4, climbers: [] }))).toBe(4);
  expect(beatOf(scene({ stage: "question", quiz: { round: 2, rounds: 3, stage: { stage: "open" } } }))).toBe(0);
  expect(beatOf(scene({ stage: "standings", title: "Spruchreif", rows: [], ends_at: 0 }))).toBe(0);
  expect(beatOf(guest("cards", {}))).toBe(0); // a game the show does not play as a round counts nothing
});

test("the arena's view carries the beat", () => {
  expect(arenaView(guest("buzz_round", { round: 3, rounds: 5 }), []).beat).toBe(3);
  expect(arenaView(scene({ stage: "pick", categories: [], done: [], closes_at: 0 }), []).beat).toBe(0);
});
