# Kopfnuss Gipfelsturm Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace the old 90-second climb with the designed Gipfelsturm: 20 steps, start by share of the leader's points, rounds of two Folge or Vokale buzzer puzzles, first climbs 2 and second 1, a guess on a tie for first, the bag and the hill's power plays, first to the top wins, and an ending without points.

**Architecture:** Pure rules (`kopfnuss_hill_rules.rs`) and a buzzer puzzle with a pausing clock (`kopfnuss_puzzle.rs`) under a `Hill` state machine (`kopfnuss_hill.rs` + `kopfnuss_hill_tick.rs`) that `KopfnussGame` runs in a new `Stage::Hill`, the way it runs a `Quiz` or a guest. Material comes from the bundled packs through the night's question history. The TV keeps today's 2D candy pyramid and 3D Pyramid set, two steps per slab.

**Tech Stack:** Rust (game crate, ts-rs wire types), React/TypeScript client, bun tests.

**Spec:** `docs/superpowers/specs/2026-12-09-kopfnuss-gipfelsturm-design.md`

## Global Constraints

- Base: local `main` with `feat/kopfnuss-power-plays` (Spieltisch 0.218.0) merged and the other session's `Ranking.side` change committed. Branch `feat/kopfnuss-gipfelsturm`, worktree `../mediagram-gipfelsturm`. If main still lacks the power plays, branch from `feat/kopfnuss-power-plays` and merge in that order later.
- Spieltisch 0.219.0 in all five manifests, bumped by pattern: `crates/mediagram-game/Cargo.toml`, `crates/spieltisch-core/Cargo.toml`, `crates/mediagram-game/client/package.json`, `android/spieltisch/build.gradle.kts`, `ios/controller/Info.plist`.
- Every source file under 200 lines (a repo test enforces it); tests in sibling `*_tests.rs` files, client tests in `client/tests/`.
- Never run `cargo fmt` on the game crates. No plan or phase references in code, test names or commits. Conventional commits without AI references.
- A shell hook refuses commands containing `node_modules`, `dist`, `build`, `vendor` or `target`: run the client's full build from a script file in the scratchpad.
- The user's names, exactly: Gipfelsturm, Folge, Vokale, Ausrutscher, Bremsklotz, Behalten, "Beutel voll". UI copy is German.
- Numbers (spec): 20 steps; the leader starts on step 10; hints 15 s each, 3 stages, points 3/2/1; Vokale one 45 s countdown in three 15 s stages; window 10 s; guess 20 s; bag max 3; first climbs 2, second 1; Bremsklotz −1 per throw; Ausrutscher −1 per throw, never below step 1.
- The hill changes nobody's show points. Kopfnuss's ending shows places, never points.

## Review Focus

1. A Folge hint reaches neither the TV nor a phone before its 15 s are up, even though nothing but time reveals it (Task 7 test `the_scene_never_shows_a_hint_early`).
2. The clock stops while someone has the floor and during the gap after a wrong answer; points come from the hint showing at the buzz, not at the verdict (Task 3 tests).
3. A disconnected player: a holder who leaves does not hold the window open; "every other player at the hill" counts only connected players for the critical hit (Task 4 `a_critical_hit_counts_only_who_is_here`, Task 6 `a_holder_who_leaves_does_not_hold_the_window`).
4. Ties at the top: equal distances, a silent guesser, both silent; a braked first while second reaches the top (Task 4 tests).
5. A long hill drains a puzzle kind: the kind starts over without forgetting the other packs' history (Task 2 `a_spent_kind_starts_over_and_keeps_other_history`).

---

### Task 1: Kopfnuss's ending shows places, never points

**Files:**
- Modify: `crates/mediagram-game/src/protocol_tv.rs` (`Ranking`), `src/game.rs` (`Ranking` constructors), `src/protocol_phone.rs` (`PhoneScreen::Final`), `src/room_views.rs` (builds `Final`), `src/kopfnuss.rs` (`ranking`)
- Modify: `client/src/tv/TvFinal.tsx`, `client/src/phone/PhoneApp.tsx` (`case "final"`)
- Test: `src/kopfnuss_tests.rs`, and the test file that pins `side` on `PhoneScreen::Final` (find with `grep -ln "side" src/room*_tests.rs`)

**Interfaces:**
- Produces: `Ranking.hide_points: bool` (serde/TS `hide_points`); `Ranking::without_points(self) -> Self`; `PhoneScreen::Final { .., hide_points: bool }`.

- [ ] **Step 1: Write the failing tests**

```rust
// kopfnuss_tests.rs
#[test]
fn the_final_ranking_hides_points() {
    // a show stepped to Stage::Final with order [b, a]
    let r = g.ranking(&players).unwrap();
    assert!(r.hide_points);
    assert_eq!(r.places.iter().map(|p| p.player).collect::<Vec<_>>(), vec![b, a]);
}
// room test file
#[test]
fn a_ranking_without_points_reaches_the_phones() {
    // a game whose ranking is Ranking::in_order([..]).without_points(): the phone's Final has hide_points == true
}
```

