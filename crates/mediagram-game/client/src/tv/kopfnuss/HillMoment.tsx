import { useServerNow, type Connection } from "../../net";
import type { HillPlay } from "../../protocol/HillPlay";
import type { HillQuiz } from "../../protocol/HillQuiz";
import type { KopfnussStage } from "../../protocol/KopfnussStage";
import type { PlayerInfo } from "../../protocol/PlayerInfo";
import { seatNote } from "../../ui/buzz-round";
import { plain } from "../../ui/price";
import { Token } from "../../ui/Token";
import "../buzz-round/buzz-round.css";

type HillStage = Extract<KopfnussStage, { stage: "hill" }>;
type PuzzleMoment = Extract<HillStage["moment"], { moment: "puzzle" }>;

/** The quizzes a round can draw: the hill's own puzzles, and the show's games by the names of their steps. */
export const QUIZ_NAMES: Record<HillQuiz, string> = {
  folge: "Folge",
  vokale: "Vokale",
  verbindung: "Verbindung",
  qual_der_wahl: "Qual der Wahl",
  stammpublikum: "Stammpublikum",
  preisfrage: "Preisfrage",
  grenzfall: "Grenzfall",
  eulenspiegel: "Eulenspiegel",
  im_bilde: "Im Bilde",
  der_reihe_nach: "Der Reihe nach",
  letztes_wort: "Letztes Wort",
  kritzelei: "Kritzelei",
  spruchreif: "Spruchreif",
  gleich_und_gleich: "Gleich und Gleich",
  poster_raten: "Poster-Raten",
};
const PLAY_NAMES: Record<HillPlay, string> = { ausrutscher: "Ausrutscher", bremsklotz: "Bremsklotz" };
const points = (n: number) => `${n} ${n === 1 ? "Punkt" : "Punkte"}`;

/** What happens on the hill this moment, on a card beside the pyramid. */
export function HillPanel({ stage, players, conn }: { stage: HillStage; players: PlayerInfo[]; conn: Connection }) {
  const now = useServerNow(conn);
  const byId = new Map(players.map((p) => [p.id, p]));
  const who = (id: number) => byId.get(id)?.name ?? "?";
  const secs = (at: number) => Math.max(0, Math.ceil((at - now) / 1000));
  const m = stage.moment;
  switch (m.moment) {
    case "window":
      return (
        <aside className="hill-panel hill-window">
          <p className="hill-quiz">{QUIZ_NAMES[stage.quiz]}</p>
          {m.holders.length > 0 && <p className="hill-note">Power-Plays: jetzt werfen! · {secs(m.closes_at)} s</p>}
        </aside>
      );
    case "thrown":
      return (
        <aside className="hill-panel">
          <ul className="hill-throws">
            {m.throws.map((t, i) => (
              <li key={i}>
                {who(t.from)} → {who(t.to)}: <b>{PLAY_NAMES[t.play]}</b>
              </li>
            ))}
          </ul>
          {m.critical.map((id) => (
            <p key={id} className="hill-critical">Volltreffer! {who(id)} fällt auf Stufe 1</p>
          ))}
        </aside>
      );
    case "puzzle":
      return <PuzzlePanel moment={m} quiz={stage.quiz} byId={byId} now={now} />;
    case "guess":
      return (
        <aside className="hill-panel">
          <p className="hill-note">Gleichstand an der Spitze · {secs(m.closes_at)} s</p>
          <h2 className="hill-question">{m.question}</h2>
          <ul className="hill-guesses">
            {[m.a, m.b].map((id) => (
              <li key={id}>{who(id)} {m.sent.includes(id) ? "✓" : "tippt …"}</li>
            ))}
          </ul>
        </aside>
      );
    case "guess_reveal":
      return (
        <aside className="hill-panel">
          <h2 className="hill-question">{m.question}</h2>
          <p className="hill-answer">{m.answer}</p>
          <ul className="hill-guesses">
            {m.guesses.map((g) => (
              <li key={g.player} className={g.player === m.first ? "is-first" : ""}>
                {who(g.player)}: {g.value === null ? "kein Tipp" : plain(g.value)}
              </li>
            ))}
          </ul>
        </aside>
      );
    case "moved":
      return (
        <aside className="hill-panel hill-moved">
          {m.climbs.length === 0 && <p>Diesmal steigt niemand.</p>}
          {m.climbs.map((c) => (
            <p key={c.player}>
              {who(c.player)} +{c.steps}
              {c.braked > 0 && <span className="hill-braked"> · Bremsklotz{c.braked > 1 ? ` ×${c.braked}` : ""}</span>}
            </p>
          ))}
        </aside>
      );
  }
}

/** A Folge's hints in order, or a Vokale's category and four items, the countdown and the buzzers. */
function PuzzlePanel({ moment: m, quiz, byId, now }: { moment: PuzzleMoment; quiz: HillQuiz; byId: Map<number, PlayerInfo>; now: number }) {
  const left = m.clock.clock === "running" ? Math.max(0, m.clock.ends_at - now) : m.clock.left_ms;
  const answering = m.seats.find((s) => s.state === "answering");
  const solved = m.solution;
  return (
    <aside className="hill-panel hill-puzzle">
      <p className="hill-note">
        {QUIZ_NAMES[quiz]} · Aufgabe {m.index} von {m.of}
        {!solved && ` · ${points(3 - m.stage)} · ${Math.ceil(left / 1000)} s`}
      </p>
      {m.category && <p className="hill-category">{m.category}</p>}
      <ol className={`hill-items is-${quiz}`}>
        {m.shown.map((item, i) => (
          <li key={i}>{item}</li>
        ))}
        {quiz === "folge" && <li className="is-next">{solved ? solved.answers[0] : "?"}</li>}
      </ol>
      {answering && <p className="br-floor">{byId.get(answering.player)?.name} antwortet …</p>}
      {solved && (
        <div className="br-solution">
          {quiz !== "folge" && <p className="br-answer">{solved.answers.join(" · ")}</p>}
          {solved.rule && <p className="br-also">{solved.rule}</p>}
          <p className="br-also">
            {solved.winner === null ? "Niemand wusste es." : `${byId.get(solved.winner)?.name}: ${points(solved.points)}`}
          </p>
        </div>
      )}
      <ul className="br-seats">
        {m.seats.map((seat) => {
          const player = byId.get(seat.player);
          return (
            player && (
              <li key={seat.player} className={`is-${seat.state}`}>
                <Token player={player} size="md" />
                <span>{player.name}</span>
                <i>{seatNote(seat.state)}</i>
              </li>
            )
          );
        })}
      </ul>
    </aside>
  );
}
