// Run with `bun test power-lifted` in crates/mediagram-game/client.
import { expect, test } from "bun:test";
import { DoubleTap } from "../src/phone/power/double-tap";
import { Ice } from "../src/phone/power/ice";
import { lifted } from "../src/phone/power/lifted";
import { ICE_REST_MS, ICE_TAPS } from "../src/phone/power/power-rules";

/** Taps key 0 every `every` ms through one layer of ice and on; how long after the break the answer was asked for. */
function mash(every: number): number {
  const [taps, ice] = [new DoubleTap(), new Ice(1, 1)];
  for (let n = 1; n <= 40; n++) {
    const [down, up] = [n * every, n * every + 50];
    taps.down(n, 100, 100, down);
    if (typeof lifted(taps, ice, n, 0, up, [0.2, 0.2]) === "number") return up - ice.brokeAt(0)!;
  }
  throw new Error("never answered");
}

test("a tap on ice goes to the ice and tells whether the layer broke", () => {
  const [taps, ice] = [new DoubleTap(), new Ice(1, 1)];
  const did: unknown[] = [];
  for (let n = 1; n <= ICE_TAPS; n++) {
    taps.down(n, 100, 100, n * 200);
    did.push(lifted(taps, ice, n, 0, n * 200 + 50, [0.2, 0.2]));
  }
  expect(did).toEqual([...Array(ICE_TAPS - 1).fill("crack"), "break"]);
});

test("tapping on through the last layer answers only with two taps made after the rest", () => {
  // both halves of the answering double tap fall after the rest, so it comes no sooner than one more tap after it
  for (const every of [120, 150, 200, 250, 300]) expect(mash(every)).toBeGreaterThanOrEqual(ICE_REST_MS + every);
});

test("without ice two taps answer", () => {
  const taps = new DoubleTap();
  taps.down(1, 100, 100, 0);
  expect(lifted(taps, null, 1, 2, 50, [0.7, 0.2])).toBeNull();
  taps.down(2, 100, 100, 150);
  expect(lifted(taps, null, 2, 2, 200, [0.7, 0.2])).toBe(2);
});
