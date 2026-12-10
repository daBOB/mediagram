# Kopfnuss Simulation Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Play the whole Kopfnuss show, lobby to ceremony, thousands of times with bots through the real room, report finish rate, length, points and Gipfelsturm figures, and fix every dead end it finds.

**Architecture:** A `kopfnuss_sim` module drives a real `Room` on its own clock with typed client messages, one bot per phone plus an optional drawing-board bot. Each game can hand the sim the right answer through one read-only method on the `Game` trait; one show seed reaches every random draw through `Night`. A runner watches the TV and phones for stuck shows, crashes and broken rules; a report and a `kopfnuss-sim` bin aggregate many shows.

**Tech Stack:** Rust (game crate), rand's `StdRng`, `std::panic::catch_unwind`.

**Spec:** `docs/superpowers/specs/2026-12-10-kopfnuss-simulation-design.md`

## Global Constraints

- Base: `feat/kopfnuss-gipfelsturm` (Spieltisch 0.219.0, stacked on the power plays), or main once both are merged. Branch `feat/kopfnuss-sim`, worktree `../mediagram-kopfnuss-sim`.
- Spieltisch 0.220.0 in all five manifests, bumped by pattern: `crates/mediagram-game/Cargo.toml`, `crates/spieltisch-core/Cargo.toml`, `crates/mediagram-game/client/package.json`, `android/spieltisch/build.gradle.kts`, `ios/controller/Info.plist`.
- The answer method and the seed must not change any game's behaviour; every existing test stays green.
- " Fix as found, in this build": a plain bug the sim finds is fixed with a test that failed first; a fix that changes how a game plays goes to the user as a proposal before it is built.
- Letztes Wort ("use proposal"): the host gets 20 s to judge a buzzed answer; when it runs out the round goes to the next player present and starts afresh, as when the host's phone drops.
- Power plays "like people": at a vote throw at whoever leads, keep about one in three, more often towards the end; on the hill Ausrutscher at the leader, Bremsklotz at whoever stands close behind.
- Every mix has players who answer; Gipfelsturm keeps no clock ("it ends when to first palyer reach the top").
- Files under 200 lines; tests in `*_tests.rs`; never `cargo fmt` the game crates; no plan references in code, tests or commits; conventional commits.
- A shell hook refuses commands containing `node_modules`, `dist`, `build`, `vendor` or `target`.

## Review Focus

1. The same seed replays the same show: any random draw the seed misses (an unseeded start, a `HashMap` walked in its own order) makes a stuck show unreproducible (Task 6 `the_same_seed_plays_the_same_show`).
2. A bot acting on a screen that already changed: a late or doubled tap must be ignored by the game, never crash or skip a step (Task 5 Fumbler and Chaos tests, Task 6 chaos-mix test).
3. A leader who leaves or sleeps mid-show: leadership moves and the show still reaches its ceremony (Task 6 `a_messy_table_reaches_the_ceremony`).
4. A guest round whose material is missing (no posters, no articles, no board): it falls out with its reason, the show goes on (Task 6 `missing_material_falls_out_and_the_show_goes_on`).
5. A panic inside one show must not end the run or hide the seed (Task 6 `a_panic_is_caught_with_its_seed`).

---

### Task 1: One seed reaches every draw of the show

**Files:**
- Modify: `crates/mediagram-game/src/factory.rs` (`Night`: `seed`, draw counter, `rng()`; a seeded constructor and a factory from a night)
- Modify the show's start sites that draw with `StdRng::from_os_rng()` or leave `seed: None`: `kopfnuss_config.rs` (films, `cfg.seed`), `grenzfall.rs:56`, `spruchreif.rs:59`, `eulenspiegel.rs:46`, `im_bilde.rs:61`, `letztes_wort_config.rs:30` (and its `seed`), `kritzelei_config.rs:69`, `preisfrage_config.rs:64`, `tap_set_draw.rs:60`, `poster_config.rs:184` (its `seed`), and any other start of a show step the builder finds
- Test: `src/factory_tests.rs` (create if absent) or the closest existing factory test file

**Interfaces:**
- Produces: `Night.seed: Option<u64>`; `Night::rng(&self) -> StdRng` — seeded nights give `StdRng::seed_from_u64(seed ^ n)` for the n-th draw (an `Arc<AtomicU64>` counter shared by clones), unseeded ones `StdRng::from_os_rng()`; `pub(crate) fn night_factory(night: Night) -> GameFactory` (what `game_factory` now calls after building its night).

- [ ] **Step 1: Write the failing tests**

