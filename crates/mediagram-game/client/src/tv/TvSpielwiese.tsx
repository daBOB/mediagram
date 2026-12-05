import { useEffect, useState } from "react";
import type { SpielwieseScene } from "../protocol/SpielwieseScene";
import type { Connection } from "../net";
import type { PlayerInfo } from "../protocol/PlayerInfo";
import type { PadState } from "./spielwiese/pad-state";
import { SwCalibrate } from "./spielwiese/SwCalibrate";
import { SwIntro } from "./spielwiese/SwIntro";
import { SwPlay } from "./spielwiese/SwPlay";
import { SwResult } from "./spielwiese/SwResult";
import "./spielwiese/spielwiese.css";

type Props = { scene: SpielwieseScene; pad: PadState; players: PlayerInfo[]; conn: Connection };

/** The phone-to-TV delay, repainted per animation frame because the pad state lives outside React. */
function PadDelayReadout({ pad }: { pad: PadState }) {
  const [, frame] = useState(0);
  useEffect(() => {
    let id = requestAnimationFrame(function tick() {
      frame((n) => n + 1);
      id = requestAnimationFrame(tick);
    });
    return () => cancelAnimationFrame(id);
  }, []);
  const { n, median, p95 } = pad.delay.summary();
  return (
    <p className="tv-sw-readout">
      n={n} median={median.toFixed(0)} p95={p95.toFixed(0)} ms
    </p>
  );
}

/** Spielwiese on the TV: one view per stage; the final ranking is the room's ceremony drawn over it. */
export function TvSpielwiese({ scene, pad, players, conn }: Props) {
  const s = scene.stage;
  return (
    <section className="tv-sw">
      {s.stage === "intro" && <SwIntro />}
      {s.stage === "calibrate" && <SwCalibrate ready={s.ready} players={players} />}
      {s.stage === "play" && (
        <>
          <SwPlay minigame={s.minigame} startsAt={s.starts_at} conn={conn} />
          <PadDelayReadout pad={pad} />
        </>
      )}
      {s.stage === "result" && <SwResult minigame={s.minigame} order={s.order} gained={s.gained} players={players} />}
    </section>
  );
}
