import { useState, type KeyboardEvent } from "react";
import { useServerNow, type Connection } from "../net";
import type { PhoneScreen } from "../protocol/PhoneScreen";
import { ANSWER_MARKS } from "../ui/answers";
import { POWER_NAMES } from "../ui/power-plays";
import { PowerChoice } from "./power/PowerChoice";
import "./numbered-keys.css";

type Choice = Extract<PhoneScreen, { kind: "choice" }>;

/** Answer buttons that light up on every phone at `opens_at`. Kopfnuss power plays (`screen.tricks`) cover
 *  them, and then the answer area is the power-play canvas; without them they are the plain buzzer buttons
 *  every game uses. */
export function ChoiceScreen({ screen, conn }: { screen: Choice; conn: Connection }) {
  const now = useServerNow(conn);
  const [localPick, setLocalPick] = useState<number | null>(null);
  const picked = screen.picked ?? localPick;
  const open = now >= screen.opens_at;
  // Without a closing time the choice waits for the player: no clock, no meter.
  const timed = screen.closes_at !== null;
  const closes = screen.closes_at ?? Infinity;
  const closed = now >= closes;
  const live = open && !closed && picked === null;

  const pick = (index: number) => {
    if (!live) return;
    const at = conn.serverNow();
    // An untimed choice never locks on the tap alone: a tap lost in a reconnect
    // would leave the button dead with no clock to end the wait. The host
    // ignores a repeat, and its next screen replaces this one.
    if (timed) setLocalPick(index);
    // no buzz on the tap itself: the host taking the pick buzzes ("accepted")
    conn.send({ t: "action", action: { t: "choose", index, at } });
  };

  const onKey = (e: KeyboardEvent, index: number) => {
    if (e.key === "Enter" || e.key === " ") {
      e.preventDefault();
      if (!e.repeat) pick(index);
    }
  };

  const left = Math.max(0, closes - now);
  const total = closes - screen.opens_at;
  const powered = screen.tricks.length > 0;

  return (
    <section className={`screen choice${screen.status?.out ? " choice-out" : ""}`}>
      <header className="choice-head">
        <span>{screen.prompt}</span>
        {timed && (
          <span className="choice-clock" aria-live="polite">
            {!open ? `Gleich … ${Math.ceil((screen.opens_at - now) / 1000)}` : picked !== null ? "Eingeloggt" : `${Math.ceil(left / 1000)} s`}
          </span>
        )}
      </header>
      {powered && (
        <ul className="choice-tricks" aria-label="Power-Plays auf deinem Handy">
          {screen.tricks.map((t) => (
            <li key={t.play} className={`choice-trick choice-trick-${t.play}`}>
              {POWER_NAMES[t.play]}
              {t.count > 1 && ` ×${t.count}`}
            </li>
          ))}
        </ul>
      )}
      {timed && (
        <div className="meter" aria-hidden="true">
          <div className="meter-fill" style={{ transform: `scaleX(${open ? left / total : 1})` }} />
        </div>
      )}
      {screen.status && <p className="choice-status">{screen.status.text}</p>}
      {powered ? (
        <PowerChoice screen={screen} conn={conn} picked={picked} onPick={pick} />
      ) : (
        <div className={`keys${open ? " keys-open" : ""}`}>
          {screen.options.map((o, i) => (
            <button
              key={i}
              className={`key key-${o.color}${picked === i ? " key-picked" : ""}${picked !== null && picked !== i ? " key-dim" : ""}`}
              aria-disabled={!live}
              aria-label={screen.numbered ? `${i + 1}: ${o.label}` : o.label}
              onPointerDown={() => pick(i)}
              onKeyDown={(e) => onKey(e, i)}
            >
              {screen.numbered && (
                <span className="key-num" aria-hidden="true">
                  {i + 1}
                </span>
              )}
              <span className={`key-mark${screen.numbered ? " key-mark-corner" : ""}`} aria-hidden="true">
                {ANSWER_MARKS[o.color]}
              </span>
              <span className="key-label" aria-hidden="true">
                {o.label}
              </span>
            </button>
          ))}
        </div>
      )}
    </section>
  );
}
