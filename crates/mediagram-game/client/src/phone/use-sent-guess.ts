import { useEffect, useRef, useState } from "react";
import { guessLost } from "../ui/price";

/**
 * One number sent once from a keypad. `landed` is what the box says it holds, `view` the box's latest picture of
 * the keypad. The phone shows its own number as sent at once; if a later picture still holds none, the number
 * never arrived (the connection dropped as it left) and it is sent again, so the player's guess is not lost.
 */
export function useSentGuess(landed: number | null, view: unknown, send: (value: number) => void): [number | null, (value: number) => void] {
  const [mine, setMine] = useState<number | null>(null);
  const sentAt = useRef<number | null>(null);
  const out = useRef(send);
  out.current = send;
  useEffect(() => {
    if (mine !== null && guessLost(sentAt.current, landed, Date.now())) {
      sentAt.current = Date.now();
      out.current(mine);
    }
  }, [view, landed, mine]);
  const sendOnce = (value: number) => {
    sentAt.current = Date.now();
    setMine(value);
    send(value);
  };
  return [landed ?? mine, sendOnce];
}
