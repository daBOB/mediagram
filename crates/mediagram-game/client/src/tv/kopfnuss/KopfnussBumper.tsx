import { useEffect, useRef, useState } from "react";
import type { Connection } from "../../net";
import { getSettings, subscribeSettings } from "../settings/tv-settings";
import { FILM_MS, bumperFace, bumperVolume, watchStart, watchStats } from "./kopfnuss-bumper";

/** A film of `length` ms at `src` that has to be over by `endsAt`; `title` stands in where it cannot play. */
type Film = { src: string; title: string; endsAt: number; length?: number };

/** Leaves playback numbers on the page for good: they are read off a TV that has no debugging port. */
function showStats(line: string) {
  let box = document.getElementById("kn-bumper-stats");
  if (!box) {
    box = Object.assign(document.createElement("pre"), { id: "kn-bumper-stats" });
    document.body.append(box);
  }
  box.textContent += `${line}\n`;
}

/** A film full screen over the arena: the one that names the coming round, or the show's intro. Where it cannot
 *  play, its title alone. */
export function KopfnussBumper({ film, conn, paused = false }: { film: Film; conn: Connection; paused?: boolean }) {
  const { src, title, endsAt, length = FILM_MS } = film;
  const video = useRef<HTMLVideoElement>(null);
  // Decided once, on arrival: a page that comes late keeps the name for the rest of the stage.
  const [late] = useState(() => bumperFace(endsAt, conn.serverNow(), false, length) === "card");
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    const v = video.current;
    if (!v) return;
    let silenced = false;
    const level = () => {
      const { muted, volume } = bumperVolume(getSettings());
      v.volume = volume;
      v.muted = muted || silenced;
    };
    level();
    const stops = [subscribeSettings(level), watchStart(v, endsAt, conn.serverNow(), () => setFailed(true), length)];
    if (import.meta.env.VITE_BUMPER_STATS) stops.push(watchStats(v, title, showStats));
    // A browser that lets nothing sound unasked still shows the film; one that lets nothing play shows the name.
    v.play()
      .catch((why: unknown) => {
        // the silent second try is for a browser that lets nothing sound unasked. A film taken off the screen
        // because it was given up fails here too, and must not then play on unseen under the round's start.
        if ((why as { name?: string } | null)?.name !== "NotAllowedError") throw why;
        silenced = true;
        level();
        return v.play();
      })
      .catch(() => setFailed(true));
    return () => stops.forEach((stop) => stop());
  }, [src]);

  // A paused show holds its film too, so the film and the game's clock go on together.
  useEffect(() => {
    const v = video.current;
    if (!v || v.ended || v.currentTime === 0) return;
    if (paused) v.pause();
    else v.play().catch(() => {});
  }, [paused]);

  if (late || failed) {
    return (
      <div className="kn-bumper-card">
        <p>{title}</p>
      </div>
    );
  }
  return <video ref={video} className="kn-bumper" src={src} playsInline preload="auto" onError={() => setFailed(true)} />;
}
