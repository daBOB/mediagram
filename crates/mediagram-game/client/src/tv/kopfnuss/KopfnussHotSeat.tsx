import { useServerNow, type Connection } from "../../net";
import type { KopfnussStage } from "../../protocol/KopfnussStage";
import type { PlayerInfo } from "../../protocol/PlayerInfo";
import { Token } from "../../ui/Token";
import "./hot-seat.css";

type HotStage = Extract<KopfnussStage, { stage: "hot_seat" }>;

/** The Hot Seat on the TV: who sits and in which category, then the betting, the seat's run against the clock,
 *  the answers once the time is up, and last who had bet what. The card stands over the stage, where the seat's
 *  figure is in the spotlight. */
export function KopfnussHotSeat({ stage, players, conn }: { stage: HotStage; players: PlayerInfo[]; conn: Connection }) {
  const now = useServerNow(conn);
  const { scene } = stage;
  const byId = new Map(players.map((p) => [p.id, p]));
  const seat = byId.get(scene.seat);
  const m = scene.moment;
  const left = (until: number) => Math.max(0, Math.ceil((until - now) / 1000));

  return (
    <section className={`kn-hot is-${m.moment}`}>
      <header className="tv-quiz-head">
        <span className="tv-cat">Hot Seat</span>
        <span className="tv-round">Platz {scene.index} von {scene.of}</span>
      </header>
      <article className="kn-hot-card">
        <p className="kn-hot-who">
          {seat && <Token player={seat} />}
          <b>{seat?.name}</b>
          <span>{scene.category}</span>
        </p>
        {m.moment === "bets" && (
          <>
            <h2>Wie viele schafft {seat?.name}?</h2>
            <ul className="kn-hot-ranges">
              {m.ranges.map((range) => (
                <li key={range}>{range}</li>
              ))}
            </ul>
            <p className="kn-hot-note">
              Wettet auf euren Handys <span className="qclock">{left(m.closes_at)}</span>
            </p>
            <ul className="kn-hot-bettors">
              {players.filter((p) => p.id !== scene.seat).map((p) => (
                <li key={p.id} className={m.done.includes(p.id) ? "is-done" : ""}>
                  <Token player={p} />
                  {p.name}
                </li>
              ))}
            </ul>
          </>
        )}
        {m.moment === "run" && (
          <>
            <h2>{m.question ? m.question.text : "Keine Fragen mehr in dieser Kategorie"}</h2>
            {m.question && (
              <ol className="kn-hot-options">
                {m.question.options.map((option) => (
                  <li key={option}>{option}</li>
                ))}
              </ol>
            )}
            <p className="kn-hot-note">
              Beantwortet: {m.answered} <span className="qclock">{left(m.closes_at)}</span>
            </p>
          </>
        )}
        {m.moment === "resolve" && (
          <>
            <h2>
              {m.right} richtig · +{m.earned} Punkte
            </h2>
            <ol className="kn-hot-answers">
              {m.answers.map((a, i) => (
                <li key={i} className={a.right ? "is-right" : "is-wrong"}>
                  <span>{a.right ? "✓" : "✗"}</span>
                  <span>{a.text}</span>
                  <b>{a.answer}</b>
                </li>
              ))}
            </ol>
          </>
        )}
        {m.moment === "payout" && (
          <>
            <h2>{m.right} richtig: die Wetten</h2>
            <ol className="kn-hot-bets">
              {m.bets.length === 0 && <li>Niemand hat gewettet.</li>}
              {m.bets.map((bet) => {
                const p = byId.get(bet.player);
                return (
                  p && (
                    <li key={bet.player} className={bet.won ? "is-won" : "is-lost"}>
                      <Token player={p} />
                      <span>{p.name}</span>
                      <span>{bet.range}</span>
                      <b>{bet.won ? `+${bet.stake}` : `−${bet.stake}`}</b>
                    </li>
                  )
                );
              })}
            </ol>
          </>
        )}
      </article>
    </section>
  );
}
