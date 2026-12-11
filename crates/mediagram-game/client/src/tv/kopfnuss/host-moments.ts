// When the walnut has something to say. Read off the show's own scenes: a moment begins when the TV's scene
// changes into it, never while an answer clock runs. Each moment names the groups of his recorded lines that
// fit it, by the names the lines' list gives them.

import type { KopfnussScene } from "../../protocol/KopfnussScene";
import type { PlayerInfo } from "../../protocol/PlayerInfo";
import type { PowerPlay } from "../../protocol/PowerPlay";
import type { QuizStage } from "../../protocol/QuizStage";
import type { TvScene } from "../../protocol/TvScene";

export type HostMoment = {
  /** Groups of lines that fit, best first: the first group with a line left is used. */
  groups: string[];
  /** Only a line with this label fits (a door's category, a power play's name); any line when absent. */
  label?: string;
  /** His line has to be over by then, in server time: the next answer clock, or a film he keeps quiet in. */
  until?: number;
  /** Tells this moment from the last one of its kind, so a scene sent twice is one moment. */
  key: string;
  /** Of this kind he comments only every other one. */
  everyOther?: boolean;
  /** At most once a night with this label: a joke about a door's category. */
  oncePerNight?: boolean;
};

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

/** After a question's answer: a word on how the room did. `intro` is how long the next question shows before
 *  its clock starts, which he may talk into. */
function revealMoment(quiz: QuizReveal, intro: number): HostMoment {
  const right = quiz.results.filter((r) => r.choice === quiz.correct).length;
  const answered = quiz.results.filter((r) => r.choice !== null).length;
  const outcome =
    right === 0 ? ["Nobody right, more", "Nobody answers, nobody is right"]
    : right === 1 ? ["Only one right, more", "Only one right"]
    : right * 2 >= Math.max(answered, 2) ? ["Several or all right"]
    : ["Wrong answers, more", "Wrong answers"];
  const own = { until: quiz.ends_at + intro, key: `reveal ${quiz.ends_at}` };
  // a football question gets the football joke once, whatever its door said
  return /fu(ß|ss)ball/i.test(quiz.question.text) ? { ...own, groups: [DOORS, ...outcome], label: "Sport, football" } : { ...own, groups: outcome };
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
      if (st.hits.length === 0) return { ...own, groups: [DOORS], label: st.categories[st.chosen], oncePerNight: true };
      // one line a vote, about its best throw: several at one player, or one at whoever leads
      const at = new Map<number, number>();
      for (const hit of st.hits) at.set(hit.to, (at.get(hit.to) ?? 0) + 1);
      const leader = [...players].sort((a, b) => b.score - a.score)[0]?.id;
      const best = [...at.values()].some((n) => n > 1) || st.hits.some((hit) => hit.to === leader);
      const play = st.hits[0].play;
      return best
        ? { ...own, groups: ["Power plays, the best throw of a vote", ...PLAY_GROUP[play]] }
        : { ...own, groups: PLAY_GROUP[play], label: PLAY_LABEL[play] };
    }
    case "question": {
      const quiz = st.quiz.stage;
      const wasReveal = was?.stage === "question" && was.quiz.stage.stage === "reveal";
      return quiz.stage === "reveal" && !wasReveal ? revealMoment(quiz, intro) : null;
    }
    case "guest":
      return guestMoment(was?.stage === "guest" ? was.scene : null, st.scene, scene.part, intro);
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
        return { groups: ["Gipfelsturm, a climb", "The leader, the Gipfelsturm"], key: `hill moved ${m.ends_at}`, everyOther: true };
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
    return b.stage === "reveal" && a.stage !== "reveal" ? revealMoment(b, intro) : null;
  }
  if (now.kind === "kritzelei" && was.kind === "kritzelei") {
    const [a, b] = [was.scene.stage, now.scene.stage];
    if (b.stage === "reveal" && a.stage !== "reveal") {
      return { groups: ["A Kritzelei drawing, more", "Kritzelei reveal"], until: b.ends_at, key: `drawing ${b.ends_at}`, everyOther: true };
    }
  }
  return null;
}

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

/** Whether the room is being asked something on a clock: a vote, open answers, the hill's puzzles and guesses.
 *  He keeps quiet then. A guest round's own clocks other than a quiz's are not read here: his lines there end
 *  before they start. */
export function clockRuns(scene: KopfnussScene): boolean {
  const st = scene.stage;
  if (st.stage === "pick") return true;
  if (st.stage === "hill") return st.moment.moment === "puzzle" || st.moment.moment === "guess";
  return quizStage(scene)?.stage === "open";
}
