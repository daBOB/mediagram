import { buzz } from "../app-bridge";
import { useRef } from "react";
import { pointing } from "./aim-map";
import { useMotion, type MotionSample } from "./motion";
import type { PadSender } from "./pad-sender";
import { SwingBuffer } from "./throw-detect";
import { usePadTick } from "./use-pad-tick";
import "./pad.css";

/** Thumb down to wind up, swing, thumb up to let go; the swing is read once, at the release. */
export function ThrowPad({ sender, centreYaw }: { sender: PadSender; centreYaw: number | null }) {
  const buffer = useRef(new SwingBuffer());
  const latest = useRef<MotionSample | null>(null);
  const downYaw = useRef(0);
  usePadTick(sender);

  useMotion("portrait", 100, (samples) => {
    for (const s of samples) buffer.current.push(s);
    latest.current = samples[samples.length - 1];
  });

  return (
    <section
      className="pad-throw"
      onPointerDown={(e) => {
        e.currentTarget.setPointerCapture(e.pointerId);
        if (latest.current) downYaw.current = pointing(latest.current.q).yaw;
      }}
      onPointerUp={() => {
        const now = latest.current?.t;
        if (now === undefined) return;
        sender.throwNow(buffer.current.release(now, centreYaw ?? downYaw.current));
        buzz("throw");
      }}
    >
      <p className="pad-hint">Daumen halten, ausholen, loslassen</p>
    </section>
  );
}
