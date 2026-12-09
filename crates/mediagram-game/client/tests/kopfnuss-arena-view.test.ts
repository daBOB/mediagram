import { expect, test } from "bun:test";
import { arenaView } from "../src/tv/kopfnuss/arena-view";
import type { KopfnussScene } from "../src/protocol/KopfnussScene";
import type { PlayerInfo } from "../src/protocol/PlayerInfo";

const players = [
  { id: 7, name: "Fox", color: "#fff", avatar: "fox", score: 0, connected: true, leader: true },
  { id: 3, name: "Panda", color: "#000", avatar: "panda", score: 0, connected: true, leader: false },
] satisfies PlayerInfo[];
const scene = (stage: unknown) => ({ kind: "kopfnuss", round: 1, rounds: 3, stage }) as KopfnussScene;

test("arena selects the reveal set during quiz reveal", () => {
  const view = arenaView(scene({ stage: "question", quiz: { stage: { stage: "reveal" } } }), players);
  expect(view.kind).toBe("reveal");
});

test("the hill stands on the 3D pyramid, two steps to a slab", () => {
  const view = arenaView(scene({ stage: "hill", climbers: [{ player: 7, step: 16 }, { player: 3, step: 3 }] }), players);
  expect(view.kind).toBe("climb");
  expect(view.players.map((p) => [p.id, p.step])).toEqual([[7, 8], [3, 2]]);
});

test("arena passes the fact winner to the winner scene", () => {
  const view = arenaView(scene({ stage: "fact", winner: 3 }), players);
  expect(view.kind).toBe("fact");
  expect(view.winner).toBe(3);
});

test("under a bumper the arena already stands where the round plays", () => {
  expect(arenaView(scene({ stage: "bumper", film: "climb", title: "Gipfelsturm", ends_at: 0 }), players).kind).toBe("climb");
  expect(arenaView(scene({ stage: "bumper", film: "questions", title: "Fragerunde", ends_at: 0 }), players).kind).toBe("pick");
});

test("between the show's steps the arena stands in the door hall", () => {
  for (const stage of [
    { stage: "guest", scene: { kind: "quiz" } },
    { stage: "standings", title: "Spruchreif", rows: [], ends_at: 0 },
    { stage: "skipped", title: "Kritzelei", reason: "Das Zeichenbrett ist nicht da.", ends_at: 0 },
  ]) {
    expect(arenaView(scene(stage), players).kind).toBe("pick");
  }
});

test("during the practice round the arena waits in the door hall", () => {
  expect(arenaView(scene({ stage: "practice", play: "glibber", how: "", index: 1, of: 5, done: [], ends_at: 0 }), players).kind).toBe("pick");
});
