import { useEffect } from "react";
import { useServerNow, type Connection } from "../net";
import { playBeep } from "./buzzer-sound";
import { countdownNumber } from "./countdown-number";
import "./start-countdown.css";

type Props = { startsAt: number; game: string; conn: Connection; over?: boolean; beep?: boolean };

/**
 * What every screen shows once a game was started, until it begins: the game's name and the seconds
 * left, on the box's clock so all screens count together. `over`: laid over the screen (the TV's
 * lobby); otherwise it fills the place it is put in (the phone's lobby). `beep`: a tone per number.
 */
export function StartCountdown({ startsAt, game, conn, over, beep }: Props) {
  const n = countdownNumber(startsAt, useServerNow(conn));
  useEffect(() => {
    // the last number rings higher
    if (beep) playBeep(n === 1 ? 1175 : 880);
  }, [n, beep]);
  return (
    <div className={`start-countdown${over ? " start-countdown-over" : ""}`} role="timer" aria-live="assertive">
      <p className="start-countdown-kicker">Macht euch bereit</p>
      <h2 className="start-countdown-game">{game}</h2>
      {/* keyed by the number, so each one pops in afresh */}
      <p className="start-countdown-number" key={n}>
        {n}
      </p>
    </div>
  );
}
