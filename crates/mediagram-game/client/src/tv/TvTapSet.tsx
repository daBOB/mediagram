import { useServerNow, type Connection } from "../net";
import type { PlayerInfo } from "../protocol/PlayerInfo";
import type { TapSetScene } from "../protocol/TapSetScene";
import type { TapSetSolution } from "../protocol/TapSetSolution";
import { Token } from "../ui/Token";
import "./tap-set/tap-set.css";
import { useKopfnussSound } from "./kopfnuss/kopfnuss-sound";
import { tapSetSoundsDue } from "./minigame-sound-cues";

type Props = { scene: TapSetScene; players: PlayerInfo[]; conn: Connection };

/**
 * Gleich und Gleich and Der Reihe nach on the TV. While the phones play it shows the task, the
 * clock and who is done, nothing of the set itself; then the solution, then the players' results
 * one by one, the fewest right first.
 */
export function TvTapSet({ scene, players, conn }: Props) {
  useKopfnussSound(scene, conn, tapSetSoundsDue);
  const now = useServerNow(conn);
  const { stage } = scene;
  if (stage.stage === "final") return null; // TvApp shows the awards ceremony

  const byId = new Map(players.map((p) => [p.id, p]));
  const left = stage.stage === "play" ? Math.max(0, stage.closes_at - now) : 0;
  const share = stage.stage === "play" ? left / (stage.closes_at - stage.opens_at) : 0;
  const solution = stage.stage === "solution" || stage.stage === "scores" ? stage.solution : null;

  return (
    <section className={`tv-tts${stage.stage === "scores" ? " is-scoring" : ""}${solution ? " is-solved" : ""}`}>
      <header className="tts-top">
        <span className="tts-brand">{scene.title}</span>
        <span className="tts-set">
          Satz {scene.round} von {scene.rounds}
          {stage.stage === "play" && (
            <span className="tts-clock" style={{ background: `conic-gradient(var(--yellow) 0 ${share * 100}%, rgba(255,255,255,.12) 0)` }}>
              <b>{Math.ceil(left / 1000)}</b>
            </span>
          )}
        </span>
      </header>
      <div className="tts-stage">
        <h1 className="tts-line">{scene.task}</h1>
        {!solution && <p className="tts-hint">{stage.stage === "announce" ? "Gleich geht's los" : "Tippt auf euren Handys."}</p>}
        {scene.topics && <Topics topics={scene.topics} solution={solution} />}
        {solution?.kind === "order" && (
          <ol className="tts-order">
            {solution.items.map((item, i) => (
              <li key={i}>
                <b>{i + 1}</b>
                <span>{item.text}</span>
                {item.note && <i>{item.note}</i>}
              </li>
            ))}
          </ol>
        )}
        {stage.stage === "play" && (
          <ul className="tts-players">
            {stage.playing.map((id) => {
              const player = byId.get(id);
              return (
                player && (
                  <li key={id} className={stage.done.includes(id) ? "is-done" : "is-waiting"}>
                    <Token player={player} size="lg" />
                    {player.name}
                  </li>
                )
              );
            })}
          </ul>
        )}
      </div>
      {stage.stage === "scores" && (
        <ol className="tts-rows" aria-label={`Ergebnis ${stage.rows.length} von ${stage.of}`}>
          {stage.rows.map((row, i) => {
            const player = byId.get(row.player);
            return (
              <li key={row.player} className={i === stage.rows.length - 1 ? "is-new" : undefined}>
                {player && <Token player={player} />}
                <span className="tts-who">{player?.name ?? "Jemand"}</span>
                <span className="tts-got">
                  {row.right} von {row.of}
                </span>
                <b>{row.points}</b>
              </li>
            );
          })}
        </ol>
      )}
    </section>
  );
}

/** The two topics as slabs, left blue and right orange like the phone's keys; from the solution on with their names. */
function Topics({ topics, solution }: { topics: [string, string]; solution: TapSetSolution | null }) {
  return (
    <div className="tts-topics">
      {topics.map((topic, side) => (
        <section key={side} className={side === 0 ? "tts-topic is-left" : "tts-topic is-right"}>
          <h2>{topic}</h2>
          {solution?.kind === "topics" && (
            <ul className="tts-names">
              {solution.names[side].map((name) => (
                <li key={name}>{name}</li>
              ))}
            </ul>
          )}
        </section>
      ))}
    </div>
  );
}
