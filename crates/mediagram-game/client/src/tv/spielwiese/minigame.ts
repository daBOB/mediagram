import type { RumbleKind } from "../../protocol/RumbleKind";
import type { PadState } from "./pad-state";

/** Player ids, best first; players who tied share a group. */
export type Places = number[][];

export type RumbleOut = { player: number; kind: RumbleKind };

/** What a minigame's look is mounted into; the scene itself is owned by the stage. */
export type MeadowStage = { readonly canvas: HTMLCanvasElement };

/** The game itself: pure, steppable, tested without a renderer. */
export interface MinigameRules {
  /** `now` is host time, the clock the phones' frames are stamped with. */
  step(dt: number, pads: PadState, now: number): RumbleOut[];
  places(): Places;
}

export interface MinigameView {
  mount(stage: MeadowStage): Promise<void>;
  /** `alpha` is how far the next step is along, 0..1, for smooth drawing. */
  draw(rules: MinigameRules, alpha: number): void;
  dispose(): void;
}
