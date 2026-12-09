import { useEffect, useRef, type PointerEvent } from "react";
import type { Connection } from "../../net";
import type { PhoneScreen } from "../../protocol/PhoneScreen";
import { DoubleTap } from "./double-tap";
import { freed, type PowerState } from "./power-gate";
import { cutsBy, ropesFor, strength, type Rect } from "./power-rules";
import { GlLayer } from "./gl-layer";
import { paintFrame } from "./power-frame";
import { buttonRects, loadOf, type Scene } from "./power-scene";
import { WipeMask } from "./wipe-mask";
import "./power-choice.css";

type Choice = Extract<PhoneScreen, { kind: "choice" }>;
type Point = [number, number];

/** How wide a finger wipes, in answer-area units. */
const FINGER = 0.06;

/** The covers as they arrive when the answers open: untouched frost and slime, every rope whole. */
function startState(screen: Choice): PowerState {
  const loads = screen.tricks;
  const rects = buttonRects(screen.options.length, loads, screen.opens_at);
  const ropes = loadOf(loads, "verschnuert");
  const mask = (l: { count: number } | undefined) => (l ? new WipeMask(24, 32, strength(l.count)) : null);
  return {
    rects,
    ropes: ropes ? ropesFor(ropes.count, screen.opens_at, rects) : [],
    cut: new Set(),
    frost: mask(loadOf(loads, "eiszeit")),
    slime: mask(loadOf(loads, "glibber")),
  };
}

const hit = (rects: Rect[], [x, y]: Point) => {
  const i = rects.findIndex((r) => x >= r.x && x <= r.x + r.w && y >= r.y && y <= r.y + r.h);
  return i < 0 ? null : i;
};

/**
 * The answer buttons under power plays, on one canvas. Rubbing wipes frost and slime, a swipe cuts ropes, the
 * finger lights the dark, and only a double tap on a freed button answers. What was wiped and cut lives in
 * refs, so a redraw keeps it; the screen is keyed by the question, so a new question starts afresh.
 */
export function PowerChoice({ screen, conn, picked, onPick }: { screen: Choice; conn: Connection; picked: number | null; onPick: (index: number) => void }) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const state = useRef<PowerState | null>(null);
  state.current ??= startState(screen);
  const taps = useRef(new DoubleTap());
  const light = useRef<Point | null>(null);
  const last = useRef(new Map<number, Point>());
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
    const r = e.currentTarget.getBoundingClientRect();
    return [(e.clientX - r.left) / r.width, (e.clientY - r.top) / r.height];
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
    s.frost?.rub(prev, p, FINGER, now);
    s.slime?.rub(prev, p, FINGER, now);
    cutsBy(prev, p, s.ropes).forEach((i) => s.cut.add(i));
    last.current.set(e.pointerId, p);
    light.current = p;
    taps.current.move(e.pointerId, e.clientX, e.clientY);
  };

  const onUp = (e: PointerEvent<HTMLCanvasElement>) => {
    if (!last.current.delete(e.pointerId)) return;
    const [p, s, now] = [at(e), state.current!, conn.serverNow()];
    s.frost?.lift();
    s.slime?.lift();
    if (last.current.size === 0) light.current = null;
    const button = taps.current.up(e.pointerId, now, hit(s.rects, p));
    if (button !== null && latest.current.picked === null && freed(button, screen.tricks, s, now)) latest.current.onPick(button);
  };

  return (
    <canvas
      ref={canvas}
      className="power-area"
      aria-label="Deine Antworten unter einem Power-Play: freiwischen, dann doppelt tippen"
      onPointerDown={onDown}
      onPointerMove={onMove}
      onPointerUp={onUp}
      onPointerCancel={onUp}
      onContextMenu={(e) => e.preventDefault()}
    />
  );
}
