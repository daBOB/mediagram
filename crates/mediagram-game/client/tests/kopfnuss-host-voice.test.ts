// Run with `bun test kopfnuss-host-voice` in crates/mediagram-game/client.
import { expect, test } from "bun:test";
import { pickLine, remember, type HostLine, type Said } from "../src/tv/kopfnuss/host-lines";
import { STING_MS, fixMoment, keepsQuiet, hostMoment, introLength } from "../src/tv/kopfnuss/host-moments";
import type { KopfnussScene } from "../src/protocol/KopfnussScene";
import type { PlayerInfo } from "../src/protocol/PlayerInfo";

const player = (id: number, score: number): PlayerInfo => ({ id, name: `P${id}`, color: "#fff", avatar: "fox", score, connected: true, leader: id === 1 });
const players = [player(1, 3000), player(2, 1200), player(3, 800), player(4, 400)];
const show = (stage: unknown, part = "Qual der Wahl") => ({ kind: "kopfnuss", round: 1, rounds: 10, part, double: false, stage }) as KopfnussScene;
const question = { category: "Sport", text: "Wie viele Ringe?", options: ["a", "b", "c", "d"], image: null };
const asked = (quiz: unknown) => show({ stage: "question", category: "Sport", quiz: { round: 1, rounds: 3, stage: quiz }, thrown: [], from: null });
const intro = asked({ stage: "intro", question, opens_at: 4000, closes_at: 16_000 });
const open = asked({ stage: "open", question, opens_at: 1000, closes_at: 9000, answered: [] });
const answers = (choices: (number | null)[], about = question) =>
  ({ stage: "reveal", question: about, correct: 1, results: choices.map((choice, i) => ({ player: i + 1, choice, ms: 1, points: 0 })), ends_at: 15_000 });
const reveal = (choices: (number | null)[], about = question) => asked(answers(choices, about));
const groups = (before: KopfnussScene | null, scene: KopfnussScene) => hostMoment(before, scene, players)?.groups ?? null;
const DOORS = "Proposals, by the categories on the doors";

test("he speaks after a reveal, by how many were right, and never while the answers are open", () => {
  expect(groups(intro, open)).toBeNull();
  expect(groups(open, reveal([0, 2, null, 3]))).toEqual(["Nobody right, more", "Nobody answers, nobody is right"]);
  expect(groups(open, reveal([1, 2, 0, 3]))).toEqual(["Only one right, more", "Only one right"]);
  expect(groups(open, reveal([1, 1, 0, 1]))).toEqual(["Several or all right"]);
  expect(groups(open, reveal([1, 1, 0, 0]))).toEqual(["Several or all right"]);
  expect(groups(open, show({ stage: "question", category: "x", quiz: { round: 1, rounds: 3, stage: answers([1, 1, 0, 0, 2, 3]) }, thrown: [], from: null }))).toEqual(["Wrong answers, more", "Wrong answers"]);
  // the same reveal sent again is the same moment, not a second one
  expect(groups(reveal([1, 1, 1, 1]), reveal([1, 1, 1, 1]))).toBeNull();
});

test("after an answer he has until the next clock: the show's own question is followed by a vote or a film", () => {
  expect(introLength(intro, 1000)).toBe(3000);
  expect(introLength(open, 1000)).toBeNull();
  expect(hostMoment(open, reveal([1, 1, 1, 1]), players, 3000)?.until).toBe(15_000);
  // a guest quiz shows its next question first, and he may talk into that
  const guestQuiz = (stage: unknown) => show({ stage: "guest", scene: { kind: "quiz", scene: { round: 1, rounds: 5, stage } } }, "Spruchreif");
  expect(hostMoment(guestQuiz({ stage: "open" }), guestQuiz(answers([1, 1, 1, 1])), players, 3500)?.until).toBe(18_500);
});

test("a football question gets the football joke, whatever the door", () => {
  const football = hostMoment(open, reveal([1, 0, 0, 0], { ...question, text: "Wer wurde 2014 Fußball-Weltmeister?" }), players)!;
  expect([football.groups[0], football.labels]).toEqual([DOORS, ["several wrong", "Sport, football"]]);
  expect(hostMoment(open, reveal([1, 0, 0, 0]), players)?.labels).not.toContain("Sport, football");
});

