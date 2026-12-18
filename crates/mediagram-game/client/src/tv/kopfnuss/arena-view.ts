import type { KopfnussScene } from "../../protocol/KopfnussScene";
import type { KopfnussStage } from "../../protocol/KopfnussStage";
import type { PlayerInfo } from "../../protocol/PlayerInfo";
import type { PowerHit } from "../../protocol/PowerHit";
import type { PowerPlay } from "../../protocol/PowerPlay";
import { beatOf } from "./arena-beat";
import type { Entrance } from "./arena-entrance";

/** What the stage is doing: Kopfnuss's own steps, or a guest round playing as cards over its world. */
export type ArenaKind = "pick" | "resolve" | "question" | "reveal" | "climb" | "fact" | "guest" | "entrance";
export type ArenaPlayer = { id: number; avatar: string | null; color: string; step: number };
/** The worlds the show plays in, one baked set each. */
export type ArenaSet =
  | "Doors" | "Quiz" | "Pyramid" | "Winner" | "Evening" | "Desk" | "Chamber" | "Orchard" | "Billboard" | "Border"
  | "Council" | "Depot" | "Mirrors" | "Darkroom" | "HotSeat" | "Entrance";
export type ArenaView = {
  kind: ArenaKind;
  /** The world this moment plays in. Under a bumper film it is already the coming step's. */
  set: ArenaSet;
  /** The name of the world's camera for this moment. */
  camera: string;
  /** Counts the round's items: when it goes up, the world makes its one move (0 where nothing counts). */
  beat: number;
  /** The worlds to keep ready: those of the running step, under a bumper those of the step it announces. */
  hold: ArenaSet[];
  /** Who sits on the Hot Seat: that figure stands on the seat's place instead of in the row. */
  seat: number | null;
  players: ArenaPlayer[];
  winner: number | null;
  /** A question's answers for the studio floor; once it is resolved, the right one and what each player chose. */
  answers: { labels: string[]; correct: number | null; choices: Map<number, number | null> } | null;
  /** The power plays a vote sent on their way; `key` tells one vote's result from the next. */
  throws: { key: number; hits: PowerHit[] } | null;
  /** Who answers the running question under which power plays. */
  under: Map<number, PowerPlay[]>;
  /** The walk-in after the intro film, while it runs. */
  entrance: Entrance | null;
};

/** The guest rounds' worlds, by the name of the show's step. */
const GUEST_WORLD: Record<string, ArenaSet> = {
  Kritzelei: "Desk",
  "Gleich und Gleich": "Chamber",
  "Der Reihe nach": "Chamber",
  Spruchreif: "Orchard",
  "Poster-Raten": "Billboard",
  Grenzfall: "Border",
  "Letztes Wort": "Council",
  "Hot Seat": "HotSeat",
  Preisfrage: "Depot",
  Eulenspiegel: "Mirrors",
  "Im Bilde": "Darkroom",
};

/** The worlds a step of the show uses: where it votes or plays, then where it asks or ends. A step the arena
 *  has no world for waits in the door hall. */
function worldsOfPart(part: string): ArenaSet[] {
  if (part === "Gipfelsturm") return ["Pyramid", "Winner"];
  if (part === "Stammpublikum") return ["Evening", "Quiz"];
  if (part === "Qual der Wahl") return ["Doors", "Quiz"];
  return [GUEST_WORLD[part] ?? "Doors"];
}

/** The world a step of the show plays in at one of its stages. A step's result stays where the step was. Under
 *  a bumper it is null: the film covers the screen. */
export function worldOfPart(part: string, stage: KopfnussStage["stage"]): ArenaSet | null {
  if (stage === "bumper") return null;
  if (stage === "intro") return "Entrance";
  if (stage === "fact" || stage === "final") return "Winner";
  const [first, second] = worldsOfPart(part);
  return stage === "question" && second === "Quiz" ? second : first;
}

/** The four first sets keep a camera per stage; every other world has one, named for it. */
function cameraOf(set: ArenaSet, kind: ArenaKind): string {
  if (set === "Doors") return kind === "resolve" ? "Camera_Resolve" : "Camera_Pick";
  if (set === "Quiz") return kind === "reveal" ? "Camera_Reveal" : "Camera_Question";
  if (set === "Pyramid") return "Camera_Climb";
  if (set === "Winner") return "Camera_Fact";
  return `Camera_${set}`; // the guest rounds' worlds, the Hot Seat's and the staircase
}

