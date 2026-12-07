# Kritzelei turn start Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A Kritzelei turn gives the drawer 5 seconds with the word before the clock runs, and closes the who-got-it list 5 seconds after time is up.

**Architecture:** Two timed states in the game (`Stage::Look`, and a deadline on `Stage::Picking`), each wired to the TV and the board as a `Clock`. The board's `look` screen is drawn by the game page, not by the iPad app, so the installed app keeps working.

**Tech Stack:** Rust (`crates/mediagram-game`), ts-rs bindings, React client (bun tests), SwiftUI (`ios/controller`).

**Spec:** `docs/superpowers/specs/2026-12-07-kritzelei-turn-start-design.md`

## Global Constraints

- Numbers: `look_ms = 5_000.0`, `grace_ms = 5_000.0`; `look_ms` is not stretched by `GameSpeed`.
- The word is in nothing the TV or a phone receives before the reveal.
- Code files stay under 200 lines; no plan or phase names in code, comments, tests or commit messages.
- Never run `cargo fmt` on the game crates.
- Spieltisch line goes to 0.213.0 in every manifest of the line, by pattern.

## Review Focus

- A tap arriving exactly when the look ends: the draw op must count.
- The board away when the look ends or when the time is up: no seconds lost.
- A list opened with "Erraten!" at 1 s left must not be closed by the deadline.
- An iPad app without the new build: it must never be sent a screen it cannot decode.
- Short games in other lengths and kids mode: unchanged turn order and words.

---

### Task 1: Five seconds with the word

**Files:** `kritzelei.rs`, `kritzelei_config.rs`, `kritzelei_views.rs`, `protocol_kritzelei.rs`, `protocol_board.rs`, tests `kritzelei_look_tests.rs` (new), helper `game()` in `kritzelei_tests.rs`, `room_kritzelei_tests.rs` if it draws right after `Ready`.

**Interfaces — produces:** `KritzeleiConfig::look_ms`; `Stage::Look { starts_at }`; `KritzeleiStage::Look { clock: Clock }`; `BoardScreen::Look { turn, drawer, word, clock }`.

- [ ] Write the failing tests in `kritzelei_look_tests.rs` with the default config:
  - `ready_shows_the_word_for_five_seconds_before_the_clock_runs`: after `Ready` at 1 000 the board screen is `Look` with the word and `Clock { ends_at: Some(6_000.0), left_ms: 5_000.0, total_ms: 5_000.0 }`; the TV stage is `Look` and its JSON holds no word.
  - `nothing_can_be_drawn_while_the_word_is_shown`: a line at 3 000 is `Err(Ignored)`, `drawing()` holds no op.
  - `the_clock_starts_when_the_five_seconds_are_over`: tick at 5 999 still `Look`; tick at 6 000 gives `Drawing` with `ends_at: Some(96_000.0)`.
  - `a_stroke_right_at_the_end_of_the_look_counts`: no tick; a line at 6 000 is `Ok` and held.
  - `the_clock_waits_for_a_board_that_is_away_when_the_look_ends`: presence false at 2 000, tick at 6 000 gives `Drawing` with `ends_at: None`; presence true at 9 000 gives `ends_at: Some(99_000.0)`.
  - `the_tempo_does_not_stretch_the_look`: `KritzeleiConfig::default().at(GameSpeed::Slow).look_ms == 5_000.0`.
- [ ] Run `cargo test -p mediagram-game kritzelei_look` — Expected: FAIL (no `Look`).
- [ ] Implement: `Ready` sets `Look { starts_at: now + look_ms }`; one `begin_drawing_if_due(now)` called after `Ready`, at the top of `on_board` and in `on_tick`; views for phone, buzz, TV and board. The shared test helper `game()` uses `look_ms: 0.0` so turn times in the older tests still read from 0.
- [ ] Run `cargo test -p mediagram-game` — Expected: all pass.
- [ ] Commit.

### Task 2: Five seconds to say who got it

**Files:** `kritzelei.rs`, `kritzelei_config.rs`, `kritzelei_views.rs`, tests `kritzelei_grace_tests.rs` (new), `kritzelei_game_clock_tests.rs`.

**Interfaces — produces:** `KritzeleiConfig::grace_ms`; `Stage::Picking { closes_at: Option<ServerTime> }`.

- [ ] Write the failing tests:
  - `time_up_leaves_five_seconds_to_say_who_got_it`: tick at 90 001 gives `Picking` with `Clock { ends_at: Some(95_001.0), left_ms: 5_000.0, total_ms: 5_000.0 }`; `pick(Some(1))` at 94 000 scores 2 and 1.
  - `after_those_seconds_the_turn_ends_with_nobody`: tick at 95 001 gives `Reveal { guesser: None, .. }`, no points.
  - `a_list_the_drawer_opened_waits_as_long_as_they_need`: `Guessed` at 89 500, tick at 200 000 still `Picking`, clock `ends_at: None`.
  - `the_seconds_start_again_when_the_board_comes_back`: time up at 90 001, presence false at 91 000, tick at 99 000 still `Picking`; presence true at 100 000 gives `ends_at: Some(105_000.0)`.
- [ ] Run `cargo test -p mediagram-game kritzelei_grace` — Expected: FAIL.
- [ ] Implement, and adjust `time_up_opens_the_list_for_good` to the new clock.
- [ ] Run `cargo test -p mediagram-game` — Expected: all pass. Commit.

### Task 3: The page draws the look, the TV counts both down

**Files:** generated `client/src/protocol/BoardScreen.ts`, `KritzeleiStage.ts`; `client/src/phone/board-native.ts`, `BoardPage.tsx`, `client/src/tv/TvKritzelei.tsx`, a small `board-look.ts` if the countdown needs logic; tests `client/tests/board-native.test.ts`.

- [ ] Failing bun tests: `the look is drawn by the page, so the app is told to hide its board` (`nativeShow` of a look screen is `null`); `a show after the look carries the whole drawing again` (feed: look then drawing gives `resync: true`).
- [ ] Run the client tests — Expected: FAIL.
- [ ] Implement: `nativeShow` returns `null` for `look`; `BoardPage` shows the word and the seconds left; `TvKritzelei` takes the clock of `look` too and says "Gleich geht's los".
- [ ] Run typecheck and all client tests — Expected: pass. Commit.

### Task 4: The seconds on the tablet's list, version, notes

**Files:** `ios/controller/Sources/Spieltisch/BoardPickingView.swift`, `BoardOverlay.swift`; the five manifests of the Spieltisch line and `Cargo.lock`; `docs/project-changelog.md`.

- [ ] `BoardPickingView` takes the clock and shows the seconds left while `canGoBack` is false.
- [ ] Verify: `swift test` in `ios/controller/ControllerCore` and `xtool dev build` in `ios/controller` — Expected: both succeed.
- [ ] Bump to 0.213.0, changelog entry, `scripts/check.sh` — Expected: green. Commit.
