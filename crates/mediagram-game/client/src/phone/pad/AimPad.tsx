import { useRef } from "react";
import { centred, DEFAULT_MAP, pointing, toScreen } from "./aim-map";
import { currentMap, rememberMap } from "./aim-store";
import { useMotion, type MotionSample } from "./motion";
import { PAD } from "./pad-buttons";
import type { PadSender } from "./pad-sender";
import { usePadTick } from "./use-pad-tick";
import "./pad.css";

const HOLD_MS = 1000;
const TAP_MS = 60; // long enough to span a few frames so the TV sees the press

/** Held upright and pointed at the TV: where the top edge points is where the cursor is. */
export function AimPad({ sender }: { sender: PadSender }) {
  const map = useRef(currentMap() ?? DEFAULT_MAP);
  const latest = useRef<MotionSample | null>(null);
  const pos = useRef({ x: 0.5, y: 0.5 });
  const buttons = useRef(0);
  const hold = useRef<{ timer: ReturnType<typeof setTimeout>; long: boolean } | null>(null);
  usePadTick(sender);

  const push = () => sender.set(pos.current.x, pos.current.y, buttons.current);

  useMotion("portrait", 60, (samples) => {
    latest.current = samples[samples.length - 1];
    pos.current = toScreen(map.current, pointing(latest.current.q));
    push();
  });

  const down = () => {
    const h = { long: false, timer: setTimeout(() => {
      h.long = true;
      if (!latest.current) return;
      map.current = centred(map.current, pointing(latest.current.q));
      rememberMap(map.current);
    }, HOLD_MS) };
    hold.current = h;
  };
  const up = () => {
    const h = hold.current;
    hold.current = null;
    if (!h) return;
    clearTimeout(h.timer);
    if (h.long) return;
    buttons.current = PAD.fire;
    push();
    setTimeout(() => {
      buttons.current = 0;
      push();
    }, TAP_MS);
  };
  return (
    <section className="pad-aim" onPointerDown={down} onPointerUp={up} onPointerCancel={up}>
      <p className="pad-hint">Tippen zum Schießen, halten zum Zentrieren</p>
    </section>
  );
}