/** The name of the place in `set` where the player with this seat index, on this step of the hill, stands. */
export function spotOf(set: ArenaSet, index: number, step: number): string {
  if (set === "Winner") return "WinnerSpot";
  if (set === "Pyramid") return `ClimbSpot_${step}`;
  if (set === "Doors") return `CategorySpot_${index}`;
  if (set === "Quiz") return `PlayerSpot_${index}`;
  return `${set}Spot_${index + 1}`;
}

/** Where along a row of `places` player `index` of `count` stands (a whole number is a place, a fraction lies
 *  between two). A group smaller than the row stands in its middle, each on a place; a larger one is spread
 *  evenly from the first place to the last, so a seventh player in a six-place world is still on the set. */
export function rowPlace(index: number, count: number, places: number): number {
  if (count <= places) return index + Math.floor((places - count) / 2);
  return (index * (places - 1)) / (count - 1);
}

/** The place in a row of `places` right of the last of `count` players: where the host stands in a guest
 *  round. One past the row's end (`places`) when the row is full. */
export function besidePlace(count: number, places: number): number {
  return Math.ceil(rowPlace(Math.max(0, count - 1), count, places)) + 1;
}

/** How many cubes to the side of the step's own place the `peer`-th climber on hill step `step` stands: the first
 *  on it, then right, left, right again. A step has 21 minus its number cubes, so high up they close ranks, and on
 *  the summit's single cube they stand as one rather than beside the hill. */
export function hillPlace(peer: number, step: number): number {
  const reach = Math.max(0, Math.floor((20 - step) / 2));
  return Math.min(reach, (peer + 1) >> 1) * (peer % 2 ? 1 : -1) || 0;
}

/** `serverNow` is the host's clock, which the walk-in after the intro film is timed on. */
export function arenaView(scene: KopfnussScene, players: PlayerInfo[], serverNow: () => number = () => 0): ArenaView {
  const stage = scene.stage;
  // under a bumper the arena already stands where the coming step begins, so the film's last frame cuts into it
  // a game drawn on the Gipfelsturm plays in its own world, and the pyramid comes back for the climb
  const part = stage.stage === "bumper" ? stage.title : (scene.drawn ?? scene.part);
  const own = worldsOfPart(part);
  const set = worldOfPart(part, stage.stage) ?? own[0];
  const intro = stage.stage === "intro" ? stage : null;
  // while a drawn game plays, its one world and the pyramid's stay loaded: the round returns there for the climb.
  // Under the intro the show's first world loads too, so the cut to it finds it ready.
  const hold = [...new Set(scene.drawn ? [set, ...worldsOfPart(scene.part)] : intro ? [set, ...worldsOfPart("Qual der Wahl")] : [set, ...own])];
  const kind: ArenaKind =
    set === "Entrance"
      ? "entrance"
      : set === "Winner"
        ? "fact"
        : set === "Pyramid"
          ? "climb"
          : set === "Quiz"
            ? stage.stage === "question" && stage.quiz.stage.stage === "reveal" ? "reveal" : "question"
            : stage.stage === "resolve"
              ? "resolve"
              : set === "Doors" || set === "Evening" ? "pick" : "guest";
  const steps = new Map<number, number>(stage.stage === "hill" ? stage.climbers.map((c) => [c.player, c.step]) : []);
  const quiz = stage.stage === "question" ? stage.quiz.stage : null;
  const revealed = quiz?.stage === "reveal" ? quiz : null;
  const asked = quiz && quiz.stage !== "final" ? quiz.question : null;
  return {
    kind,
    set,
    camera: cameraOf(set, kind),
    beat: beatOf(scene),
    hold,
    winner: stage.stage === "fact" ? stage.winner : null,
    seat: stage.stage === "hot_seat" ? stage.scene.seat : null,
    answers: asked
      ? { labels: asked.options, correct: revealed?.correct ?? null, choices: new Map(revealed?.results.map((r) => [r.player, r.choice])) }
      : null,
    throws: stage.stage === "resolve" ? { key: stage.ends_at, hits: stage.hits } : null,
    // the power plays work while the answers are open; at the reveal the phones are free again
    under: new Map(stage.stage === "question" && !revealed ? stage.thrown.map((t) => [t.player, t.plays]) : []),
    // on the staircase only who walks in tonight, in their order: who joins during the intro comes on with the rounds
    players: players
      .filter((p) => !intro || intro.order.includes(p.id))
      .map((p) => ({ id: p.id, avatar: p.avatar, color: p.color, step: steps.get(p.id) ?? 1 })),
    entrance: intro && { order: intro.order, walkFrom: intro.walk_from, walkMs: intro.walk_ms, now: serverNow },
  };
}
