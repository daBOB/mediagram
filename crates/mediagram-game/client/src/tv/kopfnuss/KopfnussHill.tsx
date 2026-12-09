import type { CSSProperties } from "react";
import type { Connection } from "../../net";
import type { KopfnussStage } from "../../protocol/KopfnussStage";
import type { PlayerInfo } from "../../protocol/PlayerInfo";
import { Token } from "../../ui/Token";
import { ClimberFigure, Mountain } from "./HillArt";
import { HillPanel, QUIZ_NAMES } from "./HillMoment";
import { TRAIL, VIEW, pointAt, spots } from "./mountain-trail";
import "./hill.css";

type HillStage = Extract<KopfnussStage, { stage: "hill" }>;
type FactStage = Extract<KopfnussStage, { stage: "fact" }>;

/** Gipfelsturm: every player on their step of the candy pyramid, two steps to a tier, and the round's
 *  moment beside it. */
export function KopfnussHill({ stage, players, conn }: { stage: HillStage; players: PlayerInfo[]; conn: Connection }) {
  const byId = new Map(players.map((p) => [p.id, p]));
  const at = spots(stage.climbers);
  const tiers = TRAIL.length - 1;
  const stations = Array.from({ length: tiers + 1 }, (_, i) => ({ step: (i * stage.steps) / tiers, ...pointAt(i / tiers) }));

  return (
    <section className="kn-climb kn-hill">
      <header className="tv-quiz-head">
        <span className="tv-cat">Gipfelsturm</span>
        <span className="tv-round">Runde {stage.round} · {QUIZ_NAMES[stage.quiz]}</span>
      </header>
      <div className="kn-mountain">
        <div className="kn-stage">
          <Mountain stations={stations} />
          {stage.climbers.map((c) => {
            const p = byId.get(c.player);
            const spot = at.get(c.player);
            if (!p || !spot) return null;
            return (
              <div
                key={c.player}
                className="kn-climber"
                style={{
                  left: `${(spot.x / VIEW.width) * 100}%`,
                  top: `${(spot.y / VIEW.height) * 100}%`,
                  zIndex: spot.y,
                  "--player": p.color,
                } as CSSProperties}
              >
                <ClimberFigure player={p} />
                <span className="kn-climber-name" title={p.name}>
                  {p.name} · {c.step}
                </span>
              </div>
            );
          })}
        </div>
      </div>
      <HillPanel stage={stage} players={players} conn={conn} />
    </section>
  );
}

/** The winner on top. */
export function KopfnussFact({ stage, players }: { stage: FactStage; players: PlayerInfo[] }) {
  const winner = players.find((p) => p.id === stage.winner);
  return (
    <section className="kn-fact">
      {winner && <Token player={winner} size="lg" />}
      <h1 className="kn-fact-title">{winner ? `${winner.name} erreicht den Gipfel!` : "Gipfel erreicht!"}</h1>
    </section>
  );
}
