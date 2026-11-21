# Phase 04 — Page pads: aim, throw, wheel

**Priority:** after 01. **Status:** todo. Runs alongside 02, 03, 06.

Spec: § The pads, § Aim, § Wheel, § Throw. All interpretation of samples happens here, once for both apps. Sample shape and axes: `phase-02-android-sensor-bridge-and-rumble.md` § The bridge contract. Tests: `cd crates/mediagram-game/client && bun run typecheck && bun test`. Uses `PadSender` and `PAD` from phase 01 Task 4.

---

### Task 1: The motion bridge in the page

**Files:** Create `game/client/src/phone/pad/motion.ts`; Modify `game/client/src/phone/app-bridge.ts:12-20` (add optional `motionSupport?(): string; startMotion?(json: string): void; stopMotion?(): void`); Test `game/client/tests/motion.test.ts`

**Interfaces:** Produces
- `export type MotionSample = { t: number; rot: 0 | 90 | 270; q: [number, number, number, number]; g: [number, number, number]; a: [number, number, number]; r: [number, number, number] }`
- `export function motionSupport(): "ok" | "no_gyro" | null` (null = no bridge or no method)
- `export function useMotion(orientation: "landscape" | "portrait", rate: 0 | 60 | 100, onSamples: (s: MotionSample[]) => void): void` — React hook: `startMotion` on mount and when the page becomes visible, `stopMotion` on unmount and when hidden; installs `globalThis.mediagramMotion = { receive }` the way `listenToBoard` (`app-bridge.ts:51-68`) installs `mediagramBoard`, and removes only its own listener.

- [ ] **Step 1: Failing tests:** `support_is_null_without_a_bridge`, `support_reads_the_bridge`, `receive_parses_a_batch_and_ignores_garbage` (test the pure `parseBatch(json): MotionSample[]` the hook uses; bad JSON → `[]`).
- [ ] **Step 2:** `bun test motion` → FAIL. **Step 3:** Implement. **Step 4:** PASS.
- [ ] **Step 5:** Commit `feat(spieltisch): the page listens to the phone's motion`.

### Task 2: Aim maths

**Files:** Create `game/client/src/phone/pad/aim-map.ts`; Test `game/client/tests/aim-map.test.ts`

**Interfaces:** Produces
- `export type Angles = { yaw: number; pitch: number }` (radians; yaw positive = pointing further right, pitch positive = up)
- `export function pointing(q: MotionSample["q"]): Angles` — the device's +y axis (out of the top edge) rotated into the world; `yaw = atan2(v.x, v.y)`, `pitch = asin(v.z)`; roll ignored.
- `export type AimMap = { yaw0: number; pitch0: number; yawSpan: number; pitchSpan: number }`
- `export const DEFAULT_MAP: AimMap` — spans 0.5 rad × 0.28 rad, centred at 0,0 (used only until corners exist)
- `export function cornersMap(topLeft: Angles, bottomRight: Angles): AimMap`, `export function centred(map: AimMap, centre: Angles): AimMap`, `export function toScreen(map: AimMap, a: Angles): { x: number; y: number }` — x right, y down, both clamped 0..1; every yaw difference wrapped to (−π, π].

- [ ] **Step 1: Failing tests:**
  - `identity_points_straight_ahead` → `{ yaw: 0, pitch: 0 }` (±1e-6).
  - `corners_map_the_screen` — corners at yaw −0.2/+0.2, pitch +0.1/−0.1: the top-left corner → (0,0), bottom-right → (1,1), midpoint → (0.5,0.5).
  - `corners_across_the_yaw_wrap_stay_steady` — top-left yaw +170°, bottom-right yaw −170° (deg→rad): yaw 180° → x 0.5, yaw −175° → x 0.75, yaw 175° → x 0.25.
  - `centre_press_moves_the_middle` — `centred(map, {yaw: 0.05, pitch: 0})`, then yaw 0.05 → x 0.5, span unchanged.
  - `off_screen_is_clamped`.
- [ ] **Step 2:** `bun test aim-map` → FAIL. **Step 3:** Implement. **Step 4:** PASS.
- [ ] **Step 5:** Commit `feat(spieltisch): where the phone points on the TV`.

### Task 3: Wheel maths

**Files:** Create `game/client/src/phone/pad/wheel.ts`; Test `game/client/tests/wheel.test.ts`

