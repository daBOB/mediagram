# Phase 01 — Pad fast lane and delay gate

**Priority:** first; gates the project. **Status:** todo.

Spec: § Pad frames, § Build order 1. Finds: `Room::flush` (`game/src/room_views.rs:11`) re-renders every view after every frame (`game/src/room_loop.rs:42,61`), so pad frames need their own path. The removed Kritzelei spike (`git show b983aa86`) had the same relay shape (`room_spike.rs` `relay_spike_ink`) and the delay readout; reuse its ideas, not its code.

Spielwiese is registered here with a single **Probe** stage (stick pad on every phone, a dot per player on the TV, the delay readout). Phase 06 replaces Probe with the real flow.

---

### Task 1: Pad messages in the protocol

**Files:**
- Create: `game/src/protocol_pad.rs`
- Modify: `game/src/protocol_client.rs:21` (`ClientMsg`), `game/src/protocol.rs:51` (`ServerMsg`), `game/src/protocol.rs` re-exports, `game/src/lib.rs` (module), `game/src/game.rs:53` (trait)
- Test: `game/src/protocol_pad_tests.rs` (wired with `#[path]` like `protocol_board_tests.rs`)

**Interfaces:**
- Produces:
  - `pub struct PadThrow { pub strength: f32, pub angle: f32 }` — `Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq`, `#[ts(export)]`.
  - `ClientMsg::Pad { seq: u32, at: ServerTime, x: f32, y: f32, buttons: u8, #[serde(default)] #[ts(optional)] throw: Option<PadThrow> }`
  - `ServerMsg::Pad { player: PlayerId, seq: u32, at: ServerTime, x: f32, y: f32, buttons: u8, throw: Option<PadThrow> }`
  - `Game::takes_pads(&self) -> bool { false }` (default method, doc: "pad frames are relayed to the TV only while this is true").
  - `buttons` is opaque to Rust; its bits are defined in TS (Task 4).

- [ ] **Step 1: Write the failing tests**
  - `pad_without_a_throw_decodes`: `{"t":"pad","seq":3,"at":1200.5,"x":0.5,"y":-1.0,"buttons":1}` → `ClientMsg::Pad { seq: 3, throw: None, .. }`.
  - `pad_with_a_throw_decodes`: same plus `"throw":{"strength":0.8,"angle":-0.25}` → `throw == Some(PadThrow { strength: 0.8, angle: -0.25 })`.
  - `server_pad_round_trips`: `ServerMsg::Pad { player: 2, seq: 9, at: 10.0, x: 0.0, y: 0.0, buttons: 0, throw: None }` encodes to `{"t":"pad","player":2,"seq":9,"at":10.0,"x":0.0,"y":0.0,"buttons":0,"throw":null}` and back (use the `roundtrip` helper style of `protocol_board_tests.rs:39`).
- [ ] **Step 2:** `cargo test -p mediagram-game protocol_pad` → FAIL (no `Pad`).
- [ ] **Step 3:** Add the types and the trait method.
- [ ] **Step 4:** `cargo test -p mediagram-game` → PASS; `git status game/client/src/protocol` shows the new/changed TS files.
- [ ] **Step 5:** Commit `feat(spieltisch): pad frames in the protocol` (with the generated TS).

### Task 2: Relay pads to the TV without a flush

**Files:**
- Create: `game/src/room_pad.rs`
- Modify: `game/src/room.rs:80` (`handle`), `game/src/room_loop.rs:42-61`
- Test: `game/src/room_pad_tests.rs` (wired at `room.rs:177-199` like the others)

**Interfaces:**
- Consumes: Task 1 types.
- Produces:
  - `pub enum Handled { Reply(Outbox), Relay(Outbox) }` in `room.rs`.
  - `pub fn handle_frame(&mut self, conn: ConnId, text: &str, now: ServerTime) -> Handled` — `Relay` for a `Pad` (and in phase 06 for a TV `Rumble`), `Reply` for everything else. `handle` keeps its signature and returns the inner outbox of either, so existing tests stay untouched.
  - `pub(crate) fn relay_pad(&self, conn: ConnId, frame: …) -> Outbox` in `room_pad.rs`: if the conn's role is `Phone`, it has a `player`, and `self.game` takes pads → one `ServerMsg::Pad` (stamped with that player) per `Role::Tv` conn; otherwise empty.
  - `room_loop` calls `handle_frame`; it chains `room.flush(now())` only for `Reply` and for ticks/connects/disconnects.

