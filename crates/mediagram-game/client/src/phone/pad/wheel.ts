import type { MotionSample } from "./motion";

const DEAD_ZONE_DEG = 4;
const FULL_LOCK_DEG = 45;

/**
 * Steering from gravity: −1..1, positive when the phone is turned clockwise as the player sees it.
 * The two rotations hold the phone the other way round, so their atan2 arguments are mirrored
 * to keep the same sign for the same turn.
 */
export function steer(g: MotionSample["g"], rot: 90 | 270): number {
  // Before the first reading the vector is zero; atan2(-0, -0) would read as hard left.
  if (g[0] === 0 && g[1] === 0) return 0;
  const deg = (rot === 90 ? Math.atan2(-g[1], -g[0]) : Math.atan2(g[1], g[0])) * (180 / Math.PI);
  const mag = Math.abs(deg);
  if (mag <= DEAD_ZONE_DEG) return 0;
  const amount = Math.min(1, (mag - DEAD_ZONE_DEG) / (FULL_LOCK_DEG - DEAD_ZONE_DEG));
  return Math.sign(deg) * amount;
}