- [ ] **Step 2: Run them, expect FAIL** — `cargo test -p mediagram-game hide_points` / `without_points`: no field `hide_points`.
- [ ] **Step 3: Implement.** `Ranking` gets `/// The ending shows places only: points would contradict an order the points did not decide (Kopfnuss).` `pub hide_points: bool`; `in_order`/`by_score` and the side constructor set `false`; `without_points` sets `true`. `room_views.rs` copies it into `PhoneScreen::Final`. `KopfnussGame::ranking` returns `Ranking::in_order(..).without_points()`. Client: `TvFinal.tsx` renders `.ceremony-score` only when `!side && !ranking.hide_points`; `PhoneApp.tsx` final reads `Platz {rank} von {of}` without "mit … Punkten" when `screen.hide_points`.
- [ ] **Step 4: Run** `cargo test -p mediagram-game` (writes the TS bindings) and `cd crates/mediagram-game/client && bun run typecheck`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(game): Kopfnuss's ending shows places, never points`

### Task 2: The hill's material: Folge, Vokale and the estimates

**Files:**
- Create: `crates/mediagram-game/src/kopfnuss_hill_material.rs`, `src/kopfnuss_hill_material_tests.rs`, `src/protocol_hill.rs` (re-exported from `src/protocol.rs` like `protocol_kopfnuss`)
- Modify: `src/lib.rs` (modules)

**Interfaces:**
- Produces (wire, `protocol_hill.rs`, snake_case, TS-exported): `enum HillQuiz { Folge, Vokale }`.
- Produces: `struct Puzzle { id: String, quiz: HillQuiz, category: Option<String>, shown: Vec<String>, answers: Vec<String>, rule: Option<String> }` (Folge: `shown` = 3 items, `answers` = [answer], `rule`; Vokale: `category`, `shown` = the 4 vowel-less items, `answers` = the 4 answers).
- Produces: `static PUZZLES: LazyLock<Vec<Puzzle>>` from `include_str!("../questions/sags-doch-einfach.json")`, types `folge` and `vokale` only.
- Produces: `fn draw_puzzles(quiz: HillQuiz, count: usize, rng: &mut impl Rng, used: &mut HashSet<String>) -> Vec<Puzzle>`, history key `sde:<id>`; when fewer than `count` of that kind are fresh, that kind's keys are forgotten first.
- Produces: `struct Estimate { text: String, hundredths: u32, answer: String }`; `static ESTIMATES` from `questions/outquizzed.json` kind `schaetzung`, read with `im_bilde::Shot`; `correct` parsed German-style (`"11,7"` → 1170, `"1971"` → 197100), kept only when `0 < hundredths <= 10_000_000`; `answer` is `correct` as written.
- Produces: `fn draw_estimate(rng: &mut impl Rng, used: &mut HashSet<String>) -> Option<Estimate>`, key `schaetzung:<text>`, starting over when all are used.

- [ ] **Step 1: Write the failing tests** (`kopfnuss_hill_material_tests.rs`)

```rust
#[test] fn the_pack_holds_20_vokale_and_29_folge() { /* counts by quiz == 20, 29; every Vokale has 4 shown and 4 answers; every Folge 3 shown, 1 answer */ }
#[test] fn twenty_nine_estimates_fit_the_keypad() { assert_eq!(ESTIMATES.len(), 29); /* no "-89,2", "500810", "213400000" */ }
#[test] fn estimates_read_german_numbers() { /* "11,7" → 1170, "1971" → 197100, "14,55" → 1455 */ }
#[test] fn drawn_puzzles_are_of_the_kind_and_marked() { /* 2 Folge drawn → both quiz == Folge, used contains "sde:<id>" for each */ }
#[test] fn a_spent_kind_starts_over_and_keeps_other_history() { /* used = every Folge key + "bild:x" → draw 2 Folge gives 2, used still has "bild:x" and no Vokale key was touched */ }
```

- [ ] **Step 2: Run, expect FAIL** — `cargo test -p mediagram-game kopfnuss_hill_material`: unresolved module.
- [ ] **Step 3: Implement** as the Interfaces say; the German number parse is one helper `fn hundredths(text: &str) -> Option<u32>`.
- [ ] **Step 4: Run** `cargo test -p mediagram-game kopfnuss_hill_material`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(game): Gipfelsturm's puzzles and estimates from the bundled packs`

### Task 3: A buzzer puzzle with a pausing clock

**Files:**
- Create: `src/kopfnuss_hill_config.rs`, `src/kopfnuss_puzzle.rs`, `src/kopfnuss_puzzle_tests.rs`

