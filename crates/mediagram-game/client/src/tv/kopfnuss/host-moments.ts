// When the walnut has something to say. Read off the show's own scenes: a moment begins when the TV's scene
// changes into it, never while an answer clock runs. Each moment names the groups of his recorded lines that
// fit it, by the names the lines' list gives them.

import type { Pause } from "../../protocol/Pause";
import { POWER_PLAYS } from "../../ui/show-how-to";
import type { FixNote } from "../../protocol/FixNote";
import type { KopfnussScene } from "../../protocol/KopfnussScene";
import type { PlayerInfo } from "../../protocol/PlayerInfo";
import type { PowerHit } from "../../protocol/PowerHit";
import type { PowerPlay } from "../../protocol/PowerPlay";
import type { QuizStage } from "../../protocol/QuizStage";
import type { TvScene } from "../../protocol/TvScene";
import { hotSeatBusy, hotSeatMoment } from "./host-moments-hot-seat";

export type HostMoment = {
  /** Groups of lines that fit, best first: the first group with a line left is used. */
  groups: string[];
  /** What is true of this moment, in the words the lines' list labels its lines with (a door's category, a
   *  power play's name, "all right"): a labelled line is only said in a moment that names its label. */
  labels?: string[];
  /** His line has to be over by then, in server time: the next answer clock, or a film he keeps quiet in. */
  until?: number;
  /** Tells this moment from the last one of its kind, so a scene sent twice is one moment. */
  key: string;
  /** Of this kind he comments only every other one. */
  everyOther?: boolean;
  /** At most once a night with this label: a joke about a door's category. */
  oncePerNight?: boolean;
  /** He waits this long first, in ms: the announcement's sting plays before his word. */
  after?: number;
};

/** How long the announcement's sting runs before the host speaks (kopfnuss-sound's "sting" and a breath). */
export const STING_MS = 1300;

const PLAY_GROUP: Record<PowerPlay, string[]> = {
  eiszeit: ["Eiszeit, more", "Power plays landing"],
  glibber: ["Glibber", "Power plays landing"],
  verschnuert: ["Verschnürt, more", "Power plays landing"],
  lauffeuer: ["Lauffeuer, more", "Power plays landing"],
  lichtkegel: ["Lichtkegel, more", "Power plays landing"],
};
const PLAY_LABEL: Record<PowerPlay, string> = {
  eiszeit: "Eiszeit", glibber: "Glibber", verschnuert: "Verschnürt", lauffeuer: "Lauffeuer", lichtkegel: "Lichtkegel",
};
const DOORS = "Proposals, by the categories on the doors";
/** Two totals this close at the top are a race. */
const CLOSE = 500;

type QuizReveal = Extract<QuizStage, { stage: "reveal" }>;

/** After a question's answer: a word on how the room did. `room` is how long after the answer he may still talk:
 *  the time the next question shows before its clock starts, or none when a vote or a film comes next. `first`
 *  says it was the show's first question. */
function revealMoment(quiz: QuizReveal, room: number, first: boolean): HostMoment {
  const right = quiz.results.filter((r) => r.choice === quiz.correct).length;
  const answered = quiz.results.filter((r) => r.choice !== null).length;
  const outcome =
    right === 0 ? ["Nobody right, more", "Nobody answers, nobody is right"]
    : right === 1 ? ["Only one right, more", "Only one right"]
    : right * 2 >= Math.max(answered, 2) ? ["Several or all right"]
    : ["Wrong answers, more", "Wrong answers"];
  const own = { until: quiz.ends_at + room, key: `reveal ${quiz.ends_at}` };
  const labels = [
    answered === 0 ? "nobody answered" : "",
    right > 0 && right === quiz.results.length ? "all right" : "",
    answered - right > 1 ? "several wrong" : "",
    first ? "" : "not first",
  ].filter(Boolean);
  // a football question gets the football joke once, whatever its door said
  return /fu(ß|ss)ball/i.test(quiz.question.text)
    ? { ...own, groups: [DOORS, ...outcome], labels: [...labels, "Sport, football"] }
    : { ...own, groups: outcome, labels };
}

/**
 * The moment the show has just entered, coming from `before`; null when he has nothing to say to it.
 * `intro` is the time a question shows before its clock starts, as last seen (see `introLength`).
 */
