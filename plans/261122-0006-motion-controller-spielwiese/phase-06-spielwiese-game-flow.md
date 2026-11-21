# Phase 06 — Spielwiese game flow in the host

**Priority:** after 01. **Status:** todo. Runs alongside 02–05.

Spec: § Who may play, § The Spielwiese game, § Rumble. Replaces phase 01's Probe stage with the real flow. Helpers: `room_tests.rs:31-60`, `room_sketch.rs:66-124`, game tests in the style of `kritzelei_tests.rs:6-27`. `blocked()` is `room_settings.rs:127`; Hello phone handling `room.rs:113-122`, `seat_phone` `room_seats.rs:65-123`; actions `room.rs:128`; `Ranking::by_score` `game.rs:113`.

---

### Task 1: Protocol for support, readiness, results and rumble

**Files:** Modify `game/src/protocol_pad.rs`, `game/src/protocol_client.rs` (Hello, Action), `game/src/protocol.rs` (ServerMsg), `game/src/protocol_spielwiese.rs`; Test `game/src/protocol_pad_tests.rs`

**Interfaces:** Produces
- `pub enum PadSupport { Ok, NoGyro }` (snake_case); `Hello { …, #[serde(default)] #[ts(optional)] pad: Option<PadSupport> }`.
- `pub enum RumbleKind { Hit, Bump, Crash, Throw, Miss }` (snake_case).
- `Action::PadReady`, `Action::MinigameResult { round: u32, order: Vec<Vec<PlayerId>> }` (best first; a group = a shared place), `Action::Rumble { player: PlayerId, kind: RumbleKind }`.
- `ServerMsg::Rumble { kind: RumbleKind }`.
- `pub enum Minigame { Wiesenlauf, Kraehenschreck, Hufeisen, Seifenkiste }` (snake_case) with `fn pad(self) -> PadKind` and `fn length_ms(self) -> f64`: 45 000, 45 000, 40 000, 60 000.
- `SpielwieseStage` (replacing `Probe`): `Intro { until }`, `Calibrate { round, until, ready: Vec<PlayerId> }`, `Play { round, minigame, seed: u32, starts_at, ends_at }`, `Result { round, minigame, order: Vec<Vec<PlayerId>>, gained: Vec<(PlayerId, u32)>, until }`, `Final`. `SpielwieseScene { stage, round_count: u32 }` (round = index into the fixed order Wiesenlauf, Krähenschreck, Hufeisen, Seifenkiste).

- [ ] **Step 1: Failing tests:** `hello_without_pad_is_none`, `hello_with_no_gyro_decodes` (`"pad":"no_gyro"`), `minigame_result_round_trips` (`{"t":"minigame_result","round":1,"order":[[3],[1,2]]}`), `rumble_round_trips`.
- [ ] **Step 2–4:** `cargo test -p mediagram-game protocol_pad` FAIL → implement → PASS (commit generated TS).
- [ ] **Step 5:** Commit `feat(spieltisch): Spielwiese's messages`.

### Task 2: Only app phones with a gyroscope may start Spielwiese

