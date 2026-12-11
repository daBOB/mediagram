import { useEffect, useRef, useState } from "react";
import type { Connection } from "../../net";
import type { KopfnussStage } from "../../protocol/KopfnussStage";
import { getSettings, subscribeSettings } from "../settings/tv-settings";
import { bumperFace, bumperUrl, bumperVolume, watchStart, watchStats } from "./kopfnuss-bumper";

type BumperStage = Extract<KopfnussStage, { stage: "bumper" }>;

/** Leaves playback numbers on the page for good: they are read off a TV that has no debugging port. */
function showStats(line: string) {
  let box = document.getElementById("kn-bumper-stats");
  if (!box) {
    box = Object.assign(document.createElement("pre"), { id: "kn-bumper-stats" });
    document.body.append(box);
  }
  box.textContent += `${line}\n`;
}

/** The film that names the coming round, full screen over the arena; where it cannot play, the name alone. */
export function KopfnussBumper({ stage, conn }: { stage: BumperStage; conn: Connection }) {
  const video = useRef<HTMLVideoElement>(null);
  // Decided once, on arrival: a page that comes late keeps the name for the rest of the stage.
  const [late] = useState(() => bumperFace(stage.ends_at, conn.serverNow(), false) === "card");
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
    const stops = [subscribeSettings(level), watchStart(v, stage.ends_at, conn.serverNow(), () => setFailed(true))];
    if (import.meta.env.VITE_BUMPER_STATS) stops.push(watchStats(v, stage.film, showStats));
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
  }, [stage.film]);

  if (late || failed) {
    return (
      <div className="kn-bumper-card">
        <p>{stage.title}</p>
      </div>
    );
  }
  return <video ref={video} className="kn-bumper" src={bumperUrl(stage.film)} playsInline preload="auto" onError={() => setFailed(true)} />;
}
