import type { MotionSample } from "./motion";

/** Radians. Yaw grows to the right, pitch grows upward. */
export type Angles = { yaw: number; pitch: number };
export type AimMap = { yaw0: number; pitch0: number; yawSpan: number; pitchSpan: number };

/** Used only until the player has shown the corners. */
export const DEFAULT_MAP: AimMap = { yaw0: 0, pitch0: 0, yawSpan: 0.5, pitchSpan: 0.28 };

/** Yaw is circular: without wrapping, a screen straddling +-180 degrees would jump across its width. */
export function wrap(d: number): number {
  const w = d - 2 * Math.PI * Math.floor((d + Math.PI) / (2 * Math.PI));
  return w === -Math.PI ? Math.PI : w;
}

/** Where the top edge (device +y) points in the world; roll does not matter. */
export function pointing(q: MotionSample["q"]): Angles {
  const [x, y, z, w] = q;
  // q * (0,1,0) * q^-1, expanded.
  const vx = 2 * (x * y - z * w);
  const vy = 1 - 2 * (x * x + z * z);
  const vz = 2 * (y * z + x * w);
  return { yaw: Math.atan2(vx, vy), pitch: Math.asin(Math.max(-1, Math.min(1, vz))) };
}

export function cornersMap(topLeft: Angles, bottomRight: Angles): AimMap {
  const yawSpan = wrap(bottomRight.yaw - topLeft.yaw);
  return {
    yaw0: wrap(topLeft.yaw + yawSpan / 2),
    pitch0: (topLeft.pitch + bottomRight.pitch) / 2,
    yawSpan,
    pitchSpan: topLeft.pitch - bottomRight.pitch,
  };
}

/** A press at the screen's middle re-centres the map without touching its size. */
export const centred = (map: AimMap, centre: Angles): AimMap => ({ ...map, yaw0: centre.yaw, pitch0: centre.pitch });

const clamp01 = (v: number) => Math.max(0, Math.min(1, v));

export function toScreen(map: AimMap, a: Angles): { x: number; y: number } {
  if (!map.yawSpan || !map.pitchSpan) return { x: 0.5, y: 0.5 };
  return {
    x: clamp01(0.5 + wrap(a.yaw - map.yaw0) / map.yawSpan),
    y: clamp01(0.5 - (a.pitch - map.pitch0) / map.pitchSpan),
  };
}
