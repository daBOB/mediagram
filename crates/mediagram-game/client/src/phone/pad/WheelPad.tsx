import { useRef, useState } from "react";
import { HoldButton } from "./HoldButton";
import { useMotion } from "./motion";
import { PAD } from "./pad-buttons";
import type { PadSender } from "./pad-sender";
import { usePadTick } from "./use-pad-tick";
import { steer } from "./wheel";
import "./pad.css";

/** Held sideways like a steering wheel: tilt steers, brake under the left thumb, gas under the right. */
export function WheelPad({ sender }: { sender: PadSender }) {
  const x = useRef(0);
  const heldRef = useRef(0);
  const [held, setHeld] = useState(0);
  usePadTick(sender);

  useMotion("landscape", 60, (samples) => {
    const s = samples[samples.length - 1];
    if (s.rot === 90 || s.rot === 270) x.current = steer(s.g, s.rot);
    sender.set(x.current, 0, heldRef.current);
  });

  const hold = (bit: number) => (on: boolean) => {
    heldRef.current = on ? heldRef.current | bit : heldRef.current & ~bit;
    setHeld(heldRef.current);
    sender.set(x.current, 0, heldRef.current);
  };
  return (
    <section className="pad-wheel">
      <HoldButton label="Bremse" held={!!(held & PAD.brake)} onHold={hold(PAD.brake)} />
      <HoldButton label="Extra" held={!!(held & PAD.extra)} onHold={hold(PAD.extra)} />
      <HoldButton label="Gas" held={!!(held & PAD.gas)} onHold={hold(PAD.gas)} />
    </section>
  );
}