**Interfaces:**
- Consumes: `Puzzle`, `HillQuiz` (Task 2).
- Produces: `struct HillConfig { steps: u8 = 20, start_step: u8 = 10, window_ms = 10_000, news_ms = 4_000, hint_ms = 15_000, reveal_ms = 3_000, verdict_ms = 15_000, solution_ms = 6_000, gap_ms = 400, early_ms = 150, guess_ms = 20_000, guess_reveal_ms = 6_000, moved_ms = 4_000 }` (all `ServerTime` but the two `u8`), `Default`, and `fn at(self, speed: GameSpeed) -> Self` stretching `hint_ms`, `window_ms`, `guess_ms`.
- Produces: `const STAGES: u8 = 3;` `enum PuzzleStage { Open { since }, Floor { player, since, stage: u8 }, Solution { winner: Option<(PlayerId, u8)>, ends_at }, Done }`.
- Produces: `struct PuzzleRound { puzzle: Puzzle, stage: PuzzleStage, playing: BTreeSet<PlayerId>, out: BTreeSet<PlayerId>, /* clock ms used before the current run */ }` with
  `fn new(cfg: &HillConfig, puzzle: Puzzle, players: &[Player], now) -> Self` (playing = connected now),
  `fn elapsed(&self, now) -> ServerTime` (stops on the floor and during the gap),
  `fn stage_at(&self, now) -> u8` (`min(elapsed / hint_ms, STAGES - 1)`),
  `fn shown(&self, now) -> &[String]` (Folge: `stage_at + 1` items, frozen at the buzz stage while on the floor, all after the solution; Vokale: all four),
  `fn tap(&mut self, player, index: u8, now) -> Result<(), ActionError>` (Open: 0 = BUZZ; Floor, from `since + reveal_ms - early_ms`: 0 = Richtig, 1 = Falsch),
  `fn tick(&mut self, players: &[Player], now)`, `fn winner(&self) -> Option<(PlayerId, u8)>`, `fn done(&self) -> bool`.
- Rules: points = `STAGES - stage at the buzz`; Richtig ends the puzzle; Falsch or no verdict by `since + reveal_ms + verdict_ms` puts the player out and reopens `gap_ms` later with the clock resuming; out of time (`elapsed >= STAGES * hint_ms`) or nobody left → Solution without a winner; Solution → Done after `solution_ms`. No Passe key: the clock is short and nobody waits long.

- [ ] **Step 1: Write the failing tests** (`kopfnuss_puzzle_tests.rs`; a 3-player helper, a Folge and a Vokale puzzle built by hand)

```rust
#[test] fn folge_shows_one_more_hint_every_15_seconds() { /* shown(0).len()==1, (15_000)→2, (30_000)→3, (44_999)→3 */ }
#[test] fn vokale_shows_all_four_at_once() { /* shown(0).len()==4 */ }
#[test] fn a_buzz_stops_the_clock_and_a_wrong_answer_resumes_it() {
    // buzz at 10_000; Falsch at 10_000+3_000; reopens at 13_400; elapsed(18_400) == 15_000
}
#[test] fn right_on_hint_one_pays_3_on_two_2_on_three_1() { /* buzz at 14_000 → 3; fresh puzzle buzz at 16_000 → 2; at 31_000 → 1 */ }
#[test] fn points_come_from_the_buzz_not_the_verdict() { /* buzz 14_900, Richtig at 14_900+5_000 → winner (a, 3) */ }
#[test] fn a_verdict_before_the_solution_reaches_the_phone_is_ignored() { /* tap(a,0) at since+3_000-151 → Err(Ignored) */ }
#[test] fn wrong_is_out_for_this_puzzle() { /* a buzzes again → Err(Ignored); b may buzz */ }
#[test] fn no_verdict_counts_as_wrong() { /* tick at since+3_000+15_000 → a in out, stage Open */ }
#[test] fn nobody_right_in_45_seconds_shows_the_solution_without_a_winner() { /* tick(45_000) → Solution { winner: None, .. } */ }
#[test] fn someone_who_joins_mid_puzzle_cannot_buzz() { /* player not in playing → Err(Ignored) */ }
#[test] fn the_clocks_stretch_with_the_tempo() { /* HillConfig::default().at(Relaxed): hint 30_000, window 20_000, guess 40_000; verdict unchanged */ }
```

- [ ] **Step 2: Run, expect FAIL** — `cargo test -p mediagram-game kopfnuss_puzzle`.
- [ ] **Step 3: Implement** `kopfnuss_hill_config.rs` and `kopfnuss_puzzle.rs` per the Interfaces. Copy the buzzer's wording and timing rules from `buzz_round.rs`; do not change `buzz_round.rs`.
- [ ] **Step 4: Run** `cargo test -p mediagram-game kopfnuss_puzzle`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(game): Gipfelsturm's buzzer puzzle, its clock stopping while someone answers`

### Task 4: The hill's rules

**Files:**
- Create: `src/kopfnuss_hill_rules.rs`, `src/kopfnuss_hill_rules_tests.rs`
- Modify: `src/protocol_hill.rs`

