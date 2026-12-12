import type { KopfnussStage } from "../../protocol/KopfnussStage";
import type { PlayerInfo } from "../../protocol/PlayerInfo";
import { Token } from "../../ui/Token";
import { POWER_NAMES } from "../../ui/power-plays";
import { POWER_PLAY_HOW_TO } from "../../ui/how-to";

type Practice = Extract<KopfnussStage, { stage: "practice" }>;

/** The practice round on the TV: which power play every phone has now, how to get through it, and who has. */
export function KopfnussPractice({ stage, players }: { stage: Practice; players: PlayerInfo[] }) {
  const done = new Set(stage.done);
  return (
    <section className="kn-between">
      <article className="kn-between-card">
        <h2>
          Übungsrunde · {stage.index + 1} von {stage.of}
        </h2>
        <p className="kn-practice-name">{POWER_NAMES[stage.play]}</p>
        <p className="kn-practice-vote">{POWER_PLAY_HOW_TO[stage.play].does}</p>
        <p className="kn-practice-how">{POWER_PLAY_HOW_TO[stage.play].free}</p>
        <ul className="kn-practice-done" aria-label="Schon geschafft">
          {players
            .filter((p) => done.has(p.id))
            .map((p) => (
              <li key={p.id}>
                <Token player={p} />
              </li>
            ))}
        </ul>
      </article>
    </section>
  );
}
