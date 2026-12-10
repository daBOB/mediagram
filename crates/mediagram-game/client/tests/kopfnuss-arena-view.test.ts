import { expect, test } from "bun:test";
import { arenaView, rowPlace, spotOf, worldOfPart } from "../src/tv/kopfnuss/arena-view";
import type { KopfnussScene } from "../src/protocol/KopfnussScene";
import type { PlayerInfo } from "../src/protocol/PlayerInfo";

const players = [
  { id: 7, name: "Fox", color: "#fff", avatar: "fox", score: 0, connected: true, leader: true },
  { id: 3, name: "Panda", color: "#000", avatar: "panda", score: 0, connected: true, leader: false },
] satisfies PlayerInfo[];
const scene = (stage: unknown, part = "Qual der Wahl") => ({ kind: "kopfnuss", round: 1, rounds: 3, part, stage }) as KopfnussScene;

test("arena selects the reveal set during quiz reveal", () => {
  const view = arenaView(scene({ stage: "question", quiz: { stage: { stage: "reveal" } } }), players);
  expect(view.kind).toBe("reveal");
});

test("the hill stands on its own 20 steps in 3D", () => {
  const view = arenaView(scene({ stage: "hill", climbers: [{ player: 7, step: 13 }, { player: 3, step: 3 }] }, "Gipfelsturm"), players);
  expect([view.kind, view.set, view.camera]).toEqual(["climb", "Pyramid", "Camera_Climb"]);
  expect(view.players.map((p) => [p.id, p.step])).toEqual([[7, 13], [3, 3]]);
  expect(spotOf(view.set, 0, 13)).toBe("ClimbSpot_13");
});

test("each step of the show plays in its world", () => {
  const worlds = {
    Kritzelei: "Desk", "Gleich und Gleich": "Chamber", "Der Reihe nach": "Chamber", Spruchreif: "Orchard", "Poster-Raten": "Billboard",
    Grenzfall: "Border", "Letztes Wort": "Council", Preisfrage: "Depot", Eulenspiegel: "Mirrors", "Im Bilde": "Darkroom",
  };
  for (const [part, world] of Object.entries(worlds)) expect([part, worldOfPart(part, "guest")]).toEqual([part, world]);
  expect(worldOfPart("Qual der Wahl", "pick")).toBe("Doors");
  expect(worldOfPart("Qual der Wahl", "resolve")).toBe("Doors");
  expect(worldOfPart("Qual der Wahl", "question")).toBe("Quiz");
  expect(worldOfPart("Stammpublikum", "pick")).toBe("Evening");
  expect(worldOfPart("Stammpublikum", "resolve")).toBe("Evening");
  expect(worldOfPart("Stammpublikum", "question")).toBe("Quiz");
  expect(worldOfPart("Gipfelsturm", "hill")).toBe("Pyramid");
  expect(worldOfPart("Gipfelsturm", "fact")).toBe("Winner");
  expect(worldOfPart("Gipfelsturm", "final")).toBe("Winner");
  expect(worldOfPart("Spruchreif", "bumper")).toBeNull();
});

test("a guest round stands on its world's own eight spots, seen by its world's camera", () => {
  const view = arenaView(scene({ stage: "guest", scene: { kind: "quiz", scene: { round: 1, rounds: 5 } } }, "Spruchreif"), players);
  expect([view.kind, view.set, view.camera, view.hold]).toEqual(["guest", "Orchard", "Camera_Orchard", ["Orchard"]]);
  expect([spotOf("Orchard", 0, 0), spotOf("Orchard", 7, 0)]).toEqual(["OrchardSpot_1", "OrchardSpot_8"]);
  expect([spotOf("Doors", 2, 0), spotOf("Quiz", 2, 0), spotOf("Winner", 2, 0)]).toEqual(["CategorySpot_2", "PlayerSpot_2", "WinnerSpot"]);
});

