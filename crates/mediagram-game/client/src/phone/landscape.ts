// The controller is held sideways. An app holds the screen that way itself, with the call the motion pads use.
// A browser cannot be held, so there the page lays itself out sideways whenever its window is upright: a guest
// turns the phone and plays, whatever the phone's rotation lock says.

import { useEffect, useState } from "react";
import type { PhoneScreen } from "../protocol/PhoneScreen";
import { bridge, inApp } from "./app-bridge";

type Point = [number, number];
type Box = { left: number; top: number; right: number; bottom: number; width: number; height: number };

/** A window taller than it is wide: the phone is upright. */
export const isUpright = (w: number, h: number) => h > w;

/** A point of an upright window `w` wide, in the coordinates of the frame the page has turned: the frame's
 *  upper left corner is the window's upper right, and its width runs down the window. */
export const turned = ([x, y]: Point, w: number, _h: number): Point => [y, w - x];

/** Where a touch at (`x`, `y`) falls inside an element, 0..1 across and down in the element's own directions.
 *  `box` is what the window reports for the element; on a turned page that box lies on its side. */
export function fraction(x: number, y: number, box: Box, sideways: boolean): Point {
  if (!sideways) return [(x - box.left) / box.width, (y - box.top) / box.height];
  return [(y - box.top) / box.height, (box.right - x) / box.width];
}

/** Whether the page is turned right now, for a handler that has to read a touch. */
export const isSideways = () => document.documentElement.dataset.sideways === "1";

/** Which way a screen wants the phone held on its own account: the aim and throw pads are held upright like a
 *  remote and lock that themselves, the other pads lock sideways themselves, and every other screen leaves the
 *  holding to the frame. */
export function padHold(screen: PhoneScreen | null): "upright" | "sideways" | "none" {
  if (screen?.kind !== "pad") return "none";
  return screen.pad === "aim" || screen.pad === "throw" ? "upright" : "sideways";
}

/**
 * Keeps the controller sideways while no pad holds the phone itself; `screenKey` changes with every screen, so
 * the hold is taken again after a pad let go of it. True while the page has to lie on its side.
 */
export function useLandscape(pad: "upright" | "sideways" | "none", screenKey: string): boolean {
  const [upright, setUpright] = useState(() => isUpright(window.innerWidth, window.innerHeight));
  useEffect(() => {
    const measure = () => setUpright(isUpright(window.innerWidth, window.innerHeight));
    window.addEventListener("resize", measure);
    return () => window.removeEventListener("resize", measure);
  }, []);
  useEffect(() => {
    if (pad !== "none" || !inApp()) return;
    // rate 0 reads no sensor: it only holds the screen, as the stick pad does
    bridge()?.startMotion?.(JSON.stringify({ orientation: "landscape", rate: 0 }));
    return () => bridge()?.stopMotion?.();
  }, [pad, screenKey]);
  const sideways = upright && pad !== "upright";
  useEffect(() => {
    document.documentElement.dataset.sideways = sideways ? "1" : "";
  }, [sideways]);
  return sideways;
}