**Interfaces:** Produces `export function steer(g: MotionSample["g"], rot: 90 | 270): number` — −1..1, positive = phone turned clockwise as the player sees it; dead zone 4°, full lock 45°, linear between. Angle: rot 90 → `atan2(-g.y, -g.x)`, rot 270 → `atan2(g.y, g.x)`.

- [ ] **Step 1: Failing tests** (G = 9.81, θ = 30°):
  - `level_is_straight` — rot 90, g = [−G,0,0] → 0.
  - `turned_clockwise_steers_right` — rot 90, g = G·[−cos θ, −sin θ, 0] → ≈ +0.634 ((30−4)/(45−4)).
  - `held_the_other_way_round_steers_the_same` — rot 270, g = G·[cos θ, sin θ, 0] → ≈ +0.634.
  - `inside_the_dead_zone_is_straight` (3°) and `past_full_lock_is_one` (60° → 1).
- [ ] **Step 2–4:** `bun test wheel` FAIL → implement → PASS.
- [ ] **Step 5:** Commit `feat(spieltisch): the phone as a steering wheel`.

### Task 4: Throw detection

**Files:** Create `game/client/src/phone/pad/throw-detect.ts`; Test `game/client/tests/throw-detect.test.ts`

**Interfaces:** Produces `export class SwingBuffer { push(s: MotionSample): void; release(now: number, reference: number): PadThrow }` — keeps 500 ms; `strength = clamp(peak |a| / 25, 0.1, 1)` (below 2.5 m/s² peak → 0.1, the weak lob); `angle = clamp(wrap(pointing(latest.q).yaw − reference) / (π/4), −1, 1)`. `reference` = the aim centre's yaw when set, else the yaw when the thumb went down (the pad passes it).

- [ ] **Step 1: Failing tests** (synthetic traces): `a_hard_swing_is_strong` (peak 20 m/s² → 0.8), `no_swing_is_a_weak_lob` (→ 0.1), `old_samples_do_not_count` (a 30 m/s² peak 600 ms before release is ignored), `released_to_the_right_throws_right` (yaw +22.5° from reference → 0.5).
- [ ] **Step 2–4:** FAIL → implement → PASS.
- [ ] **Step 5:** Commit `feat(spieltisch): a swing becomes a throw`.

### Task 5: The pads and the aim calibration screens

**Files:** Create `game/client/src/phone/pad/AimPad.tsx`, `AimCalibration.tsx`, `ThrowPad.tsx`, `WheelPad.tsx`, `aim-store.ts`; Modify `game/client/src/phone/PhoneApp.tsx` (route `pad` kinds; `calibrate: true` → `AimCalibration`), `StickPad.tsx` (call `useMotion("landscape", 0, …)` so the screen holds still); Test `game/client/tests/aim-store.test.ts`

**Interfaces:**
- `aim-store.ts`: `loadCorners(): [Angles, Angles] | null`, `saveCorners(c: [Angles, Angles] | null): void` — `sessionStorage` key `spielwiese.aim.corners`, every access in try/catch (a reload keeps them, closing the app forgets them).
- `AimCalibration({ onDone })`: portrait; with no corners: "Zeig auf die Ecke oben links und tippe", then "Zeig auf die Ecke unten rechts und tippe"; then always "Zeig auf die Mitte und tippe"; then `onDone(map: AimMap)`. Button "Ecken neu" clears the corners and starts over. (Phase 06 wires `onDone` to the host.)
- `AimPad({ sender, map })`: portrait, `useMotion("portrait", 60, …)`; each sample → `toScreen` → `sender.set(x, y, buttons)`; a tap sets `PAD.fire` for that frame; a finger held 1 s re-centres at the current pointing (`centred`).
- `ThrowPad({ sender, centreYaw }: { sender: PadSender; centreYaw: number | null })`: portrait, rate 100; thumb down records the yaw; thumb up → `sender.throwNow(buffer.release(now, centreYaw ?? downYaw))` and `buzz("throw")` locally.
- `WheelPad({ sender })`: landscape, rate 60; `steer` → x; brake (left), gas (right), extra button → `PAD.brake`, `PAD.gas`, `PAD.extra`.

- [ ] **Step 1: Failing tests:** `corners_survive_a_reload` (save, re-import module, load), `a_store_that_throws_reads_null`.
- [ ] **Step 2–4:** FAIL → implement → PASS; `bun run typecheck` clean.
- [ ] **Step 5:** Commit `feat(spieltisch): aim, throw and wheel pads`.

## Success criteria
All bun tests and typecheck pass; on a phone with the phase 02/03 app, each pad locks the screen and changes x/y as the phone moves (checked by eye in phase 08).
