import type { Connection } from "../net";
import type { PhoneScreen } from "../protocol/PhoneScreen";
import { howToOf } from "../ui/show-how-to";

type HowTo = Extract<PhoneScreen, { kind: "how_to" }>;

/** Before a step of a show: how it goes, and "Verstanden" once read. The show goes on when everyone has. */
export function PhoneHowTo({ screen, conn }: { screen: HowTo; conn: Connection }) {
  const understood = () => conn.send({ t: "action", action: { t: "choose", index: 0, at: conn.serverNow() } });
  return (
    <section className="screen lobby">
      {/* the controller frame hides a lobby's title on a player's phone, so the round is named up here */}
      <p className="kicker">Als Nächstes: {screen.title}</p>
      <details className="lobby-how" open>
        <summary className="kicker">So geht's</summary>
        <ol>
          {howToOf(screen.title, screen.game).map((step) => (
            <li key={step}>{step}</li>
          ))}
        </ol>
      </details>
      {screen.understood ? (
        <p className="screen-text">Verstanden ✓ Gleich geht's weiter.</p>
      ) : (
        <button className="cta" onClick={understood}>
          Verstanden
        </button>
      )}
    </section>
  );
}