**Interfaces:**
- Produces (wire): `enum HillPlay { Ausrutscher, Bremsklotz }`; `struct HillThrow { from: PlayerId, to: PlayerId, play: HillPlay }`.
- Produces: `fn start_step(points: i32, leader: i32, start: u8) -> u8` — `leader <= 0` → `start`; else `round(points / leader * start)` clamped to `1..=start`.
- Produces: `fn land_throws(steps: &mut BTreeMap<PlayerId, u8>, here: &[PlayerId], throws: &[HillThrow]) -> (BTreeMap<PlayerId, u8>, Vec<PlayerId>)` returning (Bremsklötze per player, critical hits). Leaders = players in `here` on the highest step before any throw lands. A target is hit critically when it is a leader, `here` minus the target holds at least two players, and every one of them threw Ausrutscher at it: it goes to step 1. Otherwise each Ausrutscher costs a step, never below 1.
- Produces: `enum Placing { Settled { first: Option<PlayerId>, second: Vec<PlayerId> }, Guess(PlayerId, PlayerId) }`; `fn place(scored: &[(PlayerId, u8)]) -> Placing` — `scored` holds players with points, in the order of their first right answer; the top two level → `Guess` (earlier scorer first); else the top is first and everyone on the next-highest points is second.
- Produces: `fn closer(answer: u32, a: (PlayerId, Option<(u32, ServerTime)>), b: (PlayerId, Option<(u32, ServerTime)>)) -> (PlayerId, PlayerId)` → (first, second): the smaller distance; equal → who sent first; one silent → the other; both silent → `a`.
- Produces: `fn climb(steps: &mut BTreeMap<PlayerId, u8>, first: Option<PlayerId>, second: &[PlayerId], brakes: &BTreeMap<PlayerId, u8>, top: u8) -> Option<PlayerId>` — first +2, second +1, each minus its Bremsklötze (not below 0), capped at `top`; returns the winner: first if it reached the top, else the first of `second` that did.
- Produces: `fn finish_order(steps: &BTreeMap<PlayerId, u8>, winner: Option<PlayerId>, players: &[Player]) -> Vec<PlayerId>` — winner, then step, then show points, then id.

- [ ] **Step 1: Write the failing tests** (spec values)

```rust
#[test] fn start_is_the_share_of_the_leaders_points() { assert_eq!(start_step(14_000, 14_000, 10), 10); assert_eq!(start_step(7_000, 14_000, 10), 5); assert_eq!(start_step(500, 14_000, 10), 1); assert_eq!(start_step(0, 0, 10), 10); assert_eq!(start_step(-200, 14_000, 10), 1); }
#[test] fn ausrutscher_slips_a_step_and_bremsklotz_takes_one_off_the_climb() {
    // Ana 15: Ben Ausrutscher → 14; Cem Bremsklotz on Ana; climb(first Ana) → 15
}
#[test] fn every_other_player_on_the_leader_is_a_critical_hit() { /* Ana 15, Ben 9, Cem 7; Ben+Cem Ausrutscher at Ana → Ana 1, critical == [Ana] */ }
#[test] fn with_two_players_one_ausrutscher_is_one_step() { /* Ana 15, Ben 9; Ben at Ana → 14, critical empty */ }
#[test] fn some_of_the_others_cost_a_step_each() { /* 4 here, Ben+Cem at Ana, Dana not → Ana 13 */ }
#[test] fn two_on_top_either_can_be_hit() { /* Ana 15, Ben 15, Cem, Dana; Ben+Cem+Dana at Ana → Ana 1, Ben 15 */ }
#[test] fn a_critical_hit_counts_only_who_is_here() { /* here = [Ana, Ben, Cem] (Dana left); Ben+Cem at Ana → Ana 1 */ }
#[test] fn nobody_slips_below_step_1() { /* Ben on 2 hit by 3 Ausrutscher → 1 */ }
#[test] fn two_bremskloetze_stop_a_first_place() { /* brakes Ana 2, first Ana → +0 */ }
#[test] fn placing_follows_the_design_table() {
    // [(a,3),(a..)] collapsed: [(a,6)] → Settled{first:a, second:[]}; [(a,3),(b,1)] → Settled{a,[b]}; [(a,3),(b,3)] → Guess(a,b); [] → Settled{None,[]}
}
#[test] fn the_closer_guess_is_first() { /* 197100: Ana 198000, Ben 196500 → (Ben, Ana); equal distance → earlier sent; Ana silent → Ben; both silent → a */ }
#[test] fn first_to_the_top_wins_and_the_first_wins_a_shared_arrival() { /* Ana 19 first, Ben 19 second → winner Ana, both 20 capped; Ana braked to 0 on 19, Ben 19 second → Ben */ }
#[test] fn the_finish_orders_by_step_then_show_points() { /* winner Ana; Cem 16/9000, Ben 12/11000, Dana 12/6000 → [Ana, Cem, Ben, Dana] */ }
```

