// Run with `bun test kopfnuss-arena-answers` in crates/mediagram-game/client.
import { expect, test } from "bun:test";
import { FIELD, fieldPlace, standOf } from "../src/tv/kopfnuss/arena-answers";
import { arenaView } from "../src/tv/kopfnuss/arena-view";
import type { KopfnussScene } from "../src/protocol/KopfnussScene";
import type { PlayerInfo } from "../src/protocol/PlayerInfo";

const player = (id: number, name: string): PlayerInfo => ({ id, name, color: "#fff", avatar: "fox", score: 0, connected: true, leader: id === 7 });
const players = [player(7, "Ana"), player(3, "Ben"), player(5, "Cem"), player(9, "Dana")];
const scene = (stage: unknown) => ({ kind: "kopfnuss", round: 1, rounds: 3, part: "Qual der Wahl", stage }) as KopfnussScene;
const question = { category: "Geografie", text: "Welches Land?", options: ["Peru", "Chile", "Ecuador", "Kuba"], image: null };
const asked = (quiz: unknown, thrown: unknown[] = []) => arenaView(scene({ stage: "question", category: "Geografie", quiz: { round: 1, rounds: 3, stage: quiz }, thrown, from: null }), players);

test("while a question is open the four answers lie on the floor and nobody has moved", () => {
  const view = asked({ stage: "open", question, opens_at: 0, closes_at: 9, answered: [7] });
  expect(view.answers?.labels).toEqual(question.options);
  expect(view.answers?.correct).toBeNull();
  for (const p of players) expect(standOf(view, p.id)).toBeNull();
});

test("at the reveal each character stands on the field of its answer, and who gave none stays back", () => {
  const results = [{ player: 7, choice: 1, ms: 900, points: 800 }, { player: 3, choice: 1, ms: 2000, points: 700 }, { player: 5, choice: 3, ms: 100, points: 0 }, { player: 9, choice: null, ms: null, points: 0 }];
  const view = asked({ stage: "reveal", question, correct: 1, results, ends_at: 9 });
  expect(view.answers?.correct).toBe(1);
  const [ana, ben, cem] = [standOf(view, 7)!, standOf(view, 3)!, standOf(view, 5)!];
  for (const [x] of [ana, ben]) expect(Math.abs(x - FIELD.xs[1])).toBeLessThan(FIELD.w / 2);
  expect(ana[0]).not.toBe(ben[0]);
  expect(Math.abs(cem[0] - FIELD.xs[3])).toBeLessThan(0.01);
  expect(standOf(view, 9)).toBeNull();
});

test("however many share a field, all of them stand on it", () => {
  for (const peers of [1, 2, 3, 5, 8]) {
    for (let peer = 0; peer < peers; peer++) {
      const [x, z] = fieldPlace(2, peer, peers);
      expect(Math.abs(x - FIELD.xs[2])).toBeLessThanOrEqual(FIELD.w / 2 - 0.4);
      expect(Math.abs(z - FIELD.z)).toBeLessThanOrEqual(FIELD.d / 2 - 0.4);
    }
  }
});

test("a vote's result names every throw, and a question who plays under which power play", () => {
  const hits = [{ from: 7, to: 3, play: "glibber" }, { from: 9, to: 3, play: "eiszeit" }];
  const resolved = arenaView(scene({ stage: "resolve", categories: ["A", "B", "C", "D"], votes: [1, 1, 0, 2], chosen: 3, hits, ends_at: 4200 }), players);
  expect(resolved.throws).toEqual({ key: 4200, hits });
  const view = asked({ stage: "open", question, opens_at: 0, closes_at: 9, answered: [] }, [{ player: 3, plays: ["glibber", "eiszeit"] }]);
  expect(view.throws).toBeNull();
  expect([...view.under]).toEqual([[3, ["glibber", "eiszeit"]]]);
  const revealed = asked({ stage: "reveal", question, correct: 0, results: [], ends_at: 9 }, [{ player: 3, plays: ["glibber"] }]);
  expect(revealed.under.size).toBe(0);
});
