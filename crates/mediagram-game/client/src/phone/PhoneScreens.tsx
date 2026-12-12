import type { Connection } from "../net";
import type { PhoneView } from "../protocol/PhoneView";
import { CardsDesk } from "./CardsDesk";
import { ChoiceScreen } from "./ChoiceScreen";
import { OutcomeScreen } from "./OutcomeScreen";
import { PhoneEstimate } from "./PhoneEstimate";
import { PhoneFluechtig } from "./PhoneFluechtig";
import { PhoneHowTo } from "./PhoneHowTo";
import { PhoneLetztesWort } from "./PhoneLetztesWort";
import { PhoneLobby } from "./PhoneLobby";
import { PhoneNachtwache } from "./PhoneNachtwache";
import { PhonePriceKeypad } from "./PhonePriceKeypad";
import { PhoneSheet } from "./PhoneSheet";
import { PhoneTapSet } from "./PhoneTapSet";
import { PadScreen } from "./pad/PadScreen";

/** The screen the host sent, drawn by the part that knows its kind. */
export function Screen({ view, conn, onBecomeBoard }: { view: PhoneView; conn: Connection; onBecomeBoard: () => void }) {
  const { me, screen } = view;
  const act = (action: Parameters<Connection["send"]>[0]) => conn.send(action);

  switch (screen.kind) {
    case "lobby":
      return <PhoneLobby me={me} screen={screen} conn={conn} onBecomeBoard={onBecomeBoard} adminChoice={view.admin_choice} />;
    case "wait":
      return <Centered title={screen.title} text={screen.text} />;
    case "how_to":
      return <PhoneHowTo screen={screen} conn={conn} />;
    case "choice":
      return <ChoiceScreen key={`${screen.opens_at}:${conn.opens}`} screen={screen} conn={conn} />;
    case "cards":
      return <CardsDesk desk={screen.desk} conn={conn} />;
    case "sheet":
      return <PhoneSheet screen={screen} conn={conn} />;
    case "fluechtig":
      return <PhoneFluechtig phone={screen.phone} me={me} conn={conn} />;
    case "price":
      // keyed by the article, so the next one starts with an empty keypad
      return <PhonePriceKeypad key={screen.keypad.opens_at} keypad={screen.keypad} conn={conn} />;
    case "estimate":
      // keyed by when it opened, so a new estimate starts with an empty keypad
      return <PhoneEstimate key={screen.keypad.opens_at} keypad={screen.keypad} conn={conn} />;
    case "letztes_wort":
      return <PhoneLetztesWort phone={screen.phone} conn={conn} />;
    case "tap_set":
      // keyed by the set, so the next one starts with no tap on its way
      return <PhoneTapSet key={screen.phone.view === "wait" ? "wait" : screen.phone.opens_at} phone={screen.phone} conn={conn} />;
    case "nachtwache":
      return <PhoneNachtwache phone={screen.phone} conn={conn} />;
    case "pad":
      return <PadScreen screen={screen} conn={conn} />;
    case "outcome":
      return <OutcomeScreen screen={screen} score={me.score} />;
    case "final":
      return (
        <section className="screen final">
          {screen.side ? (
            <h1 className="screen-title">{screen.rank === 1 ? "Gewonnen!" : "Verloren"}</h1>
          ) : (
            <>
              <p className="rank" aria-label={`Platz ${screen.rank} von ${screen.of}`}>
                {screen.rank}.
              </p>
              <p className="screen-text">
                Platz {screen.rank} von {screen.of}{screen.hide_points ? "" : ` mit ${screen.score} Punkten`}
              </p>
            </>
          )}
          {screen.can_restart ? (
            <button className="cta" onClick={() => act({ t: "action", action: { t: "back_to_lobby" } })}>
              Zurück zur Lobby
            </button>
          ) : (
            <p className="hint">Die Spielleitung entscheidet, wie es weitergeht.</p>
          )}
        </section>
      );
  }
}

/** A title and a line of text, for the moments with nothing to do. */
export function Centered({ title, text }: { title: string; text?: string | null }) {
  return (
    <section className="screen">
      <h1 className="screen-title">{title}</h1>
      {text && <p className="screen-text">{text}</p>}
    </section>
  );
}
