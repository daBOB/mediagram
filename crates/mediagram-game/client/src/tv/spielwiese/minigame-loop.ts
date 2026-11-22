import type { ClientMsg } from "../../protocol/ClientMsg";
import type { MinigameRules, MinigameView } from "./minigame";
import type { PadState } from "./pad-state";

const DT = 1 / 60;
/** A stalled tab must not replay seconds of game in one frame. */
const MAX_STEPS = 5;

/** Drives a minigame at a fixed rate and reports its places once the round is over. */
export class MinigameLoop {
  private acc = 0;
  private last: number | null = null;
  private reported = false;

  constructor(
    private rules: MinigameRules,
    private view: MinigameView,
    private pads: PadState,
    private send: (m: ClientMsg) => void,
    private round: number,
    private endsAt: number,
  ) {}

  frame(serverNow: number) {
    this.acc += this.last === null ? 0 : (serverNow - this.last) / 1000;
    this.last = serverNow;
    for (let i = 0; i < MAX_STEPS && this.acc >= DT; i++) {
      this.acc -= DT;
      for (const r of this.rules.step(DT, this.pads, serverNow)) {
        this.send({ t: "action", action: { t: "rumble", player: r.player, kind: r.kind } });
      }
    }
    // Past the cap the lag is dropped, not queued.
    if (this.acc >= DT) this.acc = 0;
    this.view.draw(this.rules, this.acc / DT);
    // The host ignores a result that arrives before the end.
    if (!this.reported && serverNow >= this.endsAt) {
      this.reported = true;
      this.send({ t: "action", action: { t: "minigame_result", round: this.round, order: this.rules.places() } });
    }
  }
}
