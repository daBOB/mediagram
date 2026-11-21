import { useEffect, useRef, useState, type PointerEvent } from "react";
import { PAD } from "./pad-buttons";
import type { PadSender } from "./pad-sender";
import "./pad.css";

type Stick = { id: number; cx: number; cy: number; x: number; y: number };

/** Held sideways: a free-placement stick under the left thumb, A and B under the right. */
export function StickPad({ sender }: { sender: PadSender }) {
  const [stick, setStick] = useState<Stick | null>(null);
  const [held, setHeld] = useState(0);
  const stickRef = useRef<Stick | null>(null);
  const heldRef = useRef(0);

  useEffect(() => {
    let raf = requestAnimationFrame(function loop() {
      sender.tick();
      raf = requestAnimationFrame(loop);
    });
    return () => {
      cancelAnimationFrame(raf);
      sender.stop();
    };
  }, [sender]);

  const push = () => {
    const s = stickRef.current;
    sender.set(s?.x ?? 0, s?.y ?? 0, heldRef.current);
  };
  const place = (s: Stick | null) => {
    stickRef.current = s;
    setStick(s);
    push();
  };

  const down = (e: PointerEvent<HTMLDivElement>) => {
    if (stickRef.current) return;
    e.currentTarget.setPointerCapture(e.pointerId);
    place({ id: e.pointerId, cx: e.clientX, cy: e.clientY, x: 0, y: 0 });
  };
  const move = (e: PointerEvent<HTMLDivElement>) => {
    const s = stickRef.current;
    if (!s || s.id !== e.pointerId) return;
    const r = window.innerHeight * 0.15;
    let dx = (e.clientX - s.cx) / r;
    let dy = (s.cy - e.clientY) / r; // y up is positive
    const len = Math.hypot(dx, dy);
    if (len > 1) [dx, dy] = [dx / len, dy / len];
    place({ ...s, x: dx, y: dy });
  };
  const up = (e: PointerEvent<HTMLDivElement>) => {
    if (stickRef.current?.id === e.pointerId) place(null);
  };

  const hold = (bit: number, on: boolean) => {
    heldRef.current = on ? heldRef.current | bit : heldRef.current & ~bit;
    setHeld(heldRef.current);
    push();
  };
  const button = (bit: number, label: string) => (
    <button
      className={`pad-btn${held & bit ? " pad-btn-held" : ""}`}
      onPointerDown={(e) => {
        e.currentTarget.setPointerCapture(e.pointerId);
        hold(bit, true);
      }}
      onPointerUp={() => hold(bit, false)}
      onPointerCancel={() => hold(bit, false)}
    >
      {label}
    </button>
  );

  const r = typeof window === "undefined" ? 0 : window.innerHeight * 0.15;
  return (
    <section className="pad-stick">
      <div className="pad-zone" onPointerDown={down} onPointerMove={move} onPointerUp={up} onPointerCancel={up}>
        {stick && (
          <>
            <div className="pad-ring" style={{ left: stick.cx, top: stick.cy, width: r * 2, height: r * 2 }} />
            <div className="pad-knob" style={{ left: stick.cx + stick.x * r, top: stick.cy - stick.y * r }} />
          </>
        )}
      </div>
      <div className="pad-buttons">
        {button(PAD.b, "B")}
        {button(PAD.a, "A")}
      </div>
    </section>
  );
}
