import { useState } from "react";
import { useServerNow, type Connection } from "../net";
import type { TapSetPhone } from "../protocol/TapSetPhone";
import { clockText, hasLongWord, mayTap, rested, shareLeft } from "../ui/tap-set";
import "./tap-set-phone.css";

type Open = Exclude<TapSetPhone, { view: "wait" }>;

/** The longest word a topic key and the name card hold at full size. */
const KEY_WORD = 9;
const CARD_WORD = 11;

/**
 * Gleich und Gleich and Der Reihe nach on the phone. Every tap is final and the phone never
 * says whether it was right: one name with a key per topic, or five items tapped in order.
 */
export function PhoneTapSet({ phone, conn }: { phone: TapSetPhone; conn: Connection }) {
  if (phone.view === "wait") {
    return (
      <section className="screen">
        <h1 className="screen-title">{phone.title}</h1>
        <p className="screen-text">{phone.text}</p>
      </section>
    );
  }
  return <OpenSet phone={phone} conn={conn} />;
}

function OpenSet({ phone, conn }: { phone: Open; conn: Connection }) {
  const now = useServerNow(conn);
  // The screen whose tap is on its way: the keys rest until the host has sent the next one,
  // so a second quick tap places nothing the player has not seen.
  const [sentFrom, setSentFrom] = useState<Open | null>(null);
  // When the screen on show arrived. A new name rests a moment before its keys work; the items of
  // Der Reihe nach stay where they are, so a double tap there only finds its item taken.
  const [shown, setShown] = useState(() => ({ screen: phone, at: conn.serverNow() }));
  if (shown.screen !== phone) setShown({ screen: phone, at: conn.serverNow() });
  const left = phone.closes_at - now;
  const live = left > 0 && mayTap(phone, sentFrom) && (phone.view === "order" || rested(now, shown.at));
  // One long topic sets both keys smaller, so the pair stays even.
  const smallKeys = phone.view === "topics" && phone.topics.some((topic) => hasLongWord(topic, KEY_WORD));
  const tap = (pick: number) => {
    if (!live) return;
    setSentFrom(phone);
    conn.send({ t: "action", action: { t: "set_tap", step: phone.step, pick } });
  };

  return (
    <section className="screen tap-set">
      <p className="ts-round">{phone.title}</p>
      <h1 className="ts-task">{phone.task}</h1>
      <div className="meter" aria-hidden="true">
        <div className="meter-fill" style={{ transform: `scaleX(${shareLeft(now, phone.opens_at, phone.closes_at)})` }} />
      </div>
      <p className="ts-count">
        <span aria-live={phone.view === "order" ? "polite" : undefined}>
          {phone.view === "topics" ? phone.step + 1 : phone.step} von {phone.of}
        </span>
        <span>{clockText(left)}</span>
      </p>
      {phone.view === "topics" ? (
        <>
          {/* read out as it changes: the next name is what a player who cannot see the card needs */}
          <p className={`ts-now${hasLongWord(phone.name, CARD_WORD) ? " is-long" : ""}`} aria-live="polite">
            {phone.name}
          </p>
          <div className="ts-push">
            {phone.topics.map((topic, pick) => (
              <button
                key={pick}
                className={`${pick === 0 ? "ts-left" : "ts-right"}${smallKeys ? " is-long" : ""}`}
                disabled={!live}
                onClick={() => tap(pick)}
              >
                {topic}
              </button>
            ))}
          </div>
        </>
      ) : (
        <ol className="ts-items">
          {phone.items.map((item, slot) => {
            const place = phone.taken[slot];
            return (
              <li key={slot}>
                <button className={`ts-item${place != null ? " is-set" : ""}`} disabled={!live || place != null} onClick={() => tap(slot)}>
                  {place != null && <b>{place}</b>}
                  {item}
                </button>
              </li>
            );
          })}
        </ol>
      )}
    </section>
  );
}