export function hostMoment(before: KopfnussScene | null, scene: KopfnussScene, players: PlayerInfo[], intro = 0): HostMoment | null {
  const [was, st] = [before?.stage, scene.stage];
  const entered = was?.stage !== st.stage;
  switch (st.stage) {
    case "practice":
      return entered ? { groups: ["Show start"], until: st.ends_at, key: "start" } : null;
    case "resolve": {
      if (!entered) return null;
      const own = { until: st.ends_at + intro, key: `vote ${st.ends_at}` };
      // nothing thrown: the door that opens gets a joke about its category
      if (st.hits.length === 0) return { ...own, groups: [DOORS], labels: [st.categories[st.chosen]], oncePerNight: true };
      // one line a vote. Several throws, or one at whoever leads, are worth a word about the throwing itself
      const count = (of: (hit: PowerHit) => unknown) => Math.max(...st.hits.map((a) => st.hits.filter((b) => of(a) === of(b)).length));
      const ahead = [...players].sort((a, b) => b.score - a.score);
      const leads = ahead.length > 1 && ahead[0].score > ahead[1].score ? ahead[0].id : null;
      const atLeader = st.hits.some((hit) => hit.to === leads);
      const play = st.hits[0].play;
      const labels = [PLAY_LABEL[play], count((hit) => hit.to) > 1 ? "several at one" : "", atLeader ? "at the leader" : "", count((hit) => hit.play) > 1 ? "same twice" : ""].filter(Boolean);
      const best = st.hits.length > 1 || atLeader;
      return { ...own, labels, groups: best ? ["Power plays, the best throw of a vote", ...PLAY_GROUP[play]] : PLAY_GROUP[play] };
    }
    case "question": {
      const quiz = st.quiz.stage;
      const wasReveal = was?.stage === "question" && was.quiz.stage.stage === "reveal";
      // the show's own question is followed by the next vote or by a round's film, not by another question
      return quiz.stage === "reveal" && !wasReveal ? revealMoment(quiz, 0, scene.round === 1) : null;
    }
    case "hot_seat":
      return hotSeatMoment(was?.stage === "hot_seat" ? was.scene : null, st.scene);
    case "announce": {
      // the beat after a step's film is his, after the sting: he names what is coming. A guest round's key is
      // the one its start would use, so the round does not get his word twice
      if (!entered) return null;
      // before the practice round he opens the show; the practice's own "start" then finds it said
      if (st.title === POWER_PLAYS) return { groups: ["Show start"], key: "start", after: STING_MS };
      const groups = st.again ? [`Before ${scene.part}, again`, `Before ${scene.part}`] : [`Before ${scene.part}`];
      return { groups, until: st.at_least, key: `before ${scene.part}${st.again ? " again" : ""}`, after: STING_MS };
    }
    case "guest":
      return guestMoment(was?.stage === "guest" ? was.scene : null, st.scene, scene.drawn ?? scene.part, intro);
    case "standings": {
      if (!entered) return null;
      // the round's film follows, and in it he keeps his mouth shut
      const own = { until: st.ends_at, key: `standings ${st.ends_at}` };
      // after the two picture rounds he says one line about the round, not about the table
      if (st.title === "Eulenspiegel" || st.title === "Im Bilde") return { ...own, groups: [`After ${st.title}`] };
      const totals = st.rows.map((r) => r.total).sort((a, b) => b - a);
      const close = totals.length > 1 && totals[0] - totals[1] <= CLOSE;
      return { ...own, everyOther: true, groups: close ? ["Standings, a close race"] : ["Standings, the leader, more", "Standings, last place"] };
    }
    case "hill": {
      const m = st.moment;
      // the hill opens on the window for throws: nobody is asked anything yet, and he has until it closes
      if (was?.stage !== "hill") return { groups: ["Gipfelsturm, the start"], until: m.moment === "window" ? m.closes_at : undefined, key: "hill start" };
      if (was.moment.moment === m.moment) return null;
      if (m.moment === "thrown" && m.throws.length > 0) {
        const kind = m.critical.length > 0 ? "the critical hit" : m.throws[0].play === "ausrutscher" ? "Ausrutscher" : "Bremsklotz";
        return { groups: [`Gipfelsturm, ${kind}`], until: m.ends_at, key: `hill thrown ${m.ends_at}` };
      }
      // after a climb comes the next window for throws, which leaves him the time to finish
      if (m.moment === "moved" && m.climbs.length > 0) {
        // the steps are the ones after the climb: one climber alone in front, one step above the next
        const [top, next] = [...st.climbers].sort((a, b) => b.step - a.step);
        const nose = !!next && top.step - next.step === 1 && m.climbs.some((c) => c.player === top.player && c.steps > 0);
        const labels = [m.climbs.some((c) => c.steps === 2) ? "two steps" : "", nose ? "one step ahead" : ""].filter(Boolean);
        return { groups: ["Gipfelsturm, a climb", "The leader, the Gipfelsturm"], labels, key: `hill moved ${m.ends_at}`, everyOther: true };
      }
      return null;
    }
    case "fact":
      return entered ? { groups: ["Gipfelsturm, at the top"], until: st.ends_at, key: "top" } : null;
    case "final":
      return entered ? { groups: ["Show end, more", "Show end"], key: "end" } : null;
    default:
      return null;
  }
}