- [ ] **Step 2: Run, expect FAIL** — `cargo test -p mediagram-game kopfnuss_hill_rules`.
- [ ] **Step 3: Implement** per the Interfaces.
- [ ] **Step 4: Run** `cargo test -p mediagram-game kopfnuss_hill_rules`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(game): Gipfelsturm's rules: start, throws, places, climb`

### Task 5: Behalten: the vote keeps a power play in the bag

**Files:**
- Modify: `src/kopfnuss_picks.rs` (`Sheet`), `src/kopfnuss.rs` (`bag` field), `src/kopfnuss_flow.rs` (`open_pick`, `resolve`, `new`), `src/kopfnuss_views.rs` (target step, resolve news), `src/kopfnuss_config.rs` (`bag_max: u8 = 3`)
- Test: `src/kopfnuss_picks_tests.rs`, `src/kopfnuss_tests.rs`

**Interfaces:**
- Produces: `Sheet { .., kept: bool, bag_full: bool }`; in `Step::Target` the button after the targets (index `targets.len()`) keeps, labelled "Behalten", or "Beutel voll" when `bag_full`, where a tap on it is ignored. A kept sheet is `Step::Done`.
- Produces: `KopfnussGame.bag: BTreeMap<PlayerId, u8>`, raised by one per kept sheet in `resolve`, never above `cfg.bag_max`. A kept power play is not thrown: no `Sent`, no hit.
- Phone news in `Resolve` for a keeper: "Behalten: {n} im Beutel."

- [ ] **Step 1: Write the failing tests**

```rust
// kopfnuss_picks_tests.rs
#[test] fn behalten_follows_the_targets_and_ends_the_sheet() { /* targets [b,c]; vote, then tap 2 → kept, step()==Done */ }
#[test] fn a_full_bag_cannot_keep() { /* bag_full; tap 2 → false, step()==Target */ }
// kopfnuss_tests.rs
#[test] fn a_kept_power_play_is_a_charge_and_never_lands() { /* after resolve: bag[a]==1, hits has none from a */ }
#[test] fn the_bag_holds_three() { /* bag[a]==3 → sheet.bag_full, label "Beutel voll" on the phone */ }
```

- [ ] **Step 2: Run, expect FAIL** — `cargo test -p mediagram-game behalten` / `bag`.
- [ ] **Step 3: Implement** per the Interfaces.
- [ ] **Step 4: Run** `cargo test -p mediagram-game kopfnuss`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(game): Behalten puts a vote's power play in the bag, three at most`

### Task 6: The hill, round by round

**Files:**
- Create: `src/kopfnuss_hill.rs` (struct, `new`, `tap`, `estimate`, round opening), `src/kopfnuss_hill_tick.rs` (`tick` and the moves between moments), `src/kopfnuss_hill_tests.rs`
- Modify: `src/kopfnuss_hill_rules.rs` (`HillSheet`)

**Interfaces:**
- Consumes: Tasks 2–5.
- Produces: `struct HillSheet { play: Option<HillPlay>, targets: Vec<PlayerId>, target: Option<PlayerId>, step_at: ServerTime }` with `fn tap(&mut self, index: u8, now, gap, early) -> bool` (index 0 Ausrutscher, 1 Bremsklotz, then a target; same double-tap rule as `Sheet::tap`) and `fn done(&self) -> bool`.
- Produces: `enum Moment { Window { closes_at, at_least: ServerTime }, Thrown { ends_at }, Puzzle { index: u8 }, Guess { a, b, closes_at }, GuessReveal { ends_at }, Moved { ends_at }, Top }`.
- Produces: `struct Hill { cfg: HillConfig, steps: BTreeMap<PlayerId, u8>, bag: BTreeMap<PlayerId, u8>, round: u8, quiz: HillQuiz, puzzles: Vec<Puzzle>, moment: Moment, sheets: BTreeMap<PlayerId, HillSheet>, throws: Vec<HillThrow>, critical: Vec<PlayerId>, brakes: BTreeMap<PlayerId, u8>, puzzle: Option<PuzzleRound>, scored: Vec<(PlayerId, u8)>, estimate: Option<Estimate>, guesses: BTreeMap<PlayerId, (u32, ServerTime)>, first: Option<PlayerId>, second: Vec<PlayerId>, winner: Option<PlayerId>, rng: StdRng, night: Night }`.
- Produces: `fn new(cfg: HillConfig, players: &[Player], bag: BTreeMap<PlayerId, u8>, night: Night, seed: u64, now) -> Self` (start steps from show points, then round 1), `fn tap(&mut self, player, index: u8, now) -> Result<(), ActionError>`, `fn estimate(&mut self, player, hundredths: u32, now) -> Result<(), ActionError>` (only `a`/`b` of `Moment::Guess`, once, while open), `fn tick(&mut self, players: &[Player], now)`.
- Flow: open round → quiz by lot, two puzzles of it from the night's history, a step-1 seat for anyone new, a sheet for each connected holder (bag > 0) → `Window` ends when `closes_at` passes, or when every connected holder is done but not before `at_least = now + news_ms`, so the TV always names the quiz → throws spend a charge each and land (`land_throws`); any throw → `Thrown`, else straight on → `Puzzle 0`, `Puzzle 1` (each `PuzzleRound`; a winner adds to `scored`) → `place`: `Guess` draws an estimate and waits `guess_ms` (both sent ends it) → `GuessReveal` → `climb` → `Moved` → `Top` when there is a winner, else the next round. `brakes`, `scored`, `guesses` and `throws` clear when a round opens.