test("a reveal names what is true of it, for the lines that only fit then", () => {
  expect(hostMoment(open, reveal([null, null, null, null]), players)?.labels).toEqual(["nobody answered"]);
  expect(hostMoment(open, reveal([0, 2, null, 3]), players)?.labels).toEqual(["several wrong"]);
  expect(hostMoment(open, reveal([1, 1, 1, 1]), players)?.labels).toEqual(["all right"]);
  expect(hostMoment(open, reveal([1, 1, 1, null]), players)?.labels).toEqual([]);
  // one wrong answer is not "ihr"
  expect(hostMoment(open, reveal([1, 1, 0, null]), players)?.labels).toEqual([]);
  // from the show's second question on, and in every guest round, it is no longer the opening
  const second = { ...reveal([1, 1, 1, null]), round: 2 } as KopfnussScene;
  expect(hostMoment({ ...open, round: 2 } as KopfnussScene, second, players)?.labels).toEqual(["not first"]);
  const guestQuiz = (stage: unknown) => show({ stage: "guest", scene: { kind: "quiz", scene: { round: 1, rounds: 5, stage } } }, "Spruchreif");
  expect(hostMoment(guestQuiz({ stage: "open" }), guestQuiz(answers([1, 1, 1, null])), players)?.labels).toEqual(["not first"]);
});

test("a vote gets one line: a joke about the door, or a word on what was thrown", () => {
  const vote = (hits: unknown[]) => show({ stage: "resolve", categories: ["Musik", "Sport", "Alltag", "Geografie"], votes: [], chosen: 1, hits, ends_at: 4000 });
  const pick = show({ stage: "pick", categories: [], done: [], closes_at: 1 });
  expect(hostMoment(pick, vote([]), players, 3000)).toMatchObject({ groups: [DOORS], labels: ["Sport"], until: 7000, oncePerNight: true });
  const one = hostMoment(pick, vote([{ from: 1, to: 3, play: "glibber" }]), players)!;
  expect([one.groups, one.labels]).toEqual([["Glibber", "Power plays landing"], ["Glibber"]]);
  // several throws, or one at whoever leads, are worth a word on the throwing; what is true of them is named
  const two = hostMoment(pick, vote([{ from: 1, to: 3, play: "glibber" }, { from: 2, to: 3, play: "eiszeit" }]), players)!;
  expect([two.groups[0], two.labels]).toEqual(["Power plays, the best throw of a vote", ["Glibber", "several at one"]]);
  const same = hostMoment(pick, vote([{ from: 1, to: 3, play: "eiszeit" }, { from: 3, to: 4, play: "eiszeit" }]), players)!;
  expect([same.groups[0], same.labels]).toEqual(["Power plays, the best throw of a vote", ["Eiszeit", "same twice"]]);
  const lead = hostMoment(pick, vote([{ from: 2, to: 1, play: "eiszeit" }]), players)!;
  expect([lead.groups[0], lead.labels]).toEqual(["Power plays, the best throw of a vote", ["Eiszeit", "at the leader"]]);
  // nobody leads while the totals are level
  expect(hostMoment(pick, vote([{ from: 2, to: 1, play: "eiszeit" }]), players.map((p) => ({ ...p, score: 0 })))?.groups).toEqual(["Eiszeit, more", "Power plays landing"]);
  expect(groups(vote([]), vote([]))).toBeNull();
});

