// Under a power play an answer locks only on a double tap: two short, still taps on one button. A rub, a cut or a
// long press is never a tap, so the end of a stroke on a button cannot count as the first one.

import { DOUBLE_MS, TAP_MS, TAP_PX } from "./power-rules";

type Touch = { x: number; y: number; t: number; moved: boolean };

export class DoubleTap {
  private touches = new Map<number, Touch>();
  private pending: { button: number; t: number } | null = null;

  down(id: number, x: number, y: number, t: number): void {
    this.touches.set(id, { x, y, t, moved: false });
  }

  move(id: number, x: number, y: number): void {
    const touch = this.touches.get(id);
    if (touch && Math.hypot(x - touch.x, y - touch.y) > TAP_PX) touch.moved = true;
  }

  /** Whether touch `id`, lifting at `t`, was a tap: short and still. */
  wasTap(id: number, t: number): boolean {
    const touch = this.touches.get(id);
    return !!touch && !touch.moved && t - touch.t <= TAP_MS;
  }

  /** Drops touch `id` and any first tap waiting for its second: the tap went to something else (the ice). */
  forget(id: number): void {
    this.touches.delete(id);
    this.pending = null;
  }

  /** The finger lifted over `button` (or none); returns the button when this completes a double tap. */
  up(id: number, t: number, button: number | null): number | null {
    const touch = this.touches.get(id);
    this.touches.delete(id);
    if (!touch || touch.moved || t - touch.t > TAP_MS) return null;
    const first = this.pending;
    if (button !== null && first && first.button === button && t - first.t <= DOUBLE_MS) {
      this.pending = null;
      return button;
    }
    this.pending = button === null ? null : { button, t };
    return null;
  }
}
