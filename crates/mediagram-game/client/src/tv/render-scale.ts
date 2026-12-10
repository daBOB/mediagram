import type * as THREE from "three";

/** A stretch of frames, the slowest tenth left out, slower than this on average (seconds; ~32 fps, a margin above
 *  the user's 30 fps floor) lowers the scale. */
export const SLOW_FRAME = 1 / 32;
/** Each judgement covers at least this many seconds and frames: one texture upload or garbage collection is no
 *  measure, and the slowest tenth is left out for the same reason. */
const WINDOW_S = 2.5;
const MIN_FRAMES = 20;

export interface RenderScale {
  /** Once per animation frame, with its timestamp in ms. True when the scale just changed: the caller lays out
   *  again whatever it sizes in drawing-buffer pixels. */
  frame(ms: number): boolean;
  /** Forgets the frames so far, when what is on screen just changed (an avatar arrived, the curtain opened). */
  restart(): void;
  readonly value: number;
}

/** Quality first with 30 fps as the floor (the user's call): a 3D stage draws as sharp as the device holds. It starts
 *  at the screen's own resolution (the funstation: 3840x2160 at devicePixelRatio 4; the TV box: 1920x1080 at 2) and,
 *  whenever a stretch of frames runs slower than SLOW_FRAME, drops at once to the scale that stretch suggests (a
 *  GPU-bound frame costs about its pixels, which grow with the scale squared), never below `min`. It never climbs
 *  back: a scale that once ran slow would only run slow again. */
export function renderScale(renderer: THREE.WebGLRenderer, min = 1): RenderScale {
  let scale = Math.max(min, devicePixelRatio), last = -1, spent = 0, times: number[] = [];
  renderer.setPixelRatio(scale);
  const restart = () => ((times = []), (spent = 0), (last = -1));
  return {
    get value() {
      return scale;
    },
    restart,
    frame(ms) {
      const t = ms / 1000, dt = Math.min(0.1, t - last);
      // A frame counts at most 0.1 s, towards the window too: a pause (the app in the background) or a run of loads
      // is then a few hitches among the frames around it, which the slowest tenth leaves out.
      if (last >= 0) times.push(dt), (spent += dt);
      last = t;
      if (spent < WINDOW_S || times.length < MIN_FRAMES) return false;
      const kept = times.sort((a, b) => a - b).slice(0, Math.ceil(times.length * 0.9));
      const avg = kept.reduce((a, b) => a + b, 0) / kept.length;
      (times = []), (spent = 0);
      if (avg <= SLOW_FRAME || scale <= min) return false;
      const fits = Math.floor(scale * Math.sqrt(SLOW_FRAME / avg) * 4) / 4;
      scale = Math.max(min, Math.min(scale - 0.25, fits));
      renderer.setPixelRatio(scale);
      console.info(`render scale ${scale} after ${(1 / avg).toFixed(1)} fps`);
      return true;
    },
  };
}
