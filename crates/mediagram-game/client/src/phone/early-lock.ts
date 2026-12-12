import { useState } from "react";

/** As on the host: a buzzer pressed before it opens locks for this long, and every refused press starts it again. */
const EARLY_LOCK_MS = 1000;
/** Presses this early count, as on the host (clock-sync error). */
export const EARLY_MS = 150;

/** A buzzer's early lock as the phone shows it: `locked` while "Zu früh!" stands, `refuse()` on a press the
 *  host will refuse, which it locks in step since the press is still sent. */
export function useEarlyLock(now: number) {
  const [until, setUntil] = useState(-Infinity);
  return { locked: now < until, refuse: (at: number) => setUntil(at + EARLY_LOCK_MS) };
}
