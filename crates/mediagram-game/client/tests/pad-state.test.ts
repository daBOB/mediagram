import { expect, test } from "bun:test";
import { PadState } from "../src/tv/spielwiese/pad-state";
import type { ServerMsg } from "../src/protocol/ServerMsg";

type Pad = Extract<ServerMsg, { t: "pad" }>;
const frame = (o: Partial<Pad> = {}): Pad => ({ t: "pad", player: 1, seq: 1, at: 1000, x: 0.5, y: -0.5, buttons: 1, throw: null, ...o });
const NEUTRAL = { x: 0, y: 0, buttons: 0 };

test("a_stale_player_reads_neutral", () => {
  const s = new PadState();
  s.apply(frame(), 1000);
  expect(s.latest(1, 1500).x).toBe(0.5);
  expect(s.latest(1, 1501)).toEqual({ ...NEUTRAL, at: 0 });
  expect(s.latest(9, 1000)).toEqual({ ...NEUTRAL, at: 0 });
});

test("an_older_seq_is_ignored", () => {
  const s = new PadState();
  s.apply(frame({ seq: 5, x: 1 }), 1000);
  s.apply(frame({ seq: 4, x: -1, at: 1100 }), 1100);
  expect(s.latest(1, 1100).x).toBe(1);
});

test("a_reloaded_phone_is_taken_again", () => {
  const s = new PadState();
  s.apply(frame({ seq: 500, x: 1 }), 1000);
  s.apply(frame({ seq: 0, x: -1, at: 2500 }), 2500);
  expect(s.latest(1, 2500).x).toBe(-1);
});

test("throws_are_taken_once", () => {
  const s = new PadState();
  s.apply(frame({ throw: { strength: 2, angle: 1 } }), 1000);
  expect(s.takeThrows()).toEqual([{ player: 1, at: 1000, throw: { strength: 2, angle: 1 } }]);
  expect(s.takeThrows()).toEqual([]);
});
