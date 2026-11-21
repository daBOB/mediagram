# Phase 07 — TV minigames

**Priority:** after 04, 05, 06. **Status:** todo.

Spec: § The four minigames. Look: the user's pick in `reports/look/README.md` (phase 05). Avatars: `loadAvatar` (`game/client/src/tv/ceremony/ceremony-avatar.ts:64`, idle clip `Idle_15`), loaded like `zuendstoff-stage.ts:43-55`; clips `Over_Shoulder_Throw`, `Male_Bend_Over_Pick_Up`, `Falling_Down`, `victory`, plus phase 05's run and sit-and-steer. Pads: `PadState` (phase 01). Rules live in pure files tested with bun; views are thin.

---

### Task 1: Minigame runtime and the meadow stage

**Files:** Create `game/client/src/tv/spielwiese/minigame.ts`, `minigame-loop.ts`, `meadow-stage.ts`, `meadow-avatars.ts`; Modify `TvSpielwiese.tsx` (Play stage); Test `game/client/tests/minigame-loop.test.ts`

**Interfaces:**
- `export type Places = number[][]` (player ids, best first, ties grouped).
- `export interface MinigameRules { step(dt: number, pads: PadState, now: number): RumbleOut[]; places(): Places }` with `type RumbleOut = { player: number; kind: RumbleKind }`.
- `export interface MinigameView { mount(stage: MeadowStage): Promise<void>; draw(rules: MinigameRules, alpha: number): void; dispose(): void }`.
- `export class MinigameLoop { constructor(rules, view, send: (m: ClientMsg) => void, round: number, endsAt: number); frame(serverNow: number): void }` — fixed step 1/60 s with an accumulator (at most 5 steps per frame), sends each `RumbleOut` as `{ t: "action", action: { t: "rumble", … } }`, and at `serverNow >= endsAt` sends `minigame_result` with `rules.places()` **once**.
- `MeadowStage`: renderer, camera, light and ground in the chosen look; `meadow-avatars.ts` loads each player's avatar once per game and plays named clips.

- [ ] **Step 1: Failing tests:** `steps_at_a_fixed_rate` (frames at 0, 50 ms → 3 steps), `never_more_than_five_steps_a_frame`, `reports_the_result_once_at_the_end`, `forwards_rumbles`.
- [ ] **Step 2–4:** FAIL → implement → PASS.
- [ ] **Step 5:** Commit `feat(spieltisch): the TV runs a minigame and reports its places`.

### Task 2: Wiesenlauf (stick)

**Files:** Create `tv/spielwiese/wiesenlauf-rules.ts`, `wiesenlauf-view.ts`; Test `tests/wiesenlauf-rules.test.ts`

Rules: fenced square meadow; stick moves at 4 m/s (A = 0.4 s dash at double speed, 2 s cooldown); flowers spawn from the seed, picked within 0.8 m (`hit` rumble); places by flowers picked. View: avatars run (run clip) and bend to pick (`Male_Bend_Over_Pick_Up`).

- [ ] **Step 1: Failing tests:** `the_stick_moves_the_player`, `the_fence_holds`, `a_flower_goes_to_whoever_reaches_it`, `the_same_seed_gives_the_same_flowers`, `places_by_flowers_with_ties_grouped`.
- [ ] **Step 2–4:** FAIL → implement → PASS. **Step 5:** Commit `feat(spieltisch): Wiesenlauf`.

### Task 3: Krähenschreck (aim)

**Files:** Create `kraehenschreck-rules.ts`, `kraehenschreck-view.ts`; Test `tests/kraehenschreck-rules.test.ts`

Rules: crows rise from the field on a seeded schedule; a rising edge of `PAD.fire` is a shot at the frame's x/y (screen 0..1, projected onto the scene); a crow under the shot is scared off (`hit` / `miss` rumble); **when two shots hit the same crow in one step, the earlier `at` wins**; places by crows. View: one cursor per player in their colour; avatars at the field's edge react.

- [ ] **Step 1: Failing tests:** `a_shot_on_a_crow_scores`, `holding_fire_shoots_once`, `the_earlier_shot_wins_a_shared_crow`, `a_quiet_phone_does_not_shoot`, `places_by_crows`.
- [ ] **Step 2–4:** FAIL → implement → PASS. **Step 5:** Commit `feat(spieltisch): Krähenschreck`.

### Task 4: Hufeisen (throw)

**Files:** Create `hufeisen-rules.ts`, `hufeisen-view.ts`; Test `tests/hufeisen-rules.test.ts`

Rules: a post 8 m away; each throw lands at distance `strength × 12 m` along `angle × 25°`; 3 throws per player (`PadState.takeThrows`), extra ones ignored; score = sum of distances to the post, a landing within 0.15 m is a ringer = 0; fewest metres wins; a player who threw fewer than 3 counts 8 m per missing throw. View: `Over_Shoulder_Throw` on each throw, the horseshoe in the player's colour, `throw` rumble is the phone's own.

- [ ] **Step 1: Failing tests:** `strength_and_angle_place_the_shoe`, `a_ringer_counts_zero`, `a_fourth_throw_is_ignored`, `missing_throws_cost_eight_metres`, `fewest_metres_wins`.
- [ ] **Step 2–4:** FAIL → implement → PASS. **Step 5:** Commit `feat(spieltisch): Hufeisen`.

### Task 5: Seifenkiste (wheel)

**Files:** Create `seifenkiste-rules.ts`, `seifenkiste-view.ts`; Test `tests/seifenkiste-rules.test.ts`

Rules: a winding downhill track from the seed; the hill accelerates each cart, `x` steers, `PAD.brake` slows; leaving the track edge slows hard (`bump`), hitting a hay bale stops briefly (`crash`); places by finishing order, then by distance down the track for anyone still on it at `ends_at`. View: avatars seated with the sit-and-steer clip, carts in player colours, `Falling_Down` not used (they stay in the cart).

- [ ] **Step 1: Failing tests:** `the_hill_pulls_the_cart`, `steering_turns_the_cart`, `brake_slows_it`, `off_the_track_slows_and_bumps`, `finishers_first_then_by_distance`.
- [ ] **Step 2–4:** FAIL → implement → PASS. **Step 5:** Commit `feat(spieltisch): Seifenkiste`.

### Task 6: Frame rate on the funstation

- [ ] **Step 1:** Install the branch's Spieltisch on the funstation (phase 08 Task 1 describes how). Play each minigame with 8 players (extra phones or a dev-only fake pad source that is not shipped).
- [ ] **Step 2:** Record min and average fps per minigame in `reports/phase-07-fps.md`. Below 30 fps anywhere → cut cost in that scene (shader precision first, then shadows) until it holds; never swap in lighter test avatars.
- [ ] **Step 3:** Commit fixes and the report.

## Success criteria
All rules tests pass; each minigame plays end to end on the funstation at 30 fps or more and reports its places.