test("Stammpublikum votes in the evening hall and answers in the quiz studio", () => {
  const vote = arenaView(scene({ stage: "pick", categories: [], done: [], closes_at: 0 }, "Stammpublikum"), players);
  expect([vote.kind, vote.set, vote.camera]).toEqual(["pick", "Evening", "Camera_Evening"]);
  expect(vote.hold).toEqual(["Evening", "Quiz"]); // the step goes back and forth between its two worlds: both stay
  const asked = arenaView(scene({ stage: "question", quiz: { stage: { stage: "question" } } }, "Stammpublikum"), players);
  expect([asked.kind, asked.set, asked.camera]).toEqual(["question", "Quiz", "Camera_Question"]);
});

test("arena passes the fact winner to the winner scene", () => {
  const view = arenaView(scene({ stage: "fact", winner: 3 }), players);
  expect(view.kind).toBe("fact");
  expect(view.winner).toBe(3);
  expect(view.hold).toContain("Winner"); // whatever the step is called by then, the world on show is held
});

test("a bumper names the next world, and the arena already stands in it under the film", () => {
  const view = arenaView(scene({ stage: "bumper", film: "spruchreif", title: "Spruchreif", ends_at: 0 }, "Grenzfall"), players);
  expect([view.set, view.hold, view.camera]).toEqual(["Orchard", ["Orchard"], "Camera_Orchard"]);
  const climb = arenaView(scene({ stage: "bumper", film: "climb", title: "Gipfelsturm", ends_at: 0 }, "Gipfelsturm"), players);
  expect([climb.kind, climb.set, climb.hold]).toEqual(["climb", "Pyramid", ["Pyramid", "Winner"]]);
  const questions = arenaView(scene({ stage: "bumper", film: "questions", title: "Qual der Wahl", ends_at: 0 }), players);
  expect([questions.kind, questions.set, questions.camera]).toEqual(["pick", "Doors", "Camera_Pick"]);
});

test("the card after a guest round and a step that falls out stay in the step's world", () => {
  for (const stage of [
    { stage: "standings", title: "Spruchreif", rows: [], ends_at: 0 },
    { stage: "skipped", title: "Spruchreif", reason: "", ends_at: 0 },
  ]) {
    expect(arenaView(scene(stage, "Spruchreif"), players).set).toBe("Orchard");
  }
});

test("a step the arena has no world for waits in the door hall", () => {
  const practice = arenaView(scene({ stage: "practice", play: "glibber", how: "", index: 1, of: 5, done: [], ends_at: 0 }, "Übungsrunde"), players);
  expect([practice.kind, practice.set, practice.camera]).toEqual(["pick", "Doors", "Camera_Pick"]);
  const unknown = arenaView(scene({ stage: "guest", scene: { kind: "quiz", scene: { round: 1, rounds: 5 } } }, "Ein neues Spiel"), players);
  expect([unknown.kind, unknown.set, unknown.camera]).toEqual(["pick", "Doors", "Camera_Pick"]);
});

test("more players than a world has places share its row from end to end", () => {
  expect([0, 1, 5].map((i) => rowPlace(i, 6, 6))).toEqual([0, 1, 5]); // everyone on a place of their own
  expect([rowPlace(0, 8, 6), rowPlace(7, 8, 6)]).toEqual([0, 5]); // eight in the six-place door hall: the ends stay
  expect(rowPlace(3, 8, 6)).toBeCloseTo(15 / 7); // and the others stand between the places
});

test("a small group stands in the middle of the row, each on a place", () => {
  expect([0, 1, 2, 3].map((i) => rowPlace(i, 4, 8))).toEqual([2, 3, 4, 5]);
  expect([0, 1, 2].map((i) => rowPlace(i, 3, 8))).toEqual([2, 3, 4]); // an odd gap: half a step left, never between two places
  expect([0, 1].map((i) => rowPlace(i, 2, 6))).toEqual([2, 3]);
  expect(rowPlace(0, 1, 6)).toBe(2);
});
