import { useEffect, useRef, type CSSProperties, type PointerEvent } from "react";
import type { Connection } from "../../net";
import type { PhoneScreen } from "../../protocol/PhoneScreen";
import { ANSWER_MARKS } from "../../ui/answers";
import { buzz } from "../app-bridge";
import { keyText } from "../key-grid";
import { fraction, isSideways } from "../landscape";
import { DoubleTap } from "./double-tap";
import { Ice } from "./ice";
import { dropSheets, type KeyFace } from "./ice-sheets";
import { lifted } from "./lifted";
import { paint } from "./paint";
import { freed, type PowerState } from "./power-gate";
import { firstCut, iceLayers, ropesFor, slimeBackMs, strength, type Rect } from "./power-rules";
import { buttonRects, loadOf } from "./power-scene";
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
    cutAt: new Map(),
    ice: ice ? new Ice(screen.options.length, iceLayers(ice.count)) : null,
    slime: goo && !ice ? new WipeMask(24, 32, strength(goo.count)) : null,
  };
}

const hit = (rects: Rect[], [x, y]: Point) => {
  const i = rects.findIndex((r) => x >= r.x && x <= r.x + r.w && y >= r.y && y <= r.y + r.h);
  return i < 0 ? null : i;
};
const place = (r: Rect): CSSProperties => ({ left: `${r.x * 100}%`, top: `${r.y * 100}%`, width: `${r.w * 100}%`, height: `${r.h * 100}%` });

/**
 * The answer keys under power plays: the keys where they sit, and over them one canvas that draws what lies on
 * them and takes every touch. Tapping breaks ice, rubbing wipes slime, a stroke cuts one rope, the finger
 * lights the dark, and only a double tap on a freed key answers. What was done lives in refs, so a redraw
 * keeps it; the screen is keyed by the question, so a new question starts afresh.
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
  /** How the page draws the keys right now, read once per look, for seeing them through ice. */
  const faces = useRef<{ of: string; list: KeyFace[] } | null>(null);
  const latest = useRef({ picked, onPick, screen });
  latest.current = { picked, onPick, screen };

  useEffect(() => {
    const target = canvas.current;
    if (!target) return;
    let frame = 0;
    const draw = () => {
      frame = requestAnimationFrame(draw);
      const ctx = target.getContext("2d");
      if (!ctx) return;
      const dpr = Math.min(window.devicePixelRatio || 1, 2);
      const [w, h] = [target.clientWidth, target.clientHeight];
      const [pw, ph] = [Math.round(w * dpr), Math.round(h * dpr)];
      if (target.width !== pw || target.height !== ph) [target.width, target.height] = [pw, ph];
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      const [s, now, shown] = [state.current!, conn.serverNow(), latest.current.screen];
      // slime flows back here, so what is drawn is what the double tap is judged on
      const goo = loadOf(shown.tricks, "glibber");
      if (goo) s.slime?.refill(now, slimeBackMs(goo.count));
      const rects = s.rects.map((r) => ({ x: r.x * w, y: r.y * h, w: r.w * w, h: r.h * h }));
      const at = light.current;
      const box = target.parentElement;
      const look = `${box?.className}:${pw}x${ph}:${latest.current.picked}`;
      if (s.ice && box && faces.current?.of !== look) {
        const list = [...box.querySelectorAll<HTMLElement>(".key")].map((el): KeyFace => {
          const [key, label] = [getComputedStyle(el), getComputedStyle(el.querySelector(".key-label") ?? el)];
          const text = (part: string) => el.querySelector(part)?.textContent ?? "";
          return { label: text(".key-label"), mark: text(".key-mark"), fill: key.backgroundColor, ink: key.color, font: `${label.fontWeight} ${label.fontSize} ${label.fontFamily}` };
        });
        faces.current = { of: look, list };
      }
      paint(ctx, { w, h, dpr, rects, now, opensAt: shown.opens_at, loads: shown.tricks, state: s, light: at && [at[0] * w, at[1] * h], faces: faces.current?.list });
    };
    frame = requestAnimationFrame(draw);
    return () => {
      cancelAnimationFrame(frame);
      dropSheets();
    };
  }, [conn]);

  const at = (e: PointerEvent<HTMLCanvasElement>): Point => fraction(e.clientX, e.clientY, e.currentTarget.getBoundingClientRect(), isSideways());
  const open = conn.serverNow() >= screen.opens_at;

  const onDown = (e: PointerEvent<HTMLCanvasElement>) => {
    if (conn.serverNow() < screen.opens_at) return;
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
      const { a, b } = s.ropes[rope];
      const [dx, dy] = [b[0] - a[0], b[1] - a[1]];
      s.cut.add(rope);
      s.cutAt.set(rope, { at: now, u: Math.min(1, Math.max(0, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy))) });
      spent.current.add(e.pointerId);
      buzz("bump");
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
    const did = lifted(taps.current, s.ice, e.pointerId, hit(s.rects, p), now, p);
    // the hand feels each tap on ice land, and the layer give way
    if (did === "crack" || did === "break") return buzz(did === "break" ? "bump" : "hit");
    if (did !== null && latest.current.picked === null && freed(did, screen.tricks, s, now)) latest.current.onPick(did);
  };

  /** A touch the system took away (a swipe from the edge, a call) is no tap: it breaks no ice and answers nothing. */
  const onCancel = (e: PointerEvent<HTMLCanvasElement>) => {
    if (!last.current.delete(e.pointerId)) return;
    spent.current.delete(e.pointerId);
    state.current?.slime?.lift();
    if (last.current.size === 0) light.current = null;
    taps.current.forget(e.pointerId);
  };

  // Before the answers open the keys sit as on the TV, and the dark does not give their places away.
  const rects = open ? state.current.rects : buttonRects(screen.options.length, [], screen.opens_at);
  const small = open && !!loadOf(screen.tricks, "lichtkegel");
  return (
    <div className={`keys keys-power${open ? " keys-open" : ""}`}>
      {screen.options.map((o, i) => (
        <div key={i} className={`key key-${o.color} key-text-${keyText(o.label, small ? 8 : 4)}${picked === i ? " key-picked" : ""}${picked !== null && picked !== i ? " key-dim" : ""}`} style={place(rects[i])} aria-hidden="true">
          <span className="key-mark">{ANSWER_MARKS[o.color]}</span>
          <span className="key-label">{o.label}</span>
        </div>
      ))}
      <canvas
        ref={canvas}
        className="power-layer"
        aria-label={`Deine Antworten unter einem Power-Play: ${screen.options.map((o) => o.label).join(", ")}. Freimachen, dann doppelt tippen`}
        onPointerDown={onDown}
        onPointerMove={onMove}
        onPointerUp={onUp}
        onPointerCancel={onCancel}
        onContextMenu={(e) => e.preventDefault()}
      />
    </div>
  );
}
