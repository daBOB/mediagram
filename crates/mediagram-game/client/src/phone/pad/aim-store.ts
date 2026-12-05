import type { AimMap, Angles } from "./aim-map";

const KEY = "spielwiese.aim.corners";

/** Corners outlive a reload (sessionStorage) but not closing the app. */
export function loadCorners(): [Angles, Angles] | null {
  try {
    const c = JSON.parse(sessionStorage.getItem(KEY) ?? "null");
    const ok = (a: any) => !!a && Number.isFinite(a.yaw) && Number.isFinite(a.pitch);
    return Array.isArray(c) && c.length === 2 && ok(c[0]) && ok(c[1]) ? [c[0], c[1]] : null;
  } catch {
    return null;
  }
}

export function saveCorners(c: [Angles, Angles] | null): void {
  try {
    if (c) sessionStorage.setItem(KEY, JSON.stringify(c));
    else sessionStorage.removeItem(KEY);
  } catch {
    // storage blocked: the player just shows the corners again next time
  }
}

// A wait screen between calibration and play unmounts the pad, so the map lives with the page.
let remembered: AimMap | null = null;
export const rememberMap = (map: AimMap): void => void (remembered = map);
export const currentMap = (): AimMap | null => remembered;
