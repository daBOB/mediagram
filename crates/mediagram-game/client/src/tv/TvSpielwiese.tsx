import { useEffect, useState } from "react";
import type { Connection } from "../net";
import type { PlayerInfo } from "../protocol/PlayerInfo";
import type { SpielwieseScene } from "../protocol/SpielwieseScene";
import type { PadState } from "./spielwiese/pad-state";

type Props = { scene: SpielwieseScene; players: PlayerInfo[]; conn: Connection; pad: PadState };

/** Dot travel from the field's centre at full stick, as a share of the field's half size. */
const REACH = 0.45;

/** Spielwiese on the TV. The Probe stage follows every stick and shows the phone-to-TV delay. */
export function TvSpielwiese({ players, conn, pad }: Props) {
  const [, frame] = useState(0);
  // the pad state lives outside React, so a repaint per animation frame is what shows it
  useEffect(() => {
    let id = requestAnimationFrame(function tick() {
      frame((n) => n + 1);
      id = requestAnimationFrame(tick);
    });
    return () => cancelAnimationFrame(id);
  }, []);

  const now = conn.serverNow();
  const { n, median, p95 } = pad.delay.summary();
  return (
    <section className="tv-sw">
      <p className="tv-sw-readout">
        n={n} median={median.toFixed(0)} p95={p95.toFixed(0)} ms
      </p>
      {players.map((p) => {
        const s = pad.latest(p.id, now);
        return (
          <span
            key={p.id}
            className="tv-sw-dot"
            style={{
              background: p.color,
              left: `${50 + s.x * REACH * 100}%`,
              top: `${50 - s.y * REACH * 100}%`,
            }}
          />
        );
      })}
    </section>
  );
}