- [ ] **Step 1: Write the failing tests** (`kopfnuss_hill_tests.rs`; helpers drive a puzzle: `solve(hill, player, now) -> now` buzzes, waits `reveal_ms`, taps Richtig, ticks past `solution_ms`; `let_pass(hill, now) -> now` ticks past 45 s and the solution)

```rust
#[test] fn the_hill_starts_on_the_share_of_the_leaders_points() { /* scores 14000/7000/500 → steps 10/5/1, round 1, moment Window */ }
#[test] fn a_round_plays_two_puzzles_of_the_quiz_drawn() { /* puzzles.len()==2, both quiz == hill.quiz */ }
#[test] fn without_charges_the_window_still_names_the_quiz() { /* no bag: tick(now+news_ms-1) → Window; tick(now+news_ms) → Puzzle{0} */ }
#[test] fn a_holder_who_leaves_does_not_hold_the_window() { /* b holds, disconnects → Puzzle at now+news_ms */ }
#[test] fn throwing_spends_a_charge_and_ausrutscher_lands_at_once() { /* a bag 1 throws Ausrutscher at b (on 5) → bag[a]==0, steps[b]==4, moment Thrown */ }
#[test] fn without_a_charge_there_is_nothing_to_throw() { /* tap from c (bag 0) → Err(Ignored) */ }
#[test] fn a_lone_scorer_climbs_two() { /* a solves puzzle 0, puzzle 1 runs out → steps[a] += 2, others unchanged, moment Moved */ }
#[test] fn first_and_second_climb_two_and_one() { /* a solves on hint 1, b on hint 3 → +2, +1 */ }
#[test] fn level_at_the_top_goes_to_the_guess() { /* a and b both 3 → Guess{a,b}; a sends 198000, b 196500 against 197100 → b +2, a +1 */ }
#[test] fn only_the_two_guessers_may_send() { /* estimate from c → Err(Ignored); a twice → second Err(Ignored) */ }
#[test] fn the_first_to_the_top_ends_the_hill() { /* a on 19 solves both → winner a, moment Top after moved_ms */ }
#[test] fn who_joins_starts_on_step_1_next_round() { /* new player d after round 1 → steps[d]==1 in round 2 */ }
```

