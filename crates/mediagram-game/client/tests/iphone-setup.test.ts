// Run with `bun test` in crates/mediagram-game/client.
import { afterEach, expect, test } from "bun:test";
import { asksForNewIphone, deviceLine, readIphoneStatus, sanitize, setGuideOpen } from "../src/tv/settings/iphone-setup";

const AT = 1000;
const status = (patch: Record<string, unknown> = {}) => ({
  version: 1,
  at: AT,
  signed_in: true,
  new_device: false,
  new_ipad: false,
  guide: { name: "Annas iPhone", steps: ["done", "working", "todo", "todo"], error: null },
  devices: [{ name: "Annas iPhone", days_left: 5, plug_in: false }],
  problem: null,
  ...patch,
});

/** The Spieltisch app's bridge, as the TV page sees it on funstation. */
function bridge(json: string) {
  const opened: boolean[] = [];
  (globalThis as { window?: unknown }).window = { SpieltischIphone: { status: () => json, guide: (o: boolean) => opened.push(o) } };
  return opened;
}

afterEach(() => {
  delete (globalThis as { window?: unknown }).window;
});

test("a whole status is kept", () => {
  expect(sanitize(status())).toEqual(status() as never);
  expect(sanitize(status({ guide: null }))?.guide).toBeNull();
});

test("sanitize drops bad shapes", () => {
  expect(sanitize(null)).toBeNull();
  expect(sanitize("{}")).toBeNull();
  expect(sanitize(status({ version: 2 }))).toBeNull();
  expect(sanitize(status({ at: "1000" }))).toBeNull();
  expect(sanitize(status({ guide: { name: null, steps: ["done", "todo", "todo"], error: null } }))).toBeNull();
  expect(sanitize(status({ guide: { name: null, steps: ["done", "todo", "todo", "maybe"], error: null } }))).toBeNull();
  expect(sanitize(status({ guide: { name: 7, steps: ["done", "todo", "todo", "todo"], error: null } }))).toBeNull();
  expect(sanitize(status({ devices: [{ name: "Annas iPhone", days_left: "5", plug_in: false }] }))).toBeNull();
  expect(sanitize(status({ problem: 3 }))).toBeNull();
});

test("new_device is read, and an older service without it means no new phone", () => {
  expect(sanitize(status({ new_device: true }))?.new_device).toBe(true);
  const { new_device: _, ...older } = status();
  expect(sanitize(older)?.new_device).toBe(false);
  expect(sanitize(status({ new_device: "yes" }))).toBeNull();
});

test("new_ipad is read only beside a new device, and an older service without it means an iPhone", () => {
  expect(sanitize(status({ new_device: true, new_ipad: true }))?.new_ipad).toBe(true);
  expect(sanitize(status({ new_device: false, new_ipad: true }))?.new_ipad).toBe(false);
  expect(sanitize(status({ new_device: true }))?.new_ipad).toBe(false);
  expect(sanitize(status({ new_ipad: 1 }))).toBeNull();
});

test("the TV asks once per plug-in", () => {
  const plugged = sanitize(status({ new_device: true }));
  expect(asksForNewIphone(plugged, false)).toBe(true);
  expect(asksForNewIphone(plugged, true)).toBe(false); // Zurück, or the guide was closed
  expect(asksForNewIphone(sanitize(status()), false)).toBe(false);
  expect(asksForNewIphone(null, false)).toBe(false);
});

test("stale status reads as none", () => {
  bridge(JSON.stringify(status()));
  expect(readIphoneStatus(AT * 1000 + 421_000)).toBeNull();
});

test("a status sent just before a long install still counts", () => {
  // the service cannot speak while xtool runs (up to 5 minutes) after its last send (up to 30 s before)
  bridge(JSON.stringify(status()));
  expect(readIphoneStatus(AT * 1000 + 330_000)?.devices[0].name).toBe("Annas iPhone");
  expect(readIphoneStatus(AT * 1000 + 419_000)?.devices[0].name).toBe("Annas iPhone");
});

test("no bridge reads as none", () => {
  expect(readIphoneStatus(AT * 1000)).toBeNull();
  bridge("");
  expect(readIphoneStatus(AT * 1000)).toBeNull();
  bridge("{broken");
  expect(readIphoneStatus(AT * 1000)).toBeNull();
});

test("the guide says when it opens and closes", () => {
  const opened = bridge("");
  setGuideOpen(true);
  setGuideOpen(false);
  expect(opened).toEqual([true, false]);
  delete (globalThis as { window?: unknown }).window;
  setGuideOpen(true); // no bridge: nothing to tell, nothing breaks
});

test("deviceLine", () => {
  expect(deviceLine({ name: "A", days_left: 5, plug_in: false })).toBe("noch 5 Tage");
  expect(deviceLine({ name: "A", days_left: 2, plug_in: true })).toBe("noch 2 Tage · einstecken");
  expect(deviceLine({ name: "A", days_left: 1, plug_in: true })).toBe("noch 1 Tag · einstecken");
  expect(deviceLine({ name: "A", days_left: 0, plug_in: true })).toBe("abgelaufen · einstecken");
});
