import { useEffect } from "react";
import type { PadSender } from "./pad-sender";

/** Every animation frame lets the sender flush a held-back change or send its keepalive. */
export function usePadTick(sender: PadSender): void {
  useEffect(() => {
    let raf = requestAnimationFrame(function loop() {
      sender.tick();
      raf = requestAnimationFrame(loop);
    });
    return () => cancelAnimationFrame(raf);
  }, [sender]);
}
