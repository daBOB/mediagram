import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { arenaView, besidePlace, hillPlace, rowPlace, spotOf, worldOfPart } from "../src/tv/kopfnuss/arena-view";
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
  const open = { stage: "open", question: { category: "Sport", text: "?", options: [], image: null }, opens_at: 0, closes_at: 9, answered: [] };
  const asked = arenaView(scene({ stage: "question", quiz: { stage: open }, thrown: [] }, "Stammpublikum"), players);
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

test("a guest round is announced on its own stage, the way it will be played", () => {
  const announced = arenaView(scene({ stage: "announce", title: "Spruchreif", game: "spruchreif", ends_at: 1 }, "Spruchreif"), players);
  expect([announced.kind, announced.set, announced.camera]).toEqual(["guest", "Orchard", "Camera_Orchard"]);
});

test("the Hot Seat plays on its own stage, with the seat's figure taken out of the row", () => {
  const hot = arenaView(scene({ stage: "hot_seat", scene: { seat: 3, index: 1, of: 2, category: "Sport", moment: { moment: "bets" } } }, "Hot Seat"), players);
  expect([hot.kind, hot.set, hot.camera, hot.seat]).toEqual(["guest", "HotSeat", "Camera_HotSeat", 3]);
  expect(arenaView(scene({ stage: "pick" }), players).seat).toBeNull();
});

test("the host's place in a guest round is the one right of the last player", () => {
  expect(besidePlace(4, 8)).toBe(6); // four stand on places 2 to 5 of eight
  expect(besidePlace(1, 8)).toBe(4);
  expect(besidePlace(8, 8)).toBe(8); // a full row: one step past its end
  expect(besidePlace(10, 8)).toBe(8);
  expect(besidePlace(0, 8)).toBe(5); // nobody at the table yet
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

test("every step the show can name has a world: a renamed step must not fall back to the door hall unseen", () => {
  const show = readFileSync(new URL("../../src/kopfnuss_show.rs", import.meta.url), "utf8");
  const titles = [...show.matchAll(/(?:guest\(|title: )"([^"]+)"/g)].map((m) => m[1]);
  expect(new Set(titles).size).toBe(14);
  for (const title of titles) {
    const world = worldOfPart(title, "guest");
    expect([title, world === "Doors" ? title === "Qual der Wahl" : world !== null]).toEqual([title, true]);
  }
});

test("climbers who share a step stand on its cubes, never beside the hill", () => {
  expect([0, 1, 2].map((peer) => hillPlace(peer, 3))).toEqual([0, 1, -1]); // step 3 has 18 cubes: room for all
  expect([0, 1, 2].map((peer) => hillPlace(peer, 20))).toEqual([0, 0, 0]); // the summit is one cube
  expect([0, 1, 2, 3].map((peer) => hillPlace(peer, 18))).toEqual([0, 1, -1, 1]); // three cubes: one each side at most
});

test("a game drawn on the Gipfelsturm plays in its own world, and the pyramid stays loaded for the climb", () => {
  const drawn = (stage: unknown, game: string) => ({ ...scene(stage, "Gipfelsturm"), drawn: game }) as KopfnussScene;
  const guest = arenaView(drawn({ stage: "guest", scene: { kind: "quiz", scene: { round: 1 } } }, "Spruchreif"), players);
  expect([guest.kind, guest.set, guest.hold]).toEqual(["guest", "Orchard", ["Orchard", "Pyramid", "Winner"]]);
  // the show's own questions are asked on the studio floor there too
  const asked = arenaView(drawn({ stage: "question", quiz: { stage: { stage: "reveal" } } }, "Qual der Wahl"), players);
  expect([asked.kind, asked.set]).toEqual(["reveal", "Quiz"]);
});

test("the intro walks tonight's players in on the staircase, and the first round's world loads under it", () => {
  const intro = { stage: "intro", film: "intro", order: [3], walk_from: 31_000, walk_ms: 4500, ends_at: 38_000 };
  const view = arenaView(scene(intro, "Kopfnuss"), players, () => 32_000);
  expect([view.kind, view.set, view.camera]).toEqual(["entrance", "Entrance", "Camera_Entrance"]);
  expect(view.players.map((p) => p.id)).toEqual([3]); // who joined during the film comes on with the rounds
  expect(view.hold).toContain("Doors");
  expect(view.entrance?.now()).toBe(32_000);
  expect(arenaView(scene({ stage: "bumper" }), players).entrance).toBeNull();
});
