// funstation's iPhone service, as the Spieltisch app relays it to the TV page
// (`window.SpieltischIphone`, android/spieltisch IphoneSetupLink). On the TV box or
// in a browser there is no bridge: no status, no settings row, no lobby line.
import { useEffect, useRef, useState } from "react";

export type Step = "todo" | "working" | "done";
export type IphoneDevice = { name: string; days_left: number; plug_in: boolean };
export type IphoneGuide = { name: string | null; steps: Step[]; error: string | null };
export type IphoneStatus = {
  version: 1;
  at: number;
  signed_in: boolean;
  /** A phone funstation has never installed on is on the cable: the lobby asks to set it up. */
  new_device: boolean;
  /** One of the new ones is an iPad: the lobby offers to install Zeichenbrett, the drawing board app. */
  new_ipad: boolean;
  guide: IphoneGuide | null;
  devices: IphoneDevice[];
  problem: string | null;
};

type Bridge = { status(): string; guide(open: boolean): void };
declare global {
  interface Window {
    SpieltischIphone?: Bridge;
  }
}

/**
 * Seven minutes of silence means the service is gone. It resends every 30 s, but says nothing
 * while xtool installs (up to 5 minutes), and a guide that went blank mid-install would look broken.
 */
export const STALE_S = 420;

const STEPS: readonly string[] = ["todo", "working", "done"];
const textOrNull = (v: unknown) => v === null || typeof v === "string";
const isRecord = (v: unknown): v is Record<string, unknown> => !!v && typeof v === "object" && !Array.isArray(v);

function guideOf(v: unknown): IphoneGuide | null | undefined {
  if (v === null) return null;
  if (!isRecord(v) || !textOrNull(v.name) || !textOrNull(v.error)) return undefined;
  const steps = v.steps;
  if (!Array.isArray(steps) || steps.length !== 4 || !steps.every((s) => STEPS.includes(s))) return undefined;
  return { name: v.name as string | null, steps: steps as Step[], error: v.error as string | null };
}

const deviceOk = (d: unknown) =>
  isRecord(d) && typeof d.name === "string" && Number.isInteger(d.days_left) && typeof d.plug_in === "boolean";

/** The status if every field has the shape the service sends, else null: the app relays it unchecked. */
export function sanitize(raw: unknown): IphoneStatus | null {
  if (!isRecord(raw) || raw.version !== 1 || typeof raw.at !== "number" || typeof raw.signed_in !== "boolean") return null;
  const guide = guideOf(raw.guide);
  if (guide === undefined || !textOrNull(raw.problem) || !Array.isArray(raw.devices) || !raw.devices.every(deviceOk)) return null;
  // a service from before the lobby asked has no such field: no new phone
  if (raw.new_device !== undefined && typeof raw.new_device !== "boolean") return null;
  if (raw.new_ipad !== undefined && typeof raw.new_ipad !== "boolean") return null;
  const devices = (raw.devices as IphoneDevice[]).map(({ name, days_left, plug_in }) => ({ name, days_left, plug_in }));
  const new_device = raw.new_device === true;
  const new_ipad = new_device && raw.new_ipad === true;
  const problem = raw.problem as string | null;
  return { version: 1, at: raw.at, signed_in: raw.signed_in, new_device, new_ipad, guide, devices, problem };
}

const bridge = (): Bridge | undefined => (globalThis as { window?: Window }).window?.SpieltischIphone;

/** The service's last word if it is recent; null with no bridge, no word yet, or a stale one. */
export function readIphoneStatus(nowMs: number): IphoneStatus | null {
  try {
    const s = sanitize(JSON.parse(bridge()?.status() ?? ""));
    return s && nowMs / 1000 - s.at <= STALE_S ? s : null;
  } catch {
    return null; // "" before the first word, or a broken one
  }
}

/** Tells the service the guide opened or closed: only an open guide may install on a new phone. */
export function setGuideOpen(open: boolean) {
  try {
    bridge()?.guide(open);
  } catch {
    // the app is going away: its heartbeat stops too, which closes the guide on the host
  }
}

/** Polls the bridge (a local call, never a wait); re-renders only when something but the time changed. */
export function useIphoneStatus(pollMs = 2000): IphoneStatus | null {
  const [status, setStatus] = useState(() => readIphoneStatus(Date.now()));
  const key = useRef(status ? JSON.stringify({ ...status, at: 0 }) : "");
  useEffect(() => {
    const id = setInterval(() => {
      const s = readIphoneStatus(Date.now());
      const k = s ? JSON.stringify({ ...s, at: 0 }) : "";
      if (k !== key.current) {
        key.current = k;
        setStatus(s);
      }
    }, pollMs);
    return () => clearInterval(id);
  }, [pollMs]);
  return status;
}

/** The lobby asks while a new phone is on the cable, until Zurück (or a closed guide) for this plug-in. */
export const asksForNewIphone = (status: IphoneStatus | null, dismissed: boolean) => !!status?.new_device && !dismissed;

export function deviceLine(d: IphoneDevice): string {
  if (d.days_left <= 0) return "abgelaufen · einstecken";
  const days = `noch ${d.days_left} ${d.days_left === 1 ? "Tag" : "Tage"}`;
  return d.plug_in ? `${days} · einstecken` : days;
}