test("standings and guest rounds have their own words", () => {
  const rows = (totals: number[]) => totals.map((total, i) => ({ player: i + 1, place: i + 1, gained: 0, total }));
  const card = (title: string, totals: number[]) => show({ stage: "standings", title, rows: rows(totals), ends_at: 9000 }, title);
  const guestOf = (scene: unknown, part = "Spruchreif") => show({ stage: "guest", scene }, part);
  const film = show({ stage: "bumper", film: "x", title: "x", ends_at: 1 });
  const guest = guestOf({ kind: "quiz", scene: { round: 1, rounds: 5, stage: { stage: "open" } } });
  expect(groups(guest, card("Spruchreif", [5000, 4800, 900]))).toEqual(["Standings, a close race"]);
  expect(hostMoment(guest, card("Spruchreif", [5000, 2000, 900]), players)).toMatchObject({ groups: ["Standings, the leader, more", "Standings, last place"], everyOther: true, until: 9000 });
  expect(groups(guest, card("Im Bilde", [5000, 2000]))).toEqual(["After Im Bilde"]);
  expect(groups(film, guest)).toEqual(["Before Spruchreif"]);
  // with the beat after the film he has all of it, and the round's start after it is the same moment, not a second
  const beat = show({ stage: "announce", title: "Spruchreif", game: "spruchreif", again: false, understood: [], at_least: 12_700, ends_at: 45_000 }, "Spruchreif");
  // he speaks after the sting, and has until the earliest the round can go on
  expect(hostMoment(film, beat, players)).toMatchObject({ groups: ["Before Spruchreif"], until: 12_700, key: "before Spruchreif", after: STING_MS });
  expect(hostMoment(beat, guest, players)?.key).toBe("before Spruchreif");
  expect(keepsQuiet(beat)).toBe(false);
  expect(groups(guest, guest)).toBeNull();
  // a guest's quiz questions get the same word after their answer
  expect(groups(guest, guestOf({ kind: "quiz", scene: { round: 1, rounds: 5, stage: answers([1, 0, 0, 0]) } }))).toEqual(["Only one right, more", "Only one right"]);
  // he has until the round's first answer clock starts, and no room when it starts on the clock
  const starts = (scene: unknown) => hostMoment(film, guestOf(scene, "x"), players)?.until;
  expect(starts({ kind: "preisfrage", scene: { stage: { stage: "guessing", opens_at: 7000, closes_at: 30_000 } } })).toBe(7000);
  expect(starts({ kind: "poster", scene: { stage: { stage: "showing", started_at: 2000 } } })).toBe(2000);
  expect(starts({ kind: "kritzelei", scene: { stage: { stage: "handover" } } })).toBeUndefined();
  const drawing = (stage: unknown) => guestOf({ kind: "kritzelei", scene: { stage } }, "Kritzelei");
  expect(hostMoment(drawing({ stage: "picking" }), drawing({ stage: "reveal", word: "x", guesser: null, ends_at: 8000 }), players)).toMatchObject({ groups: ["A Kritzelei drawing, more", "Kritzelei reveal"], labels: [], everyOther: true, until: 8000 });
  expect(hostMoment(drawing({ stage: "picking" }), drawing({ stage: "reveal", word: "x", guesser: 2, ends_at: 8000 }), players)?.labels).toEqual(["guessed"]);
});