- [ ] **Step 2: Run, expect FAIL** — `cargo test -p mediagram-game kopfnuss_hill::`.
- [ ] **Step 3: Implement** per the Interfaces. Until Task 7 wires the hill in, a non-test build may warn that its items are unused; leave that, no `allow`.
- [ ] **Step 4: Run** `cargo test -p mediagram-game kopfnuss_hill`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(game): Gipfelsturm runs round by round on the hill`

### Task 7: The show plays the new Gipfelsturm

**Files:**
- Modify: `src/kopfnuss.rs` (`Stage::Climb` → `Stage::Hill`, `climb` → `hill: Option<Hill>`, `on_action`, `on_tick`), `src/kopfnuss_stage.rs`, `src/kopfnuss_flow.rs` (`enter_climb` → `enter_hill`), `src/kopfnuss_config.rs` (drop `steps`, `head_start`, `lock_ms`, `climb_ms`, `step_points`, `deck`; add `hill: HillConfig`; `at` calls `hill.at`; `questions_needed` is `QUESTIONS`), `src/kopfnuss_views.rs`, `src/protocol_kopfnuss.rs` (`KopfnussStage::Climb` → `Hill`), `src/protocol_hill.rs`, `src/protocol_client.rs` (`Action::Estimate`), `src/protocol_phone.rs` (`PhoneScreen::Estimate`), `src/lib.rs`
- Create: `src/kopfnuss_hill_views.rs`, `src/kopfnuss_hill_views_tests.rs`
- Delete: `src/kopfnuss_climb.rs`, `src/kopfnuss_climb_tests.rs`; `QuestionSupply::deck` stays (Dreifelder calls it)
- Test: `src/kopfnuss_tests.rs` (the old climb tests there go with it)

**Interfaces:**
- Produces (wire): `KopfnussStage::Hill { steps: u8, climbers: Vec<Climber>, round: u8, quiz: HillQuiz, moment: HillMoment }`; `HillMoment` (tag `moment`, snake_case):
  `Window { closes_at, done: Vec<PlayerId> }`,
  `Thrown { throws: Vec<HillThrow>, critical: Vec<PlayerId>, ends_at }`,
  `Puzzle { index: u8, of: u8, category: Option<String>, shown: Vec<String>, stage: u8, clock: HillClock, seats: Vec<BuzzSeat>, solution: Option<HillSolution> }`,
  `Guess { a, b, question: String, closes_at, sent: Vec<PlayerId> }`,
  `GuessReveal { question, answer: String, guesses: Vec<HillGuess>, first: PlayerId, ends_at }`,
  `Moved { first: Option<PlayerId>, second: Vec<PlayerId>, braked: Vec<PlayerId>, ends_at }`;
  `HillClock { Running { ends_at } | Stopped { left_ms } }` (the current 15 s stage); `HillSolution { answers: Vec<String>, rule: Option<String>, winner: Option<PlayerId>, points: u8 }`; `HillGuess { player, value: Option<u32> }` (hundredths).
- Produces (wire): `Action::Estimate { hundredths: u32 }` (`t: "estimate"`); `PhoneScreen::Estimate { keypad: EstimateKeypad }`, `EstimateKeypad { question: String, opens_at, closes_at, sent: Option<u32>, max: u32 = 10_000_000 }`.
- Produces: `Hill::phone(&self, view: &ViewCtx, player) -> PhoneScreen`, `Hill::scene(&self, now) -> HillMoment`, `Hill::climbers(&self) -> Vec<Climber>`.
- Phones: holder in the window → Choice "Dein Power-Play ({n} im Beutel)" [Ausrutscher, Bremsklotz], then "{Ausrutscher|Bremsklotz}: auf wen?" [names]; done → Wait "Geworfen!"; no charge → Wait "{Folge|Vokale}" / "Kein Power-Play im Beutel". Thrown → Wait "Power-Plays", what hit this player ("{name} wirft Ausrutscher auf dich.") or "Diesmal trifft dich nichts.". Puzzle → the buzzer's screens (BUZZ!, "{name} antwortet", "Sag deine Antwort!", "Lösung: …" [Richtig, Falsch], "Daneben", "Lösung"), prompt "Was kommt als Nächstes?" (Folge) or "Alle vier nennen!" (Vokale). Guess → the two get the keypad, the others Wait "{a} und {b} schätzen" / "Gleichstand an der Spitze". GuessReveal and Moved → Wait "Du steigst 2 Stufen" / "Du steigst 1 Stufe" / "Diesmal kein Schritt", text "Stufe {n} von 20".
- The show: `enter_hill` builds `Hill::new(self.cfg.hill.clone(), players, take(&mut self.bag), self.night.clone(), self.rng.random(), now)`; `on_action` handles `Action::Estimate` before the `Choose` match; a hill with a winner sets `order = finish_order(..)` and `Stage::Summit`; no summit bonus.

- [ ] **Step 1: Write the failing tests**

```rust
// kopfnuss_hill_views_tests.rs
#[test] fn the_scene_never_shows_a_hint_early() { /* Folge puzzle open at t: scene(t+14_999).shown.len()==1; phones' prompts carry no hint; t+15_000 → 2 */ }
#[test] fn the_answer_reaches_nobody_before_the_solution() { /* Puzzle scene solution None while Open/Floor; only the answerer's phone shows "Lösung:" after reveal_ms */ }
#[test] fn a_holder_picks_a_power_play_then_a_target() { /* phone Choice options ["Ausrutscher","Bremsklotz"], then names */ }
#[test] fn the_two_guessers_get_the_keypad_and_the_rest_wait() { /* a → PhoneScreen::Estimate, c → Wait "… schätzen" */ }
#[test] fn the_clock_stops_on_the_floor() { /* Floor → HillClock::Stopped { left_ms } */ }
// kopfnuss_tests.rs
#[test] fn the_show_ends_on_the_hill() { /* starting_at(Gipfelsturm step) → Stage::Hill; drive a to the top → Summit → Final, ranking order from finish_order, hide_points, show points unchanged */ }
#[test] fn the_bag_goes_up_the_hill() { /* bag[a]==2 before → hill.bag[a]==2 */ }
#[test] fn an_estimate_reaches_the_hill() { /* on_action(Action::Estimate{hundredths}) in Guess → recorded */ }
```

- [ ] **Step 2: Run, expect FAIL** — `cargo test -p mediagram-game kopfnuss`.
- [ ] **Step 3: Implement** per the Interfaces; delete the old climb and its tests.
- [ ] **Step 4: Run** `cargo test -p mediagram-game` and `cargo clippy -p mediagram-game --tests`. Expected: PASS, no warnings. The TS bindings are rewritten; the client typecheck fails until Task 8.
- [ ] **Step 5: Commit** `feat(game): the show ends on Gipfelsturm's hill`

