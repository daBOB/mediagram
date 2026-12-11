import { useServerNow, type Connection } from "../net";
import type { BuzzRoundScene } from "../protocol/BuzzRoundScene";
import type { PlayerInfo } from "../protocol/PlayerInfo";
import { seatNote } from "../ui/buzz-round";
import { Token } from "../ui/Token";
import "./buzz-round/buzz-round.css";
import { useKopfnussSound } from "./kopfnuss/kopfnuss-sound";
import { buzzRoundSoundsDue } from "./minigame-sound-cues";

type Props = { scene: BuzzRoundScene; players: PlayerInfo[]; conn: Connection };

/**
 * Eulenspiegel and Im Bilde on the TV: the picture large on the left, the question and the table on the
 * right. Who buzzed answers out loud; the answer stands on the TV only once the picture is solved.
 */
export function TvBuzzRound({ scene, players, conn }: Props) {
  useKopfnussSound(scene, conn, buzzRoundSoundsDue);
  const now = useServerNow(conn);
  const { stage } = scene;
  if (stage.stage === "final") return null; // TvApp shows the awards ceremony

  const byId = new Map(players.map((p) => [p.id, p]));
  const left = stage.stage === "open" ? Math.max(0, stage.closes_at - Math.max(now, stage.opens_at)) : 0;
  const share = stage.stage === "open" ? left / (stage.closes_at - stage.opens_at) : 0;
  const answering = stage.stage === "floor" ? byId.get(stage.player) : undefined;

  return (
    <section className="tv-br">
      <header className="br-top">
        <span className="br-brand">{scene.title}</span>
        <span className="br-count">
          Bild {scene.round} von {scene.rounds}
          {stage.stage === "open" && (
            <span className="br-clock" style={{ background: `conic-gradient(var(--yellow) 0 ${share * 100}%, rgba(255,255,255,.12) 0)` }}>
              <b>{Math.ceil(left / 1000)}</b>
            </span>
          )}
        </span>
      </header>
      <figure className="br-picture">
        <img src={scene.image} alt="" />
      </figure>
      <div className="br-side">
        {scene.category && <p className="br-category">{scene.category}</p>}
        <h1 className="br-ask">{scene.ask}</h1>
        {stage.stage === "open" && <p className="br-hint">Wer es weiß, drückt BUZZ! und sagt es laut.</p>}
        {answering && <p className="br-floor">{answering.name} antwortet …</p>}
        {stage.stage === "solution" && (
          <div className="br-solution">
            <p className="br-answer">{stage.answer}</p>
            {stage.also.length > 0 && <p className="br-also">auch: {stage.also.join(", ")}</p>}
          </div>
        )}
        <ul className="br-seats">
          {scene.seats.map((seat) => {
            const player = byId.get(seat.player);
            return (
              player && (
                <li key={seat.player} className={`is-${seat.state}`}>
                  <Token player={player} size="lg" />
                  <span>{player.name}</span>
                  <i>{seatNote(seat.state)}</i>
                </li>
              )
            );
          })}
        </ul>
      </div>
    </section>
  );
}