/** A guest round's own moments: a word before it starts, after a question's answer, and about every other
 *  Kritzelei drawing. */
function guestMoment(was: TvScene | null, now: TvScene, part: string, intro: number): HostMoment | null {
  if (was === null) {
    // every game names the start of its first answer clock the same way; a round that starts on the clock
    // (a poster already uncovering) leaves him no room, one without a clock (the pen changing hands) all of it
    const first = (now as { scene?: { stage?: { opens_at?: number; started_at?: number } } }).scene?.stage;
    return { groups: [`Before ${part}`], until: first?.opens_at ?? first?.started_at, key: `before ${part}` };
  }
  if (now.kind === "quiz" && was.kind === "quiz") {
    const [a, b] = [was.scene.stage, now.scene.stage];
    // a guest round is never the show's opening: the first question is always one of the show's own
    return b.stage === "reveal" && a.stage !== "reveal" ? revealMoment(b, intro, false) : null;
  }
  if (now.kind === "kritzelei" && was.kind === "kritzelei") {
    const [a, b] = [was.scene.stage, now.scene.stage];
    if (b.stage === "reveal" && a.stage !== "reveal") {
      const labels = b.guesser !== null ? ["guessed"] : [];
      return { groups: ["A Kritzelei drawing, more", "Kritzelei reveal"], labels, until: b.ends_at, key: `drawing ${b.ends_at}`, everyOther: true };
    }
  }
  return null;
}

/** The Schiedsrichter has just moved points: a word on it, once for each correction the TV shows. */
export const fixMoment = (note: FixNote | null): HostMoment | null =>
  note ? { groups: ["The game admin moves points"], key: `fix ${note.until}` } : null;

/** The show has stopped for a phone that went away, or everyone is back and it is about to go on. */
export const pauseMoment = (pause: Pause | null): HostMoment | null =>
  !pause
    ? null
    : pause.resumes_at === null
      ? { groups: ["Technical difficulties"], key: `pause ${pause.clock_at}` }
      : { groups: ["Back after the break"], key: `back ${pause.clock_at}` };

/** The quiz stage showing, in one of the show's own quiz rounds or a guest's. */
function quizStage(scene: KopfnussScene): QuizStage | null {
  const st = scene.stage;
  if (st.stage === "question") return st.quiz.stage;
  return st.stage === "guest" && st.scene.kind === "quiz" ? st.scene.scene.stage : null;
}

/** How long the question now coming up shows before its clock starts, at server time `now`; null in any other
 *  scene. The show's speed sets it, so the TV reads it off each question instead of assuming one. */
export function introLength(scene: KopfnussScene, now: number): number | null {
  const quiz = quizStage(scene);
  return quiz?.stage === "intro" ? Math.max(0, quiz.opens_at - now) : null;
}

/** Whether he has to keep quiet: the room is being asked a question on a clock (open answers, the hill's puzzles
 *  and guesses), or a round's film plays. A vote for the next door is no such clock: a line that is a moment late
 *  may end under it. A guest round's own clocks other than a quiz's are not read here: his lines there end before
 *  they start. */
export function keepsQuiet(scene: KopfnussScene): boolean {
  const st = scene.stage;
  // under the intro the announcer has the word, and the band
  if (st.stage === "intro" || st.stage === "bumper" || (st.stage === "hot_seat" && hotSeatBusy(st.scene))) return true;
  if (st.stage === "hill") return st.moment.moment === "puzzle" || st.moment.moment === "guess";
  return quizStage(scene)?.stage === "open";
}
