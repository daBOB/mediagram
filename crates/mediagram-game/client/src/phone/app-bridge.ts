// The Spieltisch controller apps (Android, iPhone/iPad) show this same page in
// a web view and add `window.mediagramApp`. Through it the page vibrates the
// device and keeps its memory with the app, because localStorage belongs to the
// box's address, and that moves whenever the router hands out a new one.
// In a plain browser there is no bridge and everything works as before.

import type { BoardAct } from "../protocol/BoardAct";
import type { NativeBoardShow } from "./board-native";

export type BuzzKind = "turn" | "accepted" | "wrong" | "won" | "hit" | "bump" | "crash" | "throw" | "miss";

type NativeBridge = {
  vibrate(kind: string): void;
  getMemory(): string;
  setMemory(key: string, value: string | null): void;
  // An app that draws the drawing board natively sets `board`; the page drives it. A value on the
  // iPad and in Zeichenbrett on Android, a method in Zeichenbrett on an old Android web view.
  board?: boolean | (() => boolean);
  // The Zeichenbrett apps set `boardOnly`: the drawing board and never a player.
  boardOnly?: boolean | (() => boolean);
  showBoard?(json: string): void;
  hideBoard?(): void;
  // Spieltisch apps only: the sensors the pads read; see phone/pad/motion.ts.
  motionSupport?(): string;
  startMotion?(json: string): void;
  stopMotion?(): void;
};

// Android Chrome over plain http still vibrates after a tap; iPhones ignore it.
const BROWSER_PATTERN: Record<BuzzKind, number | number[]> = {
  accepted: 30,
  turn: [60, 80, 60],
  wrong: 300,
  won: [80, 60, 80, 60, 250],
  hit: 25,
  bump: 40,
  crash: [120, 60, 120],
  throw: 35,
  miss: [15, 40, 15],
};

export function bridge(): NativeBridge | null {
  return ((globalThis as Record<string, unknown>).mediagramApp as NativeBridge | undefined) ?? null;
}

export function inApp(): boolean {
  return bridge() !== null;
}

const touchPoints = () => globalThis.navigator?.maxTouchPoints ?? 0;

/**
 * Android browsers say "Mobile" on phones only. A large tablet's browser asks for the desktop site by
 * itself and then calls the tablet a Linux computer; one with a touch screen is taken for a tablet.
 */
function androidTablet(userAgent: string, touch: number): boolean {
  return (/Android/i.test(userAgent) && !/Mobile/i.test(userAgent)) || (/X11; Linux/i.test(userAgent) && touch > 1);
}

/** An Android phone or tablet in the browser: the box hands it the Spieltisch app at /spieltisch.apk. */
export function offersAndroidApp(userAgent = globalThis.navigator?.userAgent ?? "", touch = touchPoints()): boolean {
  return !inApp() && (/Android/i.test(userAgent) || androidTablet(userAgent, touch));
}

/** An Android tablet in the browser: the box also hands it Zeichenbrett, the drawing board app, at /zeichenbrett.apk. */
export function offersBoardApp(userAgent = globalThis.navigator?.userAgent ?? "", touch = touchPoints()): boolean {
  return !inApp() && androidTablet(userAgent, touch);
}

function flag(name: "board" | "boardOnly"): boolean {
  const app = bridge();
  const value = app?.[name];
  return typeof value === "function" ? value.call(app) === true : value === true;
}

export function boardCapable(): boolean {
  return flag("board");
}

export function boardOnly(): boolean {
  return flag("boardOnly");
}

export function showBoard(show: NativeBoardShow) {
  bridge()?.showBoard?.(JSON.stringify(show));
}

export function hideBoard() {
  bridge()?.hideBoard?.();
}

/** Installs `globalThis.mediagramBoard = { receive(json) }`, which the app calls with each act; returns the remover. */
export function listenToBoard(onAct: (act: BoardAct) => void): () => void {
  const g = globalThis as Record<string, unknown>;
  const listener = {
    receive(json: string) {
      let act: BoardAct | null;
      try {
        act = JSON.parse(json);
      } catch {
        return;
      }
      if (typeof act?.t === "string") onAct(act);
    },
  };
  g.mediagramBoard = listener;
  return () => {
    if (g.mediagramBoard === listener) delete g.mediagramBoard;
  };
}

export function buzz(kind: BuzzKind) {
  const app = bridge();
  if (app) {
    app.vibrate(kind);
    return;
  }
  try {
    navigator.vibrate?.(BROWSER_PATTERN[kind]);
  } catch {
    // a browser that refuses (no tap yet) just stays still
  }
}

// The bridge's memory, read once per bridge and kept current by `set`.
let readFrom: NativeBridge | null = null;
let appMemory: Record<string, string> = {};

function appStore(app: NativeBridge): Record<string, string> {
  if (readFrom !== app) {
    readFrom = app;
    try {
      appMemory = JSON.parse(app.getMemory()) ?? {};
    } catch {
      appMemory = {};
    }
  }
  return appMemory;
}

export const memory = {
  get(key: string): string | null {
    const app = bridge();
    if (app) return appStore(app)[key] ?? null;
    try {
      return localStorage.getItem(key);
    } catch {
      return null;
    }
  },
  set(key: string, value: string | null) {
    const app = bridge();
    if (app) {
      const store = appStore(app);
      if (value === null) delete store[key];
      else store[key] = value;
      app.setMemory(key, value);
      return;
    }
    try {
      if (value === null) localStorage.removeItem(key);
      else localStorage.setItem(key, value);
    } catch {
      // private mode: the seat is just not remembered
    }
  },
};