- [ ] **Step 1: Write the failing tests** (helpers from `room_sketch.rs`: `tv_hello`, `flushed`; `hello`/`action` from `room_tests.rs`; a test-only `PadGame` implementing `Game` with `takes_pads() -> true`, built through a factory the way `room_with` builds `Idle`):
  - `a_pad_from_a_seated_phone_reaches_every_tv_and_nobody_else` — two TVs, two phones: one frame from phone A → exactly two messages, both `ServerMsg::Pad { player: A, .. }`, addressed to the TV conns.
  - `a_pad_is_a_relay` — `handle_frame` returns `Handled::Relay`.
  - `a_pad_is_dropped_without_a_game_that_takes_pads` — lobby, and a running `Idle` game: empty outbox.
  - `a_pad_from_a_tv_or_an_unseated_conn_is_dropped` — empty outbox.
  - `a_pad_leaves_no_view_to_flush` — after the frame, `room.flush(now)` returns nothing new for any conn that had already flushed.
- [ ] **Step 2:** `cargo test -p mediagram-game room_pad` → FAIL.
- [ ] **Step 3:** Implement `Handled`, `handle_frame`, `relay_pad`, and the loop change.
- [ ] **Step 4:** `cargo test -p mediagram-game` → PASS.
- [ ] **Step 5:** Commit `feat(spieltisch): pad frames go straight to the TV, without re-rendering every screen`.

### Task 3: Spielwiese registered, Probe stage

**Files:**
- Create: `game/src/spielwiese.rs`, `game/src/spielwiese_config.rs`, `game/src/protocol_spielwiese.rs`, test `game/src/spielwiese_tests.rs`
- Modify: `game/src/protocol_settings.rs:9` (`GameKind::Spielwiese`, last), `game/src/catalogue.rs:33-50,101-120`, `game/src/lib.rs`, `game/src/protocol.rs` (`PhoneScreen::Pad`, re-exports), `game/src/protocol_tv.rs:41` (`TvScene::Spielwiese`), `game/src/game_length_tests.rs:65`, `game/src/game_speed_tests.rs:77`

**Interfaces:**
- Produces:
  - `pub enum PadKind { Stick, Aim, Throw, Wheel }` (snake_case, `#[ts(export)]`).
  - `PhoneScreen::Pad { pad: PadKind, calibrate: bool, title: String }`.
  - `pub enum SpielwieseStage { Probe }` (phase 06 adds the rest) and `pub struct SpielwieseScene { pub stage: SpielwieseStage }`; `TvScene::Spielwiese { scene: SpielwieseScene }`.
  - `spielwiese_config::ENTRY`: `name: "Spielwiese", seats: Seats::Range(2, 8), timed: false, sized: false, kids: Kids::Plays, board: false, needs: Need::Nothing`, start → `SpielwieseGame::new(ctx.players, ctx.now)`.
  - `SpielwieseGame` implements `Game`: `takes_pads() == true` in Probe; `phone_screen` → `Pad { pad: Stick, calibrate: false, title: "Probe" }`; `ranking` → `None` in Probe.
- [ ] **Step 1: Write the failing tests** (`spielwiese_tests.rs`, helper style of `kritzelei_tests.rs:6-27`):
  - `probe_shows_every_phone_the_stick` — each player's screen is `Pad { pad: Stick, calibrate: false, .. }`.
  - `probe_takes_pads` — `takes_pads()` is true.
  - Update `game_length_tests.rs:65` and `game_speed_tests.rs:77` expected lists to include `Spielwiese`.
- [ ] **Step 2:** `cargo test -p mediagram-game` → FAIL (catalogue `every_kind`, the two list tests, the new ones).
- [ ] **Step 3:** Implement and register.
- [ ] **Step 4:** `cargo test -p mediagram-game` → PASS.
- [ ] **Step 5:** Commit `feat(spieltisch): Spielwiese on the shelf, with a probe that shows the stick`.

### Task 4: Phone — stick pad and pad sender

**Files:**
- Create: `game/client/src/phone/pad/pad-sender.ts`, `game/client/src/phone/pad/pad-buttons.ts`, `game/client/src/phone/pad/StickPad.tsx`, `game/client/src/phone/pad/pad.css`
- Modify: `game/client/src/phone/PhoneApp.tsx:154-192` (`kind === "pad"`), `game/client/src/ui/shelf-games.ts` (Spielwiese from `UPCOMING` to `PLAYABLE`, blurb: "Vier Minispiele mit dem Handy als Controller: laufen, zielen, werfen, lenken. Die meisten Punkte gewinnen.", group `"full"`), `game/client/tests/tv-shelf.test.ts:85` if the count changes
- Test: `game/client/tests/pad-sender.test.ts`

**Interfaces:**
- Produces:
  - `export const PAD = { a: 1, b: 2, fire: 4, gas: 8, brake: 16, extra: 32 } as const`.
  - `export class PadSender { constructor(send: (m: ClientMsg) => void, now: () => number, serverNow: () => number); set(x: number, y: number, buttons: number): void; throwNow(t: PadThrow): void; tick(): void; stop(): void }` — `set` sends only on change and at most once per 1000/60 ms (the pending value goes out on the next `tick`); `tick` (called every animation frame) also sends a keepalive after 250 ms without a send; `seq` starts at 0 and counts every sent frame; `throwNow` sends at once with the current x/y/buttons and `throw`.
  - `StickPad({ sender })`: landscape; left half = free-placement stick (touch-down point is the centre, radius 15 % of the screen height, x/y −1..1, y up positive), right half A and B.
