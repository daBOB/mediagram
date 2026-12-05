import { useEffect, useRef } from "react";
import { bridge } from "../app-bridge";

/** One reading in the shared device frame: x right, y out of the top edge, z out of the screen. */
export type MotionSample = {
  t: number; // ms
  rot: 0 | 90 | 270; // locked screen rotation
  q: [number, number, number, number]; // device to world, z up
  g: [number, number, number]; // where gravity points, m/s2
  a: [number, number, number]; // own acceleration, gravity removed, m/s2
  r: [number, number, number]; // rotation rate, rad/s
};

/** null: no app bridge, or an app that predates motion. */
export function motionSupport(): "ok" | "no_gyro" | null {
  const s = bridge()?.motionSupport?.();
  return s === "ok" || s === "no_gyro" ? s : null;
}

const vec = (v: unknown, n: number) => Array.isArray(v) && v.length === n && v.every((x) => Number.isFinite(x));

function isSample(x: any): x is MotionSample {
  return !!x && Number.isFinite(x.t) && (x.rot === 0 || x.rot === 90 || x.rot === 270) &&
    vec(x.q, 4) && vec(x.g, 3) && vec(x.a, 3) && vec(x.r, 3);
}

/** The app's `{"s":[...]}` batch; anything malformed yields no samples. */
export function parseBatch(json: string): MotionSample[] {
  try {
    const s = JSON.parse(json)?.s;
    return Array.isArray(s) ? s.filter(isSample) : [];
  } catch {
    return [];
  }
}

/**
 * Streams the phone's motion to `onSamples` while the page is visible. The app stops motion on
 * background, so the page starts it again when it comes back.
 */
export function useMotion(
  orientation: "landscape" | "portrait",
  rate: 0 | 60 | 100,
  onSamples: (s: MotionSample[]) => void,
): void {
  const cb = useRef(onSamples);
  cb.current = onSamples;
  useEffect(() => {
    const g = globalThis as Record<string, unknown>;
    const listener = {
      receive(json: string) {
        const s = parseBatch(json);
        if (s.length) cb.current(s);
      },
    };
    g.mediagramMotion = listener;
    const start = () => bridge()?.startMotion?.(JSON.stringify({ orientation, rate }));
    const stop = () => bridge()?.stopMotion?.();
    const onVisibility = () => (document.hidden ? stop() : start());
    document.addEventListener("visibilitychange", onVisibility);
    if (!document.hidden) start();
    return () => {
      document.removeEventListener("visibilitychange", onVisibility);
      stop();
      if (g.mediagramMotion === listener) delete g.mediagramMotion;
    };
  }, [orientation, rate]);
}