```rust
#[test] fn a_seeded_night_draws_the_same_sequence() { /* two Night::for_test(..) with seed Some(7): the first three rng().random::<u64>() agree; a third night with seed 8 differs */ }
#[test] fn an_unseeded_night_draws_as_before() { /* seed None: two nights' first draws differ (os rng) */ }
#[test] fn a_seeded_night_starts_eulenspiegel_with_the_same_pictures() { /* start the game twice from fresh seeded nights: same picture list */ }
```

- [ ] **Step 2: Run, expect FAIL** — `cargo test -p mediagram-game --lib seeded`.
- [ ] **Step 3: Implement** per the Interfaces; each start site takes `night.rng()` where it drew from the OS, and a config `seed: None` becomes `night.seed.map(|_| night.rng().random())`. Real play passes no seed, so nothing changes there.
- [ ] **Step 4: Run** `cargo test -p mediagram-game --lib`. Expected: all pass.
- [ ] **Step 5: Commit** `feat(game): a night can carry one seed that reaches every draw of a show`

### Task 2: Letztes Wort's host gets 20 seconds to judge

**Files:**
- Modify: `src/letztes_wort_config.rs` (`judge_ms: ServerTime = 20_000.0`, not stretched by the tempo), `src/letztes_wort_rules.rs` (`buzz` opens the host's ask on the clock, `judge` reopens it without), `src/letztes_wort.rs` (the tick's house path already hands the round on; check it covers a clock that ran out)
- Test: `src/letztes_wort_tests.rs` (or the rules' test file)

- [ ] **Step 1: Write the failing tests**

```rust
#[test] fn a_host_who_never_judges_hands_the_round_on_after_20_seconds() {
    // Ben hosts, Ana buzzes at t: tick(t + 19_999) → still Floor, host Ben;
    // tick(t + 20_000) → host Cem, Stage::Open, a fresh prompt, Ana not out
}
#[test] fn a_verdict_in_time_keeps_the_host() { /* Ben judges at t + 5_000 → host Ben; tick(t + 25_000) → host still Ben */ }
```

- [ ] **Step 2: Run, expect FAIL** — `cargo test -p mediagram-game --lib letztes_wort`.
- [ ] **Step 3: Implement**: in `buzz`, `self.ask = Ask::open(self.host(), now, Some(self.cfg.judge_ms))`; after a verdict, `Ask::open(host, now, None)` again. The existing "next one present takes the round over afresh" path handles the ran-out clock; its comment says so.
- [ ] **Step 4: Run** `cargo test -p mediagram-game --lib`. Expected: all pass.
- [ ] **Step 5: Commit** `feat(game): Letztes Wort's host has 20 seconds to judge, then the round passes on`

### Task 3: Games can tell the sim the right answer

**Files:**
- Create: `src/sim_answer.rs`
- Modify: `src/game.rs` (trait method), `src/kopfnuss.rs` (delegation), the engines below
- Test: in each engine's test file

**Interfaces:**
- Produces: `pub(crate) enum SimAnswer { Key(u8), Cents(u32), Hundredths(u32), Tap { step: u8, pick: u8 } }`.
- Produces: `fn sim_answer(&self, _view: &ViewCtx, _player: PlayerId) -> Option<SimAnswer> { None }` on `Game` — for the sim only; never used by the room or the clients.
- Answering engines: the quiz engine while a question is open (`Key(correct)`), every show game built on it (Spruchreif, Grenzfall, Poster-Raten's choice), Preisfrage (`Cents(price)`), the tap sets (`Tap` for the player's next right tap), Kopfnuss (practice item, its question, the running guest, the hill's estimate as `Hundredths`). Self-judged buzzers (Eulenspiegel, Im Bilde, Folge, Vokale) and Letztes Wort answer nothing: there the bot judges at its own rate.

- [ ] **Step 1: Write the failing tests** (one per engine; names fixed, bodies against each engine's own helpers)

```rust
#[test] fn the_quiz_tells_the_sim_its_right_key() { /* open question: Some(Key(round.correct)); reveal: None */ }
#[test] fn preisfrage_tells_the_sim_the_price() { /* open article: Some(Cents(article.cents)) */ }
#[test] fn a_tap_set_tells_the_sim_the_next_right_tap() { /* after one right tap: Tap { step: 1, pick: <the right one> } */ }
#[test] fn kopfnuss_passes_the_answer_of_what_runs() { /* Question → the quiz's key; Guest → the guest's; Hill Guess → Hundredths(estimate) for a and b only */ }
```

- [ ] **Step 2: Run, expect FAIL** — `cargo test -p mediagram-game --lib tells_the_sim`.
- [ ] **Step 3: Implement** per the Interfaces.
- [ ] **Step 4: Run** `cargo test -p mediagram-game --lib`. Expected: all pass.
- [ ] **Step 5: Commit** `feat(game): every show game can tell the simulation its right answer`

### Task 4: The sim's table

**Files:**
- Create: `src/kopfnuss_sim/mod.rs`, `src/kopfnuss_sim/table.rs`, `src/kopfnuss_sim/table_tests.rs`
- Modify: `src/lib.rs` (`pub mod kopfnuss_sim`)

**Interfaces:**
- Consumes: `Night` seeded (Task 1), `night_factory`.
- Produces: `pub struct Material { titles: Vec<GameTitle>, articles: ArticleList }` (`Material::bundled()` = no titles, no articles; the bin fills it).
- Produces: `pub(crate) struct Table { room: Room, now: ServerTime, phones: Vec<Seat>, tv: ConnId, board: Option<ConnId> }` with
  `fn new(material: &Material, seed: u64, board: bool) -> Self` (Room on `night_factory`, a TV connected),
  `fn join(&mut self, name: &str) -> usize` (a phone `Hello`, keeps its token for reconnects),
  `fn leave(&mut self, seat: usize)`, `fn rejoin(&mut self, seat: usize)`,
  `fn act(&mut self, seat: usize, action: Action)`,
  `fn phone(&self, seat: usize) -> Option<PhoneView>`, `fn tv(&self) -> Option<TvView>`, `fn board_screen(&self) -> Option<BoardScreen>`,
  `fn step(&mut self, ms: ServerTime)` (room ticks in 100 ms steps), `fn answer(&self, seat: usize) -> Option<SimAnswer>`.
  Views are read typed through `view_for`, never encoded to JSON.

- [ ] **Step 1: Write the failing test**

```rust
#[test] fn three_phones_start_kopfnuss_and_reach_its_first_step() {
    // Table::new(&Material::bundled(), 1, false); join Ana, Ben, Cem; Ana configures Kopfnuss and starts;
    // step until the TV view is a Kopfnuss scene; assert every phone has a screen
}
```

- [ ] **Step 2: Run, expect FAIL** — `cargo test -p mediagram-game --lib kopfnuss_sim`.
- [ ] **Step 3: Implement** per the Interfaces, through `Room::connect`, `handle_msg` and `tick`.
- [ ] **Step 4: Run** the same. Expected: PASS.
- [ ] **Step 5: Commit** `feat(game): a simulated table plays the real room on its own clock`

### Task 5: The bots

**Files:**
- Create: `src/kopfnuss_sim/bot.rs` (kinds, timing, the decision), `src/kopfnuss_sim/screens.rs` (each screen kind to its possible actions), `src/kopfnuss_sim/power.rs` (power plays like people), tests beside each

**Interfaces:**
- Produces: `pub enum BotKind { Sharp, Average, Weak, Sleepy, Leaver, Latecomer, Fumbler, Chaos, Silent }` with hit rates 0.75 / 0.5 / 0.25 (Sleepy, Leaver, Latecomer, Fumbler as Average) and answer delays 1–4 s / 2–8 s / 4–12 s; a Weak bot lets about one in five clocks run out.
- Produces: `pub(crate) struct Bot { kind: BotKind, rng: StdRng, .. }`, `fn decide(&mut self, view: &PhoneView, answer: Option<SimAnswer>, public: &Public, now: ServerTime) -> Option<(ServerTime, Action)>` (an action and when to send it, once per new screen); `Public` = the standings and the hill's steps as the TV shows them.
- Screens: answer keys (`Choice`), the price keypad (`GuessPrice`), the estimate keypad (`Estimate`), the tap sets (`SetTap`), Letztes Wort's buzzer and host desk, the lobby (the leader configures Kopfnuss and starts), the final screen (nothing). Right with the kind's rate when `answer` is given; at random otherwise; a self-judging screen ("Richtig"/"Falsch") judges right at the rate; a Letztes Wort host judges a buzzed answer right at the buzzer's rate.
- The drawing board, when it joins: it does what its screen asks of the board during Kritzelei (the drawer's turn and a few strokes while drawing is asked for), at Average speed.
- Power plays: at a vote keep with probability 1/3, 2/3 from step 10 of the show on; else throw at the leader by points (the next highest when the bot leads). On the hill: a bot that leads throws Bremsklotz at the closest rival; any other throws Ausrutscher at the leader.
- Messy kinds: Sleepy disconnects for 60–120 s about every 20 min; Leaver leaves for good between show steps 3 and 11; Latecomer joins between steps 2 and 6; Fumbler sends each tap twice 100–200 ms apart and one tap in ten on a key that does not exist. Chaos sends a random `Choose`, `GuessPrice`, `Estimate` or `SetTap` every 0.5–3 s whatever its screen shows, never lobby or settings actions. Silent sends nothing after joining.

- [ ] **Step 1: Write the failing tests**

```rust
#[test] fn a_sharp_bot_is_right_three_times_in_four() { /* 2_000 fresh Choice screens with Key(2): 0.70 < share of 2 < 0.80 */ }
#[test] fn a_weak_bot_is_slow_and_sometimes_silent() { /* delays within 4–12 s; 0.15 < no-answer share < 0.25 */ }
#[test] fn a_bot_keeps_a_third_then_two_thirds() { /* vote target screens: keep share ~1/3 at step 3, ~2/3 at step 11 */ }
#[test] fn a_bot_throws_at_the_leader() { /* targets Ben 9_000, Cem 3_000: the throw goes to Ben; when the bot leads, to the next highest */ }
#[test] fn on_the_hill_the_leader_brakes_and_the_rest_slip() { /* leader bot → Bremsklotz at closest rival; others → Ausrutscher at leader */ }
#[test] fn a_silent_bot_never_acts() { /* any screen → None */ }
#[test] fn a_fumbler_taps_twice() { /* one decision yields two actions 100–200 ms apart */ }
```

- [ ] **Step 2: Run, expect FAIL** — `cargo test -p mediagram-game --lib kopfnuss_sim`.
- [ ] **Step 3: Implement** per the Interfaces.
- [ ] **Step 4: Run** the same. Expected: PASS.
- [ ] **Step 5: Commit** `feat(game): simulation bots that play every show screen like people`

### Task 6: A whole show, watched

**Files:**
- Create: `src/kopfnuss_sim/show.rs` (setup by mix, the run loop), `src/kopfnuss_sim/watch.rs` (step timing, stuck, rule checks, the hill's figures), `src/kopfnuss_sim/show_tests.rs`

**Interfaces:**
- Produces: `pub enum Mix { Normal, Messy, Chaos }` — Normal: each bot Sharp, Average or Weak; Messy: each from all seven non-chaos kinds, at least one Sharp/Average/Weak; Chaos: one Chaos and one Silent (one of them at 2–3 players), the rest Normal. The board joins in half the shows, by seed.
- Produces: `pub struct ShowSetup { seed: u64, players: usize, mix: Mix, material: Material, log: bool }`, `pub fn play_show(setup: &ShowSetup) -> ShowRecord`.
- Produces: `pub struct ShowRecord { seed, players, mix, end: End, minutes: f64, steps: Vec<StepRecord>, totals: Vec<i32>, before_hill: Vec<i32>, hill: Option<HillRecord>, broken: Vec<String>, log: Vec<String> }`; `pub enum End { Ceremony, Stuck { step: String, scene: String }, Crash(String) }`; `StepRecord { title, minutes, fell_out: Option<String> }`; `HillRecord { rounds, guesses, critical_hits, kept, thrown, winner_start_rank }`.
- Stuck: nothing on the TV or any phone changed for 10 minutes of sim time (every real clock in the show is shorter), or the show passes 6 hours. Crash: `catch_unwind` around the whole show. Broken rules: a connected phone without a screen; a ranking at the end missing a seated player or placing one twice; the hill ending without anyone on its top step; points moving while the hill runs.
- With `log`, every bot's screen and action goes to `log` for a replay.

- [ ] **Step 1: Write the failing tests**

```rust
#[test] fn a_normal_table_reaches_the_ceremony() { /* seeds 1..=3, 4 players, Normal: End::Ceremony, broken empty, 14 steps recorded */ }
#[test] fn a_messy_table_reaches_the_ceremony() { /* seeds 1..=3, 6 players, Messy: Ceremony, broken empty */ }
#[test] fn a_chaos_table_reaches_the_ceremony() { /* seeds 1..=3, 5 players, Chaos: Ceremony, broken empty */ }
#[test] fn the_same_seed_plays_the_same_show() { /* play_show twice with seed 9: identical records, logs included */ }
#[test] fn missing_material_falls_out_and_the_show_goes_on() { /* bundled material, no board: Poster-Raten, Preisfrage, Kritzelei fell_out with a reason; Ceremony */ }
#[test] fn a_panic_is_caught_with_its_seed() { /* a test-only hook that panics inside one step: End::Crash, seed kept */ }
```

- [ ] **Step 2: Run, expect FAIL** — `cargo test -p mediagram-game --lib kopfnuss_sim::show`.
- [ ] **Step 3: Implement** per the Interfaces.
- [ ] **Step 4: Run** the same. Whatever stuck show, crash or broken rule appears is a finding: handle it as Task 8 says, then rerun. Expected at the end: PASS.
- [ ] **Step 5: Commit** `feat(game): a simulated show runs lobby to ceremony and is watched for dead ends`

### Task 7: The report and the `kopfnuss-sim` command

**Files:**
- Create: `src/kopfnuss_sim/report.rs`, `src/kopfnuss_sim/report_tests.rs`, `src/bin/kopfnuss-sim.rs`
- Create: `src/material_files.rs` (move `load_titles` and `load_articles` out of `src/bin/game-night-dev.rs`, which then uses them)

**Interfaces:**
- Produces: `pub fn report(records: &[ShowRecord]) -> String` — per player count and mix: shows finished / stuck / crashed; minutes for the evening and each step (median, 90th percentile, longest) and which steps fell out and why; final totals, the share from questions, guest rounds and Stammpublikum, the gap between first and last before Gipfelsturm; Gipfelsturm's rounds, guessings, critical hits, power plays kept and thrown, and the winner's start rank; then every stuck show, crash and broken rule with its seed.
- The command: `cargo run --release -p mediagram-game --bin kopfnuss-sim -- [--shows 200] [--players 2,4,6,8] [--mix normal|messy|chaos|all] [--titles <file>] [--articles <dir>] [--tempo normal|relaxed|speedrun] [--replay <seed> --players N --mix M]`. `--replay` prints that show's log.

- [ ] **Step 1: Write the failing tests**

```rust
#[test] fn the_report_counts_and_ranks() { /* three hand-made records (2 Ceremony, 1 Stuck): "2 of 3 finished", the stuck seed listed, median and 90th percentile of [30, 40, 90] minutes = 40 and 90 */ }
#[test] fn the_median_and_percentile_of_one_show_are_that_show() { /* [55] → 55, 55 */ }
```

- [ ] **Step 2: Run, expect FAIL** — `cargo test -p mediagram-game --lib kopfnuss_sim::report`.
- [ ] **Step 3: Implement** per the Interfaces; the bin parses its flags like `nachtwache-sim.rs` does.
- [ ] **Step 4: Run** the tests, then `cargo run --release -p mediagram-game --bin kopfnuss-sim -- --shows 20 --mix all`. Expected: PASS, and a report printed.
- [ ] **Step 5: Commit** `feat(game): kopfnuss-sim reports finished shows, length, points and Gipfelsturm`

### Task 8: Run it for real and fix what it finds

**Files:** whatever the findings touch, each with its test.

- [ ] **Step 1:** `cargo run --release -p mediagram-game --bin kopfnuss-sim -- --shows 300 --players 2,3,4,6,8 --mix all --titles <the dev host's titles file> --articles <its article folder>` (the paths `scripts/` or the funstation setup uses; without them the run skips those steps, which is a finding of its own only if the show then breaks). Save the report to the scratchpad.
- [ ] **Step 2:** For every stuck show, crash and broken rule: `--replay <seed>`, find the cause, and sort it. A plain bug: a test that reproduces it fails first, then the fix, then the suite. A fix that changes how a game plays (a new clock, a different rule): stop and bring the user the finding, a proposal and an example, as the Global Constraints say; build it only after their word.
- [ ] **Step 3:** Rerun Step 1 until it reports no stuck show, crash or broken rule. Expected: every show of every mix at the ceremony.
- [ ] **Step 4:** Commit each fix on its own: `fix(game): <what a player saw>`.

### Task 9: Version, changelog, full check

- [ ] **Step 1:** Bump Spieltisch to 0.220.0 by pattern in the five manifests; `cargo check -p mediagram-game` refreshes `Cargo.lock`.
- [ ] **Step 2:** Changelog `## 0.220.0 (Spieltisch) — Kopfnuss simulation`: the command and what it reports; Letztes Wort's host clock; every fix from Task 8.
- [ ] **Step 3: Run** `cargo test -p mediagram-game`, `cargo test -p spieltisch-core`, `cargo clippy -p mediagram-game --tests`, client `bun test`. Expected: all pass, apart from the line-limit test on files this branch did not touch (ledger them).
- [ ] **Step 4: Commit** `chore(game): Spieltisch 0.220.0`
