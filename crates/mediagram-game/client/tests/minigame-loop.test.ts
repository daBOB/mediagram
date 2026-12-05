import { expect, test } from "bun:test";
import type { ClientMsg } from "../src/protocol/ClientMsg";
import type { MinigameRules, MinigameView, RumbleOut } from "../src/tv/spielwiese/minigame";
import { MinigameLoop } from "../src/tv/spielwiese/minigame-loop";
import { PadState } from "../src/tv/spielwiese/pad-state";

function setup(endsAt = 10_000, rumbles: RumbleOut[] = []) {
  const stats = { steps: 0, draws: [] as number[] };
  const rules: MinigameRules = {
    step: () => {
      stats.steps++;
      return stats.steps === 1 ? rumbles : [];
    },
    places: () => [[2], [0, 1]],
  };
  const view: MinigameView = {
    mount: async () => {},
    draw: (_r, a) => void stats.draws.push(a),
    dispose: () => {},
  };
  const sent: ClientMsg[] = [];
  const loop = new MinigameLoop(rules, view, new PadState(), (m) => sent.push(m), 4, endsAt);
  return { loop, stats, sent };
}

test("steps_at_a_fixed_rate", () => {
  const { loop, stats } = setup();
  loop.frame(0);
  loop.frame(50);
  expect(stats.steps).toBe(3);
  expect(stats.draws.at(-1)).toBeCloseTo(0.0 + (0.05 - 3 / 60) * 60, 5);
});

test("never_more_than_five_steps_a_frame", () => {
  const { loop, stats } = setup();
  loop.frame(0);
  loop.frame(5_000);
  expect(stats.steps).toBe(5);
});

test("reports_the_result_once_at_the_end", () => {
  const { loop, sent } = setup(1000);
  loop.frame(0);
  loop.frame(999);
  expect(sent).toEqual([]);
  loop.frame(1000);
  loop.frame(1100);
  expect(sent).toEqual([{ t: "action", action: { t: "minigame_result", round: 4, order: [[2], [0, 1]] } }]);
});

test("forwards_rumbles", () => {
  const { loop, sent } = setup(10_000, [{ player: 1, kind: "hit" }]);
  loop.frame(0);
  loop.frame(20);
  expect(sent).toEqual([{ t: "action", action: { t: "rumble", player: 1, kind: "hit" } }]);
});
