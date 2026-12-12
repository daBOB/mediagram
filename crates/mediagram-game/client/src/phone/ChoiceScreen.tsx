import { useState, type CSSProperties, type KeyboardEvent } from "react";
import { useServerNow, type Connection } from "../net";
import type { PhoneScreen } from "../protocol/PhoneScreen";
import { ANSWER_MARKS } from "../ui/answers";
import { PowerChoice } from "./power/PowerChoice";
import { isBuzz, keyGrid, keyText } from "./key-grid";
import { EARLY_MS, useEarlyLock } from "./early-lock";
import "./numbered-keys.css";
import "./choice-screen.css";
import "./choice-keys.css";

type Choice = Extract<PhoneScreen, { kind: "choice" }>;

/** A question on the controller: on the glass what is asked and how long is left, beside it the answers as
 *  keys that light up on every phone at `opens_at`. Kopfnuss power plays (`screen.tricks`) cover the keys, and
 *  then the answer block is the power plays'. */
export function ChoiceScreen({ screen, conn }: { screen: Choice; conn: Connection }) {
  const now = useServerNow(conn);
  const [localPick, setLocalPick] = useState<number | null>(null);
  const picked = screen.picked ?? localPick;
  // a buzzer takes presses as early as the host does, and one before that locks it a second ("Zu früh!")
  const buzz = isBuzz(screen.options);
  const early = useEarlyLock(now);
  const open = now >= screen.opens_at - (buzz ? EARLY_MS : 0);
  // Without a closing time the choice waits for the player: no clock, no meter.
  const timed = screen.closes_at !== null;
  const closes = screen.closes_at ?? Infinity;
  const closed = now >= closes;
  const tooEarly = buzz && !closed && picked === null && (!open || early.locked);
  const live = open && !closed && picked === null && !tooEarly;

  const pick = (index: number) => {
    if (tooEarly) {
      // sent all the same, so the host locks in step
      early.refuse(conn.serverNow());
      return conn.send({ t: "action", action: { t: "choose", index, at: conn.serverNow() } });
    }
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

  // The question is what is read large; a choice without one (a vote, a pick) has its prompt there instead.
  const large = screen.question ?? screen.prompt;
  const grid = { "--cols": keyGrid(screen.options.length).cols } as CSSProperties;

  return (
    <section className={`screen choice${screen.status?.out ? " choice-out" : ""}`}>
      <div className="choice-glass">
        <header className="choice-head">
          {screen.question && <span>{screen.prompt}</span>}
          {timed && (
            <span className="choice-clock" aria-live="polite">
              {early.locked
                ? "Zu früh!"
                : !open
                  ? `Gleich … ${Math.ceil((screen.opens_at - now) / 1000)}`
                  : picked !== null
                    ? "Eingeloggt"
                    : `${Math.ceil(left / 1000)} s`}
            </span>
          )}
        </header>
        {timed && (
          <div className="meter" aria-hidden="true">
            <div className="meter-fill" style={{ transform: `scaleX(${open ? left / total : 1})` }} />
          </div>
        )}
        <p className={`choice-question${(large?.length ?? 0) > 80 ? " choice-question-long" : ""}`}>{large}</p>
        {screen.status && <p className="choice-status">{screen.status.text}</p>}
      </div>
      {powered ? (
        <PowerChoice screen={screen} conn={conn} picked={picked} onPick={pick} />
      ) : (
        <div className={`keys${open ? " keys-open" : ""}${isBuzz(screen.options) ? " keys-buzz" : ""}`} style={grid}>
          {screen.options.map((o, i) => (
            <button
              key={i}
              className={`key key-${o.color} key-text-${keyText(o.label, screen.options.length)}${picked === i ? " key-picked" : ""}${picked !== null && picked !== i ? " key-dim" : ""}`}
              aria-disabled={!live}
              aria-label={early.locked && i === 0 ? "Zu früh!" : screen.numbered ? `${i + 1}: ${o.label}` : o.label}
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
                {early.locked && i === 0 ? "Zu früh!" : o.label}
              </span>
            </button>
          ))}
        </div>
      )}
    </section>
  );
}
