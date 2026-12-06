import { useEffect, useRef, useState } from "react";
import type { Connection } from "../../net";
import type { KopfnussStage } from "../../protocol/KopfnussStage";
import { getSettings, subscribeSettings } from "../settings/tv-settings";
import { bumperFace, bumperUrl, bumperVolume } from "./kopfnuss-bumper";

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
    const asked = performance.now();
    // A browser that lets nothing sound unasked still shows the film; one that lets nothing play shows the name.
    v.play()
      .catch(() => {
        silenced = true;
        level();
        return v.play();
      })
      .catch(() => setFailed(true));
    if (import.meta.env.VITE_BUMPER_STATS) {
      let start = -1;
      v.requestVideoFrameCallback(() => (start = Math.round(performance.now() - asked)));
      v.addEventListener("ended", () => {
        const q = v.getVideoPlaybackQuality();
        showStats(`${stage.film}: Start ${start} ms · ${q.totalVideoFrames} Bilder · ${q.droppedVideoFrames} verloren`);
      });
    }
    return subscribeSettings(level);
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
