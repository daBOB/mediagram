import type { KopfnussStage } from "../../protocol/KopfnussStage";
import type { PlayerInfo } from "../../protocol/PlayerInfo";
import { gameInOneLine } from "../../ui/shelf-games";
import { howToOf } from "../../ui/show-how-to";
import { Token } from "../../ui/Token";

type Between = Extract<KopfnussStage, { stage: "standings" } | { stage: "skipped" } | { stage: "announce" }>;

/** Between two steps of the show: what the last round paid and everyone's total, why a step falls out, or the
 *  step about to start, how it goes and who has read it on their phone. */
export function KopfnussStandings({ stage, players }: { stage: Between; players: PlayerInfo[] }) {
  if (stage.stage === "announce") {
    const read = new Set(stage.understood);
    // at the top: the players and the host stand below it on the round's own stage, and he has the word
    return (
      <section className="kn-between is-top">
        <article className="kn-between-card kn-announce">
          <h2>{stage.title}</h2>
          {stage.game && <p className="kn-between-reason">{gameInOneLine(stage.game)}</p>}
          <ol className="kn-how">
            {howToOf(stage.title, stage.game).map((step) => (
              <li key={step}>{step}</li>
            ))}
          </ol>
          <ul className="kn-read" aria-label="Verstanden">
            {players
              .filter((p) => p.connected)
              .map((p) => (
                <li key={p.id} className={read.has(p.id) ? "is-read" : undefined}>
                  <Token player={p} />
                  {read.has(p.id) ? "✓" : "…"}
                </li>
              ))}
          </ul>
        </article>
      </section>
    );
  }
  if (stage.stage === "skipped") {
    return (
      <section className="kn-between">
        <article className="kn-between-card">
          <h2>{stage.title} fällt aus</h2>
          <p className="kn-between-reason">{stage.reason}</p>
        </article>
      </section>
    );
  }
  const byId = new Map(players.map((p) => [p.id, p]));
  return (
    <section className="kn-between">
      <article className="kn-between-card">
        <h2>Nach {stage.title}</h2>
        <ol className="kn-standings">
          {stage.rows.map((row) => {
            const player = byId.get(row.player);
            if (!player) return null;
            return (
              <li key={row.player}>
                {/* a round that keeps its own points has no places: its line shows only what it added */}
                <span className="kn-row-place">{row.place === null ? "+" : `${row.place}.`}</span>
                <Token player={player} />
                <span className="kn-row-name">{player.name}</span>
                <span className="kn-row-gain">{row.gained < 0 ? `−${-row.gained}` : `+${row.gained}`}</span>
                <span className="kn-row-total">{row.total}</span>
              </li>
            );
          })}
        </ol>
      </article>
    </section>
  );
}
