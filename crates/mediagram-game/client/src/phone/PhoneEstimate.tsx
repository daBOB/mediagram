import { useState } from "react";
import { useServerNow, type Connection } from "../net";
import type { EstimateKeypad } from "../protocol/EstimateKeypad";
import { KEYS, plain, toCents, typeKey } from "../ui/price";
import "./price-keypad.css";
import { useSentGuess } from "./use-sent-guess";

/** A number typed on the phone and sent once: Gipfelsturm's estimate, or the stake of a Hot Seat bet. The
 *  question, Preisfrage's keypad without the euro, one send; locked once it is out. Numbers travel in hundredths,
 *  the keypad's arithmetic in cents. */
export function PhoneEstimate({ keypad, conn }: { keypad: EstimateKeypad; conn: Connection }) {
  const now = useServerNow(conn);
  const [text, setText] = useState("");
  const [sent, sendGuess] = useSentGuess(keypad.sent, keypad, (hundredths) => conn.send({ t: "action", action: { t: "estimate", hundredths } }));
  const open = now >= keypad.opens_at && now < keypad.closes_at;
  const value = toCents(text);
  const left = Math.max(0, keypad.closes_at - Math.max(now, keypad.opens_at));
  const send = () => {
    if (!open || value === null || sent !== null) return;
    sendGuess(value);
  };

  return (
    <section className="screen price-keypad">
      <header className="pk-head">
        <div>
          <p className="pk-name">{keypad.question}</p>
          <p className="pk-round">{keypad.label}{open && sent === null ? ` · noch ${Math.ceil(left / 1000)} s` : ""}</p>
        </div>
      </header>
      <div className="meter" aria-hidden="true">
        <div className="meter-fill" style={{ transform: `scaleX(${left / (keypad.closes_at - keypad.opens_at)})` }} />
      </div>
      {sent !== null ? (
        <div className="pk-sent">
          <p className="screen-title">Dein Tipp</p>
          <p className="pk-sent-price">{plain(sent)}</p>
          <p className="screen-text">Warte auf die Auflösung …</p>
        </div>
      ) : (
        <>
          <output className={`pk-display${text ? "" : " is-empty"}`} aria-live="polite">
            {text || "0"}
          </output>
          <div className="pk-keys">
            {KEYS.map((key) => (
              <button key={key} className="pk-key" disabled={!open} onClick={() => setText(typeKey(text, key, keypad.max))}>
                {key}
              </button>
            ))}
          </div>
          <button className="cta pk-send" disabled={!open || value === null} onClick={send}>
            {now < keypad.opens_at ? "Gleich geht's los …" : keypad.send}
          </button>
        </>
      )}
    </section>
  );
}
