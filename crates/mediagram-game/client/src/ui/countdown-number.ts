/** The number a countdown to `startsAt` shows at `now` (both server time, ms): whole seconds left, never below 1. */
export function countdownNumber(startsAt: number, now: number): number {
  return Math.max(1, Math.ceil((startsAt - now) / 1000));
}