### Task 8: The TV and the phones show the hill

**Files:**
- Modify: `client/src/tv/kopfnuss/mountain-trail.ts` (`slabOf`, `spots`), `client/src/tv/kopfnuss/arena-view.ts` (stage `hill` → kind `climb`, step → slab), `client/src/tv/kopfnuss/kopfnuss-sound-cues.ts` (`climb` → `hill`), `client/src/tv/TvKopfnuss.tsx` (`case "hill"`), `client/src/ui/price.ts` (`plain`, `KEYS`), `client/src/phone/PhonePriceKeypad.tsx` (imports `KEYS`), `client/src/phone/PhoneApp.tsx` (`case "estimate"`)
- Rename/split: `client/src/tv/kopfnuss/KopfnussClimb.tsx` → `KopfnussHill.tsx` (stage header, figures with name and step, `KopfnussFact` stays) + `HillArt.tsx` (the pyramid drawing, clouds, figure) + `HillMoment.tsx` (one panel per moment)
- Create: `client/src/tv/kopfnuss/hill.css`, `client/src/phone/PhoneEstimate.tsx`
- Test: `client/tests/mountain-trail.test.ts`, `client/tests/arena-view.test.ts`, `client/tests/price.test.ts` (create or extend)

**Interfaces:**
- Produces: `slabOf(step: number): number` = `Math.ceil(step / 2)`; `spots(climbers, slabs = 10)` places by slab, side by side with whoever shares it.
- Produces: `plain(hundredths: number): string` — German, no grouping, at most two decimals: `plain(1170) === "11,7"`, `plain(197100) === "1971"`; `KEYS` moves to `ui/price.ts`.
- Panels (look left to the builder, wording fixed): Window "Folge" / "Vokale" big, "Power-Plays: jetzt werfen!" and the countdown; Thrown "{from} → {to}: {play}", a critical hit "Volltreffer! {name} fällt auf Stufe 1"; Puzzle: Folge's hints as cards in order, Vokale's category and four tiles, the stage's points ("3 Punkte") and countdown, the buzzer seats, the solution with Folge's rule; Guess: the question, the two guessers with a mark once sent, the countdown; GuessReveal: the answer and both guesses; Moved: "+2", "+1", and "Bremsklotz" on the braked.
- Phone: `PhoneEstimate` = `PhonePriceKeypad`'s key grid and send, without the article and the € sign, sending `{ t: "action", action: { t: "estimate", hundredths } }`, header the question.

- [ ] **Step 1: Write the failing tests**

```ts
test("two steps share a slab", () => { expect([0,1,2,3,20].map(slabOf)).toEqual([0,1,1,2,10]); });
test("players on steps 3 and 4 stand side by side on slab 2", () => { /* spots([{player:1,step:3},{player:2,step:4}]) → same y, x differ */ });
test("the hill shows the 3D pyramid with slabs", () => { /* arenaView(hill scene with climber step 13).players[0].step === 7, kind "climb" */ });
test("estimates read as typed", () => { expect(plain(1170)).toBe("11,7"); expect(plain(197100)).toBe("1971"); });
```

- [ ] **Step 2: Run, expect FAIL** — `cd crates/mediagram-game/client && bun test tests/mountain-trail.test.ts tests/arena-view.test.ts tests/price.test.ts`.
- [ ] **Step 3: Implement** per the Interfaces; every file under 200 lines.
- [ ] **Step 4: Run** `bun test` and `bun run typecheck`, then the full client build from a scratchpad script (`tsc --noEmit && vite build`). Expected: PASS. Look at the hill on the dev host with the browse skill at each moment, Folge and Vokale, at 1600×900.
- [ ] **Step 5: Commit** `feat(client): Gipfelsturm's hill, puzzles and guess on the TV, the keypad on the phone`

### Task 9: Version, changelog, full check

**Files:**
- Modify: the five manifests (0.219.0), `Cargo.lock`, `docs/project-changelog.md`

- [ ] **Step 1:** Bump Spieltisch to 0.219.0 by pattern in the five manifests; `cargo check -p mediagram-game` refreshes `Cargo.lock`.
- [ ] **Step 2:** Changelog entry `## 0.219.0 (Spieltisch) — Kopfnuss: the new Gipfelsturm`, listing the hill, Folge and Vokale, the guess, Behalten and the bag, Ausrutscher and Bremsklotz, the ending without points, the 20 steps on today's 10-slab pyramid until the cube pyramid exists.
- [ ] **Step 3: Run** `cargo test -p mediagram-game`, `cargo test -p spieltisch-core`, `cargo clippy -p mediagram-game --tests`, client `bun test` and the build script. Expected: all PASS; the line-limit test fails only on files this branch did not touch (note any in the ledger).
- [ ] **Step 4: Commit** `chore(game): Spieltisch 0.219.0`
