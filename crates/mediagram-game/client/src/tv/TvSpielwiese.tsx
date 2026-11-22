import { useEffect, useState } from "react";
import type { SpielwieseScene } from "../protocol/SpielwieseScene";
import type { PadState } from "./spielwiese/pad-state";

type Props = { scene: SpielwieseScene; pad: PadState };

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

/** Spielwiese on the TV: the stage's name, plus the delay readout while a minigame plays. */
export function TvSpielwiese({ scene, pad }: Props) {
  return (
    <section className="tv-sw">
      {scene.stage.stage === "play" && <PadDelayReadout pad={pad} />}
      <p className="tv-sw-stage">{scene.stage.stage}</p>
    </section>
  );
}
