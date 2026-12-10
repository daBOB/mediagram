import { useEffect, useRef, type PointerEvent } from "react";
import type { Connection } from "../../net";
import type { PhoneScreen } from "../../protocol/PhoneScreen";
import { DoubleTap } from "./double-tap";
import { freed, type PowerState } from "./power-gate";
import { isSideways, fraction } from "../landscape";
import { Ice } from "./ice";
import { firstCut, iceLayers, ropesFor, strength, type Rect } from "./power-rules";
import { GlLayer } from "./gl-layer";
import { paintFrame } from "./power-frame";
import { buttonRects, loadOf, type Scene } from "./power-scene";
import { WipeMask } from "./wipe-mask";
import "./power-choice.css";

type Choice = Extract<PhoneScreen, { kind: "choice" }>;
type Point = [number, number];

/** How wide a finger wipes, in answer-area units. */
const FINGER = 0.06;

/** The covers as they arrive when the answers open: whole ice, untouched slime, every rope uncut. With ice
 *  on the keys the goo is in the ice, so no slime lies on top. */
function startState(screen: Choice): PowerState {
  const loads = screen.tricks;
  const rects = buttonRects(screen.options.length, loads, screen.opens_at);
  const ropes = loadOf(loads, "verschnuert");
  const [ice, goo] = [loadOf(loads, "eiszeit"), loadOf(loads, "glibber")];
  return {
    rects,
    ropes: ropes ? ropesFor(ropes.count, screen.opens_at, rects) : [],
    cut: new Set(),
    ice: ice ? new Ice(screen.options.length, iceLayers(ice.count)) : null,
    slime: goo && !ice ? new WipeMask(24, 32, strength(goo.count)) : null,
  };
}

const hit = (rects: Rect[], [x, y]: Point) => {
  const i = rects.findIndex((r) => x >= r.x && x <= r.x + r.w && y >= r.y && y <= r.y + r.h);
  return i < 0 ? null : i;
};

/**
 * The answer buttons under power plays, on one canvas. Tapping breaks ice, rubbing wipes slime, a stroke cuts
 * one rope, the finger lights the dark, and only a double tap on a freed button answers. What was wiped and cut lives in
 * refs, so a redraw keeps it; the screen is keyed by the question, so a new question starts afresh.
 */
export function PowerChoice({ screen, conn, picked, onPick }: { screen: Choice; conn: Connection; picked: number | null; onPick: (index: number) => void }) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const state = useRef<PowerState | null>(null);
  state.current ??= startState(screen);
  const taps = useRef(new DoubleTap());
  const light = useRef<Point | null>(null);
  const last = useRef(new Map<number, Point>());
  /** Touches whose stroke has cut its one rope. */
  const spent = useRef(new Set<number>());
  const latest = useRef({ picked, onPick });
  latest.current = { picked, onPick };

  const shown = useRef(screen);
  shown.current = screen;

  // One graphics layer per question, on its own canvas; the visible canvas stays 2D so the flat drawing can
  // always take over.
  useEffect(() => {
    const target = canvas.current;
    if (!target) return;
    const glCanvas = document.createElement("canvas");
    const layer = GlLayer.create(glCanvas);
    const gl = layer && { layer, canvas: glCanvas };
    const flat = document.createElement("canvas");
    let frame = 0;
    const draw = () => {
      frame = requestAnimationFrame(draw);
      const screen = shown.current;
      const dpr = Math.min(window.devicePixelRatio || 1, 2);
      const now = conn.serverNow();
      const s = state.current!;
      const open = now >= screen.opens_at;
      // Before the answers open nothing is on the buttons yet, and the dark does not give their places away.
      const before: PowerState = { ...s, rects: buttonRects(screen.options.length, [], screen.opens_at), ropes: [] };
      const scene: Scene = { options: screen.options, loads: open ? screen.tricks : [], state: open ? s : before, opensAt: screen.opens_at, now, light: light.current, picked: latest.current.picked };
      paintFrame(target, gl, flat, scene, open, Math.round(target.clientWidth * dpr), Math.round(target.clientHeight * dpr));
    };
    frame = requestAnimationFrame(draw);
    return () => {
      cancelAnimationFrame(frame);
      layer?.dispose();
    };
  }, [conn]);

  const at = (e: PointerEvent<HTMLCanvasElement>): Point => {
    return fraction(e.clientX, e.clientY, e.currentTarget.getBoundingClientRect(), isSideways());
  };
  const open = () => conn.serverNow() >= screen.opens_at;

  const onDown = (e: PointerEvent<HTMLCanvasElement>) => {
    if (!open()) return;
    try {
      e.currentTarget.setPointerCapture(e.pointerId);
    } catch {
      // a WebView that refuses capture still wipes; the stroke just ends at the edge
    }
    const p = at(e);
    last.current.set(e.pointerId, p);
    light.current = p;
    taps.current.down(e.pointerId, e.clientX, e.clientY, conn.serverNow());
  };

  const onMove = (e: PointerEvent<HTMLCanvasElement>) => {
    const prev = last.current.get(e.pointerId);
    if (!prev) return;
    const [p, s, now] = [at(e), state.current!, conn.serverNow()];
    s.slime?.rub(prev, p, FINGER, now);
    const rope = spent.current.has(e.pointerId) ? null : firstCut(prev, p, s.ropes, s.cut);
    if (rope !== null) {
      s.cut.add(rope);
      spent.current.add(e.pointerId);
    }
    last.current.set(e.pointerId, p);
    light.current = p;
    taps.current.move(e.pointerId, e.clientX, e.clientY);
  };

  const onUp = (e: PointerEvent<HTMLCanvasElement>) => {
    if (!last.current.delete(e.pointerId)) return;
    const [p, s, now] = [at(e), state.current!, conn.serverNow()];
    spent.current.delete(e.pointerId);
    s.slime?.lift();
    if (last.current.size === 0) light.current = null;
    const on = hit(s.rects, p);
    // a tap on a key with ice left goes to the ice, and is never the first half of a double tap
    if (on !== null && s.ice && s.ice.left(on) > 0 && taps.current.wasTap(e.pointerId, now)) {
      s.ice.tap(on, now, p);
      return taps.current.forget(e.pointerId);
    }
    const button = taps.current.up(e.pointerId, now, on);
    if (button !== null && latest.current.picked === null && freed(button, screen.tricks, s, now)) latest.current.onPick(button);
  };

  return (
    <canvas
      ref={canvas}
      className="power-area"
      aria-label="Deine Antworten unter einem Power-Play: freimachen, dann doppelt tippen"
      onPointerDown={onDown}
      onPointerMove={onMove}
      onPointerUp={onUp}
      onPointerCancel={onUp}
      onContextMenu={(e) => e.preventDefault()}
    />
  );
}
