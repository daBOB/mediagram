import type { Connection } from "../net";
import type { NachtwachePhone } from "../protocol/NachtwachePhone";
import { REALM_HEX, REALM_HEX_BY_INDEX, REALM_INDEX, REALM_NAMES_SHORT } from "../tv/nachtwache/nachtwache-board-coords";
import "./nachtwache-phone.css";

function fmtClock(secs: number): string {
  const s = Math.max(0, Math.floor(secs));
  return `${String(Math.floor(s / 60)).padStart(2, "0")}:${String(s % 60).padStart(2, "0")}`;
}

export function PhoneNachtwache({ phone, conn }: { phone: NachtwachePhone; conn: Connection }) {
  const adult = phone.edition === "adult";
  const rIdx = REALM_INDEX[phone.my_realm];
  const myHex = REALM_HEX[phone.my_realm];
  const portraitUrl = `/nachtwache/char-${phone.edition}-${rIdx}.webp`;
  const distinctKeys = phone.keys.filter((k) => k > 0).length;

  const choose = (index: number) =>
    conn.send({ t: "action", action: { t: "choose", index, at: conn.serverNow() } });

  const playTimeCard = (handIndex: number) =>
    conn.send({ t: "action", action: { t: "cards", button: "time", hand: [handIndex], table: null } });

  return (
    <section
      className={`nw-phone ${adult ? "nw-adult" : "nw-teen"}${phone.obedience ? " nw-obedience-mode" : ""}`}
      style={{ "--nw-realm": myHex } as React.CSSProperties}
    >
      {/* Top identity & live countdown bar */}
      <header className="nw-head">
        <img className="nw-portrait" src={portraitUrl} alt={phone.my_character} />
        <div className="nw-id">
          <div className="nw-id-top">
            <span className="nw-num" style={{ background: myHex }}>
              #{phone.my_number}
            </span>
            <strong className="nw-char">{phone.my_character}</strong>
            {phone.is_chosen_one && <span className="nw-badge nw-badge-gold">★ Auserwählter</span>}
          </div>
          <p className="nw-sub">
            {phone.my_realm_name} · {adult ? "Blutnacht 18+" : "Spuknacht 12+"}
          </p>
        </div>
        <div className={`nw-clock${phone.remaining_secs <= 300 ? " is-urgent" : ""}`}>
          {fmtClock(phone.remaining_secs)}
        </div>
      </header>

      {/* Status flags */}
      {(phone.in_black_hole || phone.has_black_key || phone.plague || phone.no_fly || phone.at_gate_ready) && (
        <div className="nw-flags">
          {phone.in_black_hole && <span className="nw-flag nw-flag-danger">● Im Schwarzen Loch</span>}
          {phone.has_black_key && <span className="nw-flag nw-flag-danger">🗝 Schwarzer Schlüssel (Fluch!)</span>}
          {phone.plague && <span className="nw-flag nw-flag-warn">☣ Seuche (max. 1 Würfel)</span>}
          {phone.no_fly && <span className="nw-flag nw-flag-warn">✕ Flugverbot</span>}
          {phone.at_gate_ready && <span className="nw-flag nw-flag-good">◆ Vor der Pforte!</span>}
        </div>
      )}

      {/* Private 6-Color Key Rack (hidden from TV unless exposed!) */}
      <div className="nw-rack">
        <div className="nw-rack-head">
          <span>Geheimer Schlüsselhalter ({distinctKeys}/6 Farben)</span>
          {phone.rack_exposed && <span className="nw-exposed">Aufgedeckt</span>}
        </div>
        <div className="nw-keys">
          {phone.keys.map((count, i) => (
            <div
              key={i}
              className={`nw-key${count > 0 ? " has-key" : ""}`}
              style={{ "--key-col": REALM_HEX_BY_INDEX[i] } as React.CSSProperties}
            >
              <span className="nw-key-dot" />
              <span className="nw-key-name">{REALM_NAMES_SHORT[i]}</span>
              <strong className="nw-key-cnt">{count}</strong>
            </div>
          ))}
        </div>
      </div>

      {/* Active Turn / Edition / Host Obedience Prompt */}
      <div className={`nw-action-box${phone.obedience ? " is-obedience" : ""}`}>
        {phone.prompt ? (
          <>
            <p className="nw-prompt">{phone.prompt}</p>
            {phone.options.length > 0 && (
              <div className="nw-options">
                {phone.options.map((opt, idx) => (
                  <button
                    key={idx}
                    className={`nw-btn nw-btn-${opt.color}${phone.obedience ? " nw-btn-obey" : ""}`}
                    onClick={() => choose(idx)}
                  >
                    {opt.label}
                  </button>
                ))}
              </div>
            )}
          </>
        ) : (
          <p className="nw-wait">
            {phone.is_my_turn ? "Einen Moment …" : `${phone.active_name} ist am Zug – behalte deine Zeitkarten im Blick!`}
          </p>
        )}
      </div>

      {/* Private Adaptive Time Cards & Kept Fate Cards */}
      {(phone.time_cards.length > 0 || phone.fate_cards.length > 0) && (
        <div className="nw-hand">
          {phone.time_cards.length > 0 && (
            <>
              <h2 className="nw-hand-title">Zeitkarten ({phone.time_cards.length})</h2>
              <div className="nw-cards">
                {phone.time_cards.map((c, idx) => (
                  <div key={`${c.id}-${idx}`} className={`nw-card${c.active_now ? " is-active" : ""}`}>
                    <div className="nw-card-top">
                      <strong>{c.title}</strong>
                      <span className="nw-card-time">{c.time_label}</span>
                    </div>
                    <p className="nw-card-text">{c.text}</p>
                    {c.active_now && (
                      <button className="nw-play-card" onClick={() => playTimeCard(idx)}>
                        {c.social ? "Jetzt auslösen!" : "Zeitkarte spielen"}
                      </button>
                    )}
                  </div>
                ))}
              </div>
            </>
          )}

          {phone.fate_cards.length > 0 && (
            <>
              <h2 className="nw-hand-title">Behaltene Schicksalkarten ({phone.fate_cards.length})</h2>
              <div className="nw-cards">
                {phone.fate_cards.map((c, idx) => (
                  <div key={`${c.id}-${idx}`} className="nw-card nw-card-fate">
                    <div className="nw-card-top">
                      <strong>{c.title}</strong>
                      <span className="nw-card-time">{c.time_label}</span>
                    </div>
                    <p className="nw-card-text">{c.text}</p>
                  </div>
                ))}
              </div>
            </>
          )}
        </div>
      )}
    </section>
  );
}