test("the hill and the end have their own words", () => {
  const hill = (moment: unknown) => show({ stage: "hill", steps: 20, climbers: [{ player: 1, step: 12 }], round: 1, quiz: {}, moment }, "Gipfelsturm");
  const window = hill({ moment: "window", closes_at: 10_000, holders: [], done: [] });
  expect(hostMoment(show({ stage: "bumper", film: "climb", title: "x", ends_at: 1 }), window, players)).toMatchObject({ groups: ["Gipfelsturm, the start"], until: 10_000 });
  expect(groups(window, window)).toBeNull();
  expect(groups(window, hill({ moment: "thrown", throws: [{ from: 2, to: 1, play: "bremsklotz" }], critical: [], ends_at: 5 }))).toEqual(["Gipfelsturm, Bremsklotz"]);
  expect(groups(window, hill({ moment: "thrown", throws: [{ from: 2, to: 1, play: "ausrutscher" }], critical: [2], ends_at: 5 }))).toEqual(["Gipfelsturm, the critical hit"]);
  expect(groups(window, hill({ moment: "thrown", throws: [], critical: [], ends_at: 5 }))).toBeNull();
  const moved = hostMoment(window, hill({ moment: "moved", climbs: [{ player: 1, steps: 2, braked: 0 }], ends_at: 5 }), players)!;
  expect([moved.groups, moved.until, moved.everyOther, moved.labels]).toEqual([["Gipfelsturm, a climb", "The leader, the Gipfelsturm"], undefined, true, ["two steps"]]);
  expect(hostMoment(window, hill({ moment: "moved", climbs: [{ player: 1, steps: 1, braked: 0 }], ends_at: 5 }), players)?.labels).toEqual([]);
  // the steps shown are the ones after the climb: a climber alone in front by one step is a nose ahead
  const race = (steps: number[], climbs: unknown[]) =>
    hostMoment(window, show({ stage: "hill", steps: 20, climbers: steps.map((step, i) => ({ player: i + 1, step })), round: 1, quiz: {}, moment: { moment: "moved", climbs, ends_at: 5 } }, "Gipfelsturm"), players)?.labels;
  expect(race([12, 11, 9], [{ player: 1, steps: 1, braked: 0 }])).toEqual(["one step ahead"]);
  expect(race([12, 12, 9], [{ player: 1, steps: 1, braked: 0 }])).toEqual([]);
  expect(race([12, 11, 9], [{ player: 2, steps: 1, braked: 0 }])).toEqual([]); // the one in front did not climb
  const summit = show({ stage: "fact", winner: 1, ends_at: 6000 }, "Gipfelsturm");
  expect(hostMoment(window, summit, players)).toMatchObject({ groups: ["Gipfelsturm, at the top"], until: 6000 });
  expect(groups(summit, show({ stage: "final", order: [1, 2] }, "Gipfelsturm"))).toEqual(["Show end, more", "Show end"]);
  expect(hostMoment(null, show({ stage: "practice", play: "eiszeit", how: "", index: 0, of: 5, done: [], ends_at: 10_000 }), players)).toMatchObject({ groups: ["Show start"], until: 10_000 });
});

const line = (id: string, moment: string, seconds = 3, label = ""): HostLine => ({ id, file: `${id}.ogg`, moment, label, seconds });
const lines = [line("01", "Only one right"), line("02", "Only one right"), line("03", "Only one right, more", 6), line("28", DOORS, 4, "Sport"), line("27", DOORS, 4, "Sport, football"), line("13", "Power plays landing", 2, "Verschnürt"), line("15", "Power plays landing", 3, "Eiszeit")];
const oneRight = { groups: ["Only one right, more", "Only one right"], key: "k" };

test("he says no line twice in a night, and keeps quiet when a moment's lines are used up", () => {
  let said: Said = {};
  const heard: string[] = [];
  for (let i = 0; i < 5; i++) {
    const next = pickLine(lines, oneRight, said, "2026-12-11", null, () => 0);
    if (!next) break;
    heard.push(next.id);
    said = remember(said, next, "2026-12-11");
  }
  expect(heard).toEqual(["03", "01", "02"]);
  expect(pickLine(lines, oneRight, said, "2026-12-11", null, () => 0)).toBeNull();
});

test("a line he has said comes back on the third game night after it, and a new one goes first", () => {
  const said: Said = { "03": "2026-12-01", "01": "2026-12-01", "02": "2026-12-08" };
  // one night later (the 8th) and the one after: line 03 still rests
  expect(pickLine(lines, oneRight, said, "2026-12-15", null, () => 0)).toBeNull();
  const later = { ...said, "13": "2026-12-15" };
  expect(pickLine(lines, oneRight, later, "2026-12-22", null, () => 0)?.id).toBe("03");
  // a line never said is taken before one that has come back
  expect(pickLine([...lines, line("04", "Only one right, more")], oneRight, later, "2026-12-22", null, () => 0)?.id).toBe("04");
});

test("a line has to fit the time before the show moves on", () => {
  expect(pickLine(lines, oneRight, {}, "n", 4000, () => 0)?.id).toBe("01");
  expect(pickLine(lines, oneRight, {}, "n", 1000, () => 0)).toBeNull();
});