**Files:** Modify `game/src/room_seats.rs:10-19` (`Conn.pad: Option<PadSupport>`, set where `seat_phone` sets the role), `game/src/room.rs:113` (pass `pad` through), `game/src/catalogue.rs` (`CatalogueEntry.pads: bool`, `false` in every existing ENTRY, `true` in Spielwiese's), `game/src/room_settings.rs:127`; Test `game/src/room_pad_tests.rs`

**Interfaces:** Produces `fn genitive(name: &str) -> String` (name ending in s, ß, x or z → `name'`, else `names`) and, in `blocked()` after the board check, for the first seated connected phone that is not `Ok`:
- `None` → `"{name} spielt im Browser – Spielwiese braucht die Spieltisch-App."`
- `Some(NoGyro)` → `"{genitive(name)} Handy hat keinen Lagesensor – Spielwiese braucht ein Handy mit Gyroskop."`

- [ ] **Step 1: Failing tests:** `a_browser_phone_blocks_spielwiese` (exact text with name "Lena"), `a_phone_without_gyro_blocks_with_its_name` ("Lenas Handy hat keinen Lagesensor – …"), `genitive_of_klaus_is_klaus_apostrophe`, `app_phones_with_gyro_do_not_block`, `other_games_ignore_pad_support` (a browser phone with Kritzelei chosen → no pad message).
- [ ] **Step 2–4:** FAIL → implement → PASS.
- [ ] **Step 5:** Commit `feat(spieltisch): Spielwiese waits for app phones with a gyroscope`.

### Task 3: The TV's rumble goes straight to one phone

**Files:** Modify `game/src/room_pad.rs`, `game/src/room.rs` (`handle_frame`: `Action::Rumble` → `Handled::Relay`); Test `game/src/room_pad_tests.rs`

**Interfaces:** `pub(crate) fn relay_rumble(&self, conn: ConnId, player: PlayerId, kind: RumbleKind) -> Outbox` — only from a `Role::Tv` conn while the game takes pads; one `ServerMsg::Rumble { kind }` to each conn seated as `player`; otherwise empty.

- [ ] **Step 1: Failing tests:** `the_tv_rumbles_one_player`, `a_phone_cannot_rumble_another`, `rumble_is_a_relay`.
- [ ] **Step 2–4:** FAIL → implement → PASS.
- [ ] **Step 5:** Commit `feat(spieltisch): the TV can shake a player's phone`.

### Task 4: The flow, points and timeout

**Files:** Modify `game/src/spielwiese.rs`, `game/src/game.rs:53` (default `fn on_tv(&mut self, _ctx: &mut GameCtx, _action: &Action) -> Result<(), ActionError> { Err(ActionError::Ignored) }`), `game/src/room.rs:128` (a TV's `MinigameResult` → `game.on_tv`; from anyone else → not allowed); Create `game/src/spielwiese_flow.rs` (stage transitions), `game/src/spielwiese_views.rs` (`phone_screen`, `tv_scene`); Test `game/src/spielwiese_tests.rs`

**Interfaces / values:**
- Intro 5 s → for each round: (Krähenschreck only) Calibrate until every connected player sent `PadReady` or 20 s → Play (`starts_at = now + 3000` countdown, `ends_at = starts_at + length_ms`, `seed` from `StdRng`) → Result 8 s → … → Final.
- `takes_pads()` true in Calibrate and Play.
- `on_tv(MinigameResult { round, order })` accepted only for the current Play round, at or after `ends_at`; points by competition rank: place 1 → 3, 2 → 2, 3 → 1, else 0; place = 1 + players in better groups. Added to each `Player`'s score (as `by_score` reads it).
- No result 5 s after `ends_at` → Result with empty `order`, nobody gains.
- `PadReady` from a player during Calibrate adds them to `ready`.
- Phone screens: Intro → `Wait` ("Spielwiese", "Gleich geht's los"); Calibrate → `Pad { pad: Aim, calibrate: true, title: "Zielen einrichten" }`, once ready → `Wait`; Play → `Pad { pad: minigame.pad(), calibrate: false, title: <minigame name> }`; Result → `Wait` with "Platz {n} · +{p} Punkte"; Final → the existing final screen via `ranking` (`Ranking::by_score`).
- Minigame names as shown: Wiesenlauf, Krähenschreck, Hufeisen, Seifenkiste.

- [ ] **Step 1: Failing tests:**
  - `rounds_run_in_order` (Wiesenlauf, Krähenschreck, Hufeisen, Seifenkiste) and `only_kraehenschreck_calibrates`.
  - `calibrate_ends_when_everyone_is_ready` and `calibrate_ends_after_20_s`.
  - `points_are_3_2_1` (`order [[a],[b],[c],[d]]` → 3,2,1,0) and `a_shared_first_place_gets_3_each_and_the_next_is_third` (`[[a,b],[c]]` → 3,3,1).
  - `a_late_or_wrong_round_result_is_ignored`, `no_result_scores_nothing_after_5_s`.
  - `a_phone_cannot_send_a_result` (room-level, `action` helper → not allowed).
  - `final_ranks_by_points`.
- [ ] **Step 2–4:** `cargo test -p mediagram-game spielwiese` FAIL → implement → PASS; `scripts/check.sh` PASS.
- [ ] **Step 5:** Commit `feat(spieltisch): Spielwiese plays four minigames and counts points`.

### Task 5: Page wiring for support, readiness and rumble

**Files:** Modify `game/client/src/phone/PhoneApp.tsx:65-78` (hello gets `pad: motionSupport() ?? undefined`), the calibrate route (`AimCalibration onDone` → keep the map in page state for `AimPad`, send `{ t: "action", action: { t: "pad_ready" } }`; `ThrowPad` gets `centreYaw = map?.yaw0 ?? null` from the same state), message handling (`msg.t === "rumble"` → `buzz(msg.kind)`), `game/client/src/phone/app-bridge.ts` (`BuzzKind` += `hit | bump | crash | throw | miss`, browser patterns for them); `game/client/src/tv/TvSpielwiese.tsx` (Intro, Calibrate with two corner markers top-left and bottom-right plus who is ready, Result with places and points; Play view comes in phase 07); Test `game/client/tests/app-bridge.test.ts` (new kinds reach the bridge).

- [ ] **Step 1:** Failing test `new_buzz_kinds_reach_the_app`. **Step 2–4:** FAIL → implement → PASS (`bun run typecheck && bun test`).
- [ ] **Step 5:** Commit `feat(spieltisch): phones report readiness and feel the TV's hits`.

## Success criteria
`scripts/check.sh` passes; a game-night-dev run with two phones walks Intro → four rounds (Play shows a placeholder until phase 07) → Final, with the TV reporting a fixed order in place of a real minigame.
