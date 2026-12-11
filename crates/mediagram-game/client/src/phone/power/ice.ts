// Eiszeit's ice on the answer keys: layers on every key, tapped off one at a time. Eight taps break a layer.
// It remembers where the standing layer was hit and where each broken one gave way, for the cracks and the
// flying pieces; the ice never comes back.

import { ICE_TAPS } from "./power-rules";

/** A tap on the ice: where on the answer area (0..1 across and down) and when. */
export type Hit = { x: number; y: number; at: number };
/** A layer giving way: `layer` counts from the outside, 0 first. */
export type Break = Hit & { layer: number };

export class Ice {
  private remaining: number[];
  private taken: Hit[][];
  private broken: Break[][];

  constructor(
    buttons: number,
    readonly layers: number,
  ) {
    this.remaining = Array(buttons).fill(layers);
    this.taken = Array.from({ length: buttons }, () => []);
    this.broken = Array.from({ length: buttons }, () => []);
  }

  /** A tap on `button`'s ice: "crack" while the layer holds, "break" when it gives way, null on a bare key. */
  tap(button: number, now: number, [x, y]: [number, number]): "crack" | "break" | null {
    if (!(this.remaining[button] > 0)) return null;
    this.taken[button].push({ x, y, at: now });
    if (this.taken[button].length < ICE_TAPS) return "crack";
    this.broken[button].push({ layer: this.layers - this.remaining[button], x, y, at: now });
    this.remaining[button] -= 1;
    this.taken[button] = [];
    return "break";
  }

  /** Layers still on `button`. */
  left(button: number): number {
    return this.remaining[button] ?? 0;
  }

  /** The taps the standing layer of `button` has taken. */
  hits(button: number): Hit[] {
    return this.taken[button] ?? [];
  }

  /** The layers of `button` that broke, first to last. */
  broke(button: number): Break[] {
    return this.broken[button] ?? [];
  }

  /** When `button`'s last layer broke; null while ice is left on it. */
  brokeAt(button: number): number | null {
    const gone = this.broke(button);
    return this.left(button) === 0 && gone.length ? gone[gone.length - 1].at : null;
  }
}