- [ ] **Step 1: Write the failing tests** (fake `send`, fake clock):
  - `sends_on_change_only` — same values twice → one message.
  - `never_more_than_sixty_a_second` — 10 changes within 16 ms → one sent, the last value goes out on the next `tick` after 16.7 ms.
  - `keepalive_after_250_ms` — no change, `tick` at 249 ms → nothing; at 251 ms → one frame with the same values.
  - `seq_counts_every_frame` and `a_throw_goes_out_at_once_with_the_current_stick`.
- [ ] **Step 2:** `cd game/client && bun test pad-sender` → FAIL.
- [ ] **Step 3:** Implement; render `StickPad` for `screen.kind === "pad"` with `pad === "stick"`.
- [ ] **Step 4:** `bun run typecheck && bun test` → PASS.
- [ ] **Step 5:** Commit `feat(spieltisch): the phone's stick pad`.

### Task 5: TV — pad state, delay readout, Probe scene

**Files:**
- Create: `game/client/src/tv/spielwiese/pad-state.ts`, `game/client/src/tv/spielwiese/pad-delay.ts`, `game/client/src/tv/TvSpielwiese.tsx`
- Modify: `game/client/src/tv/TvApp.tsx:39-76` (map entry `spielwiese: ending(...)`; route `msg.t === "pad"` into one `PadState` held like `ink` at `:70`)
- Test: `game/client/tests/pad-state.test.ts`, `game/client/tests/pad-delay.test.ts`

**Interfaces:**
- Produces:
  - `export type PadFrame = { x: number; y: number; buttons: number; at: number }`.
  - `export class PadState { apply(m: Extract<ServerMsg, { t: "pad" }>, receivedAt: number): void; latest(player: number, now: number): PadFrame; takeThrows(): { player: number; at: number; throw: PadThrow }[] }` — `latest` returns neutral `{x:0,y:0,buttons:0}` for an unknown player or a frame older than 500 ms; a frame is taken if its `seq` is higher than the last, or its `at` is more than 1000 ms newer than the last (a reloaded phone).
  - `export class DelayStats { add(ms: number): void; summary(): { n: number; median: number; p95: number } }` over the last 200 samples; delay = TV `serverNow()` − frame `at`.
  - `TvSpielwiese` in Probe: one coloured dot per player moved by its stick on a plain field, and the readout `n=… median=… p95=… ms` top-left in large monospace.
- [ ] **Step 1: Write the failing tests:**
  - `pad-state`: `a_stale_player_reads_neutral` (frame at t, `latest` at t+501 → neutral), `an_older_seq_is_ignored`, `a_reloaded_phone_is_taken_again` (seq 500 then seq 0 with `at` +1500 → taken), `throws_are_taken_once`.
  - `pad-delay`: `median_and_p95_of_known_samples` (1..100 → median 50.5, p95 95.05 or the nearest-rank value you choose; pin it in the test), `keeps_the_last_200`.
- [ ] **Step 2:** `bun test pad-state pad-delay` → FAIL.
- [ ] **Step 3:** Implement and wire.
- [ ] **Step 4:** `bun run typecheck && bun test` → PASS; `scripts/check.sh` → PASS.
- [ ] **Step 5:** Commit `feat(spieltisch): the TV follows every stick and shows the delay`.

### Task 6: Measure on the funstation (gate)

- [ ] **Step 1:** Build `game-night-dev` (`cargo build --release -p mediagram-game --bin game-night-dev`), copy it to the funstation (`mediagram@192.168.0.43`), run it there, open its TV page in the funstation's browser, and announce it with `avahi-publish` as `plans/261113-2115-kritzelei-drawing-game/phase-01-latency-spike.md:12` describes (switch the TV box's Spieltisch off so the apps don't find it first).
- [ ] **Step 2:** Join with an Android phone and an iPhone in the controller app (the page loads live from the box, no app rebuild). Start Spielwiese. Move both sticks continuously for 2 minutes; with more phones at hand, use up to 8.
- [ ] **Step 3:** Write `plans/261122-0006-motion-controller-spielwiese/reports/phase-01-delay.md`: n, median, p95 per run, phones used, Wi-Fi band.
- [ ] **Step 4: Decide.** p95 < 50 ms → go on. 50–100 ms → go on, note it for phase 08. Over 100 ms → **stop** and bring the numbers to the user with what dominated.
- [ ] **Step 5:** Commit the report `docs(plan): pad delay measured on the funstation`.

## Success criteria
All Rust and bun tests pass, `scripts/check.sh` passes, and the delay report exists with a decision.

## Risks
- The browser TV page on the funstation is not the WayDroid WebView; this gate measures the network and relay, phase 08 measures the real path.
- `game-night-dev` does not announce itself; without `avahi-publish` the apps won't find it.
