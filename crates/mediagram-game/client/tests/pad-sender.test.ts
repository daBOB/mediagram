import { expect, test } from "bun:test";
import type { ClientMsg } from "../src/protocol/ClientMsg";
import { PadSender } from "../src/phone/pad/pad-sender";

function rig() {
  let t = 0;
  const sent: ClientMsg[] = [];
  const s = new PadSender((m) => sent.push(m), () => t, () => 1000 + t);
  return { s, sent, at: (ms: number) => void (t = ms) };
}

test("sends_on_change_only", () => {
  const { s, sent, at } = rig();
  s.set(0.5, 0, 0);
  at(100);
  s.set(0.5, 0, 0);
  expect(sent.length).toBe(1);
});

test("never_more_than_sixty_a_second", () => {
  const { s, sent, at } = rig();
  for (let i = 0; i < 10; i++) {
    at(i);
    s.set(i / 10, 0, 0);
  }
  expect(sent.length).toBe(1);
  at(15);
  s.tick();
  expect(sent.length).toBe(1);
  at(17);
  s.tick();
  expect(sent.length).toBe(2);
  expect(sent[1]).toMatchObject({ t: "pad", x: 0.9 });
});

test("keepalive_after_250_ms", () => {
  const { s, sent, at } = rig();
  s.set(1, 0, 2);
  at(249);
  s.tick();
  expect(sent.length).toBe(1);
  at(251);
  s.tick();
  expect(sent.length).toBe(2);
  expect(sent[1]).toMatchObject({ x: 1, y: 0, buttons: 2 });
});

test("seq_counts_every_frame", () => {
  const { s, sent, at } = rig();
  s.set(1, 0, 0);
  at(300);
  s.tick();
  at(600);
  s.tick();
  expect(sent.map((m) => (m as { seq: number }).seq)).toEqual([0, 1, 2]);
});

test("a_throw_goes_out_at_once_with_the_current_stick", () => {
  const { s, sent, at } = rig();
  s.set(0.3, -0.4, 1);
  at(1);
  s.throwNow({ strength: 0.8, angle: 1.2 });
  expect(sent.length).toBe(2);
  expect(sent[1]).toMatchObject({ x: 0.3, y: -0.4, buttons: 1, throw: { strength: 0.8, angle: 1.2 }, at: 1001 });
});
