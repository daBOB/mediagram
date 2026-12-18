import { useServerNow, type Connection } from "../net";
import type { Pause } from "../protocol/Pause";
import type { FixNote } from "../protocol/FixNote";
import type { KopfnussScene } from "../protocol/KopfnussScene";
import type { KopfnussStage } from "../protocol/KopfnussStage";
import type { PlayerInfo } from "../protocol/PlayerInfo";
import { ANSWER_COLORS, ANSWER_MARKS } from "../ui/answers";
import { Token } from "../ui/Token";
import { POWER_NAMES } from "../ui/power-plays";
import { KopfnussFact, KopfnussHill } from "./kopfnuss/KopfnussHill";
import { KopfnussArena } from "./kopfnuss/KopfnussArena";
import { KopfnussBumper } from "./kopfnuss/KopfnussBumper";
import { bumperUrl } from "./kopfnuss/kopfnuss-bumper";
import { KopfnussIntro } from "./kopfnuss/KopfnussIntro";
import { KopfnussHotSeat } from "./kopfnuss/KopfnussHotSeat";
import { useHostVoice } from "./kopfnuss/host-voice";
import { KopfnussStandings } from "./kopfnuss/KopfnussStandings";
import { KopfnussPractice } from "./kopfnuss/KopfnussPractice";
import type { ReactNode } from "react";
import { useKopfnussSound } from "./kopfnuss/kopfnuss-sound";
import { soundsDue } from "./kopfnuss/kopfnuss-sound-cues";
import { TvQuiz } from "./TvQuiz";
import "./kopfnuss/kopfnuss.css";
import "./kopfnuss/kopfnuss-guest-cards.css";
import "./kopfnuss/kopfnuss-guest-boards.css";
import "./kopfnuss/kopfnuss-guest-seats.css";
import "./kopfnuss/kopfnuss-evening-vote.css";

type Props = { scene: KopfnussScene; players: PlayerInfo[]; conn: Connection; note: FixNote | null; pause: Pause | null };

/** Kopfnuss on the TV: the show's films, the votes and tricks, the questions, the standings, Gipfelsturm.
 *  A guest round's own screen is drawn by TvApp over the arena. */
export function TvKopfnuss({ scene, players, conn, note, pause }: Props) {
  useKopfnussSound(scene, conn, soundsDue);
  useHostVoice(scene, players, conn, note, pause);
  const { stage } = scene;
  const round = (
    <>
      {`${scene.drawn ?? scene.part} · Frage ${scene.round} von ${scene.rounds}`}
      {scene.double && <span className="kn-double">Doppelte Punkte</span>}
    </>
  );
  const show = (content: ReactNode) => (
    <KopfnussArena scene={scene} players={players} serverNow={() => conn.serverNow()}>
      {content}
    </KopfnussArena>
  );
  switch (stage.stage) {
    case "intro":
      return show(<KopfnussIntro stage={stage} players={players} conn={conn} paused={pause !== null} />);
    case "bumper": {
      // keyed by its end: each bumper of a show starts its own film
      const film = { src: bumperUrl(stage.film), title: stage.title, endsAt: stage.ends_at };
      return show(<KopfnussBumper key={stage.ends_at} film={film} conn={conn} paused={pause !== null} />);
    }
    case "pick":
    case "resolve":
      return show(<Vote stage={stage} round={round} players={players} conn={conn} />);
    case "guest":
      return show(null);
    case "practice":
      return show(<KopfnussPractice stage={stage} players={players} />);
    case "standings":
    case "skipped":
    case "announce":
      return show(<KopfnussStandings stage={stage} players={players} />);
    case "question": {
      const thrown = new Map(stage.thrown.map((t) => [t.player, t.plays]));
      return show(
        <TvQuiz
          scene={stage.quiz}
          players={players}
          conn={conn}
          round={round}
          note={stage.from && `aus „${stage.from}“`}
          seatExtra={(id) =>
            thrown.get(id)?.length ? (
              <span className="kn-seat-tricks">{thrown.get(id)!.map((p) => POWER_NAMES[p]).join(" · ")}</span>
            ) : null
          }
        />
      );
    }
    case "hill":
      return show(<KopfnussHill stage={stage} players={players} conn={conn} />);
    case "hot_seat":
      return show(<KopfnussHotSeat stage={stage} players={players} conn={conn} />);
    case "fact":
      return show(<KopfnussFact stage={stage} players={players} />);
    case "final":
      return null; // TvApp shows the awards ceremony
  }
}

type VoteStage = Extract<KopfnussStage, { stage: "pick" } | { stage: "resolve" }>;

/** The category vote: open while phones pick, then the winner and the tricks. */
function Vote({ stage, round, players, conn }: { stage: VoteStage; round: ReactNode; players: PlayerInfo[]; conn: Connection }) {
  const now = useServerNow(conn);
  const resolved = stage.stage === "resolve" ? stage : null;
  const done = new Set(stage.stage === "pick" ? stage.done : players.map((p) => p.id));
  const byId = new Map(players.map((p) => [p.id, p]));
  const left = stage.stage === "pick" ? Math.max(0, stage.closes_at - now) : 0;

  return (
    <section className={`tv-quiz kn-vote stage-${stage.stage}`}>
      <header className="tv-quiz-head">
        <span className="tv-cat">Kopfnuss</span>
        <span className="tv-round">{round}</span>
      </header>

      <article className="qcard">
        <p className="qtext">{resolved ? "Gewählt!" : "Welche Kategorie? Und wen ärgert ihr?"}</p>
        {resolved ? (
          <ul className="kn-hits">
            {resolved.hits.length === 0 && <li>Diesmal kein Power-Play.</li>}
            {resolved.hits.map((h, i) => (
              <li key={i} style={{ animationDelay: `${i * 450}ms` }}>
                {byId.get(h.from)?.name} → {byId.get(h.to)?.name}: <b>{POWER_NAMES[h.play]}</b>
              </li>
            ))}
          </ul>
        ) : (
          <div className="qcard-foot">
            <span className="qclock">{Math.ceil(left / 1000)}</span>
          </div>
        )}
      </article>

      <ol className="tv-answers">
        {stage.categories.map((c, i) => {
          const color = ANSWER_COLORS[i % ANSWER_COLORS.length];
          const state = resolved ? (i === resolved.chosen ? " is-correct" : " is-wrong") : "";
          return (
            <li key={c} className={`tv-answer key-${color}${state}`}>
              <span className="key-mark" aria-hidden="true">
                {ANSWER_MARKS[color]}
              </span>
              <span className="tv-answer-label">{c}</span>
              {resolved && <span className="kn-votes">{resolved.votes[i] ?? 0} ✋</span>}
            </li>
          );
        })}
      </ol>

      <footer className="tv-table">
        {players.map((p) => (
          <div key={p.id} className={`tv-seat${done.has(p.id) ? " is-locked" : ""}`}>
            <Token player={p} />
            <span className="tv-seat-name">{p.name}</span>
            <span className="tv-seat-score">{p.score}</span>
          </div>
        ))}
      </footer>
    </section>
  );
}