test("a labelled line is only said where its label fits, and a door's joke once a night", () => {
  const door = { groups: [DOORS], labels: ["Sport"], key: "d", oncePerNight: true };
  expect(pickLine(lines, door, {}, "n", null, () => 0.99)?.id).toBe("28"); // not the football joke: no question says football
  expect(pickLine(lines, { ...door, labels: ["Musik"] }, {}, "n", null, () => 0)).toBeNull();
  expect(pickLine(lines, door, { "28": "n" }, "n", null, () => 0)).toBeNull();
  const ropes = { groups: ["Verschnürt, more", "Power plays landing"], labels: ["Verschnürt"], key: "v" };
  expect(pickLine(lines, ropes, {}, "n", null, () => 0.99)?.id).toBe("13");
  // a moment that names nothing gets no labelled line: another power play's words would be wrong
  expect(pickLine(lines, { groups: ["Power plays landing"], key: "p" }, {}, "n", null, () => 0)).toBeNull();
  // the football joke first, then a plain word on the answer
  const football = { groups: [DOORS, "Only one right"], labels: ["Sport, football"], key: "f" };
  expect(pickLine(lines, football, {}, "n", null, () => 0)?.id).toBe("27");
  expect(pickLine(lines, football, { "27": "n" }, "n", null, () => 0)?.id).toBe("01");
});

test("on the Hot Seat he waits for the answers, and speaks only after a poor run", () => {
  const hot = (moment: unknown, seat = 2) => show({ stage: "hot_seat", scene: { seat, index: 1, of: 3, category: "Sport", moment } }, "Hot Seat");
  const run = hot({ moment: "run", opens_at: 1, closes_at: 30_000, question: null, answered: 3 });
  const resolve = (right: number, seat = 2) => hot({ moment: "resolve", answers: [], right, earned: right * 200, ends_at: 40_000 }, seat);
  expect(keepsQuiet(run)).toBe(true);
  expect(keepsQuiet(hot({ moment: "bets", closes_at: 1, ranges: [], done: [] }))).toBe(true);
  expect(keepsQuiet(resolve(1))).toBe(false);
  expect(hostMoment(run, resolve(1), players)).toMatchObject({ groups: ["Hot Seat, after a poor half minute"], until: 40_000 });
  expect(hostMoment(run, resolve(5), players)).toBeNull();
  expect(hostMoment(resolve(1), resolve(1), players)).toBeNull();
  expect(hostMoment(run, run, players)).toBeNull();
});

test("he knows when the room is being asked something on a clock", () => {
  expect(keepsQuiet(open)).toBe(true);
  // the vote for a door is no question: a line that ends a moment late is not cut off there
  expect(keepsQuiet(show({ stage: "pick", categories: [], done: [], closes_at: 1 }))).toBe(false);
  expect(keepsQuiet(reveal([1, 1, 1, 1]))).toBe(false);
  expect(keepsQuiet(intro)).toBe(false);
  expect(keepsQuiet(show({ stage: "guest", scene: { kind: "quiz", scene: { round: 1, rounds: 5, stage: { stage: "open" } } } }))).toBe(true);
  const hill = (moment: string) => show({ stage: "hill", steps: 20, climbers: [], round: 1, quiz: {}, moment: { moment } });
  expect([keepsQuiet(hill("guess")), keepsQuiet(hill("puzzle")), keepsQuiet(hill("window")), keepsQuiet(hill("moved"))]).toEqual([true, true, false, false]);
  expect(keepsQuiet(show({ stage: "standings", title: "x", rows: [], ends_at: 1 }))).toBe(false);
  // in a round's film he keeps his mouth shut
  expect(keepsQuiet(show({ stage: "bumper", film: "x", title: "x", ends_at: 1 }))).toBe(true);
});

test("a correction by the Schiedsrichter gets its own word, once for each correction", () => {
  expect(fixMoment(null)).toBeNull();
  const first = fixMoment({ text: "Korrektur: +500 für Ana · Frage 3", until: 9000 });
  expect(first?.groups).toEqual(["The game admin moves points"]);
  expect(first?.key).toBe(fixMoment({ text: "same note, sent again", until: 9000 })?.key);
  expect(first?.key).not.toBe(fixMoment({ text: "the next one", until: 15_000 })?.key);
});
