import { useEffect, useState } from "react";
import { useServerNow, type Connection } from "../net";
import type { Pause } from "../protocol/Pause";
import { countdownNumber } from "./countdown-number";
import { andList } from "./fluechtig-naming";
import "./game-pause.css";

type Props = {
  pause: Pause;
  /** This screen may go on without them: the leader's phone, and the TV (its remote). */
  canPlayOn: boolean;
  conn: Connection;
  /** The TV: the stand-by picture fills the screen and whatever film was running holds still. */
  tv?: boolean;
};

/**
 * A game that waits for a phone that went away, laid over every screen. The user's stand-by picture on the TV
 * (staged beside the host's lines, not in git); a TV without it shows the card alone.
 */
export function GamePause({ pause, canPlayOn, conn, tv }: Props) {
  const now = useServerNow(conn, true);
  const [picture, setPicture] = useState(true);
  useHoldFilms(tv === true);
  const who = andList(pause.missing);
  const playOn = () => conn.send({ t: "action", action: { t: "play_on" } });
  return (
    <div className={`game-pause${tv ? " game-pause-tv" : ""}`} role="alertdialog" aria-live="assertive" aria-label="Technische Störung">
      {tv && picture && <img className="game-pause-picture" src="/kopfnuss-host/stand-by.jpg" alt="" onError={() => setPicture(false)} />}
      <div className="game-pause-card">
        <p className="game-pause-kicker">Technische Störung</p>
        {pause.resumes_at !== null ? (
          <>
            <h2 className="game-pause-title">Alle wieder da</h2>
            <p className="game-pause-number" key={countdownNumber(pause.resumes_at, now)}>
              {countdownNumber(pause.resumes_at, now)}
            </p>
          </>
        ) : (
          <>
            <h2 className="game-pause-title">Wir warten auf {who}</h2>
            <p className="game-pause-text">
              {pause.missing.length > 1 ? "Ihre Handys sind" : "Das Handy ist"} nicht mehr verbunden. Das Spiel steht, bis{" "}
              {pause.missing.length > 1 ? "alle wieder da sind" : "es wieder da ist"}
              {pause.leader ? ` – oder ${pause.leader} spielt ohne ${who} weiter.` : "."}
            </p>
            {canPlayOn && (
              <button className="cta game-pause-play-on" onClick={playOn} autoFocus>
                Ohne {who} weiter
              </button>
            )}
          </>
        )}
      </div>
    </div>
  );
}

/** Holds every film on the page still while mounted, and lets the ones it held play on afterwards. */
function useHoldFilms(on: boolean) {
  useEffect(() => {
    if (!on) return;
    const held = [...document.querySelectorAll("video")].filter((v) => !v.paused);
    held.forEach((v) => v.pause());
    // a film that was still loading starts during the pause: hold it too ("play" does not bubble, so capture it)
    const hold = (e: Event) => {
      if (!(e.target instanceof HTMLVideoElement)) return;
      e.target.pause();
      if (!held.includes(e.target)) held.push(e.target);
    };
    document.addEventListener("play", hold, true);
    return () => {
      document.removeEventListener("play", hold, true);
      held.forEach((v) => void v.play().catch(() => {}));
    };
  }, [on]);
}
