import type { KopfnussStage } from "../../protocol/KopfnussStage";
import type { PlayerInfo } from "../../protocol/PlayerInfo";
import { Token } from "../../ui/Token";

type Between = Extract<KopfnussStage, { stage: "standings" } | { stage: "skipped" }>;

/** Between two steps of the show: what the last round paid and everyone's total, or why a step falls out. */
export function KopfnussStandings({ stage, players }: { stage: Between; players: PlayerInfo[] }) {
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
                <span className="kn-row-gain">+{row.gained}</span>
                <span className="kn-row-total">{row.total}</span>
              </li>
            );
          })}
        </ol>
      </article>
    </section>
  );
}
