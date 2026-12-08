# Gleich und Gleich and Der Reihe nach Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Two new games in the Spieltisch lobby, Gleich und Gleich and Der Reihe nach: every player solves a tap task on their own phone, the TV waits and then reveals the solution and the scores.

**Architecture:** One small engine, `tap_set`, plays a list of sets through Announce → Play → Solution → Scores and knows two kinds of set (two topics, an order). Each game is a thin module with its pack, its rule tests and its catalogue entry, like `spruchreif.rs` beside the quiz. The host builds every phone's view per player; the client gets one phone screen and one TV screen for both games.

**Tech Stack:** Rust (`crates/mediagram-game`: serde, rand, ts-rs bindings that `cargo test` regenerates into `client/src/protocol/`), React + TypeScript (`crates/mediagram-game/client`: `bun test`, `tsc`), the question editor (`crates/mediagram-game/tools/question-editor`: plain JS on Bun).

**Spec:** `docs/superpowers/specs/2026-12-08-gleich-und-gleich-and-der-reihe-nach-design.md`

## Global Constraints

- On-screen names: "Gleich und Gleich", "Der Reihe nach". Lines, verbatim: "Wohin gehört das?", "Was war zuerst?", "Wie geht der Satz?", "Gleich geht's los", "Fertig." with "Schau zum Fernseher.", "6 von 8", "2 von 5".
- Gleich und Gleich: 8 names a set, 3 to 5 per topic. Der Reihe nach: 5 items. Play time 45 s at normal tempo; the lobby's tempo stretches only this clock. 3, 5 or 8 sets by the lobby's length. 1 to 8 players.
- Points: 125 per name under its right topic; 200 per item of the longest run of tapped items that stand in the right order compared with each other. No points for speed, no power plays.
- Before the solution stage no message to a phone holds anything that tells right from wrong, and no message to the TV holds anything a player tapped. This is about what is sent, not what is drawn.
- Every tap is final. No pairing, dragging, "Fertig" key or undo. No bumper, host lines, new sounds, poster art, or hosting inside Kopfnuss.
- Player-facing text is German. Code, comments, test names and commit messages are English, name no plan, task or phase, and commits are conventional without AI references.
- Code files stay under 200 lines. Never run `cargo fmt` on the game crates.
- Spieltisch version 0.214.0 in all five manifests (0.213.0 belongs to `feat/kritzelei-turn-start`, which is not merged).
- Work happens in the worktree `~/Workspace/mediagram-tap-sets` on `feat/gleich-und-gleich-der-reihe-nach`, cut from `main`. No push, merge, release or install: those are the user's call.
- Until Task 7 puts the games into the catalogue the new Rust code is used by tests only, so `cargo clippy` calls it unused; from Task 7 on `cargo clippy --all-targets -- -D warnings` must be clean.
- A shell hook refuses commands that name `node_modules`, `dist`, `build`, `vendor` or `target` as paths: put such a command in a script file and run that.
- `scripts/check.sh` stops on `main` at `cargo audit` (serde_json advisories, known). Run its other steps one by one.

## Review Focus

1. A second tap leaves the phone before the next screen has arrived: it must not place the next name unseen. (Task 2 `a_second_tap_for_the_same_step_is_ignored`, Task 6 `mayTap`.)
2. A tap arrives after the time is up: dropped without an error on the phone. (Task 2, first test.)
3. Nobody plays a set (every phone asleep, or a set opens to an empty room): the game runs on to its end, no panic, no hang. (Task 2 `a_set_nobody_plays_runs_through`.)
4. Kids mode with fewer marked sets than the game is long, after sets were unmarked in the editor: a shorter game, never an unmarked set. (Task 4 `kids_mode_never_falls_back_to_unmarked_sets`.)
5. A set saved in the editor with a wrong count or a doubled name: "Prüfen" fails and names the set. (Tasks 4 and 5: every rule test's message carries the set's key.)

## File Map

| File (under `crates/mediagram-game/`) | Holds |
|---|---|
| `src/tap_set_rules.rs` | `Task`, `Body`, `Sheet`; dealing, accepting a tap, counting and paying |
| `src/tap_set_config.rs` | `TapSetConfig` with tempo and length |
| `src/tap_set.rs` | `TapSetGame`: stages, taps, the clock, `impl Game` |
| `src/tap_set_views.rs` | what each phone and the TV get per stage |
| `src/protocol_tap_set.rs` | the wire types of both screens |
| `src/tap_set_draw.rs` | `PackSet` and the night's draw from a pack |
| `src/gleich_und_gleich.rs`, `src/der_reihe_nach.rs` | pack type, rule tests, catalogue entry |
| `questions/gleich-und-gleich.json`, `questions/der-reihe-nach.json` | the sets |
| `client/src/ui/tap-set.ts` | clock text, tap guard, time share |
| `client/src/phone/PhoneTapSet.tsx`, `client/src/phone/tap-set-phone.css` | the phone screen |
| `client/src/tv/TvTapSet.tsx`, `client/src/tv/tap-set/tap-set.css` | the TV screen |
| `tools/question-editor/set-form.js` | the editor's form for one set |

Each Rust file gets its tests beside it as `<name>_tests.rs`, bound with `#[cfg(test)] #[path = "…"] mod tests;` like the other modules, and its `mod` line in `src/lib.rs` beside the Letztes Wort modules.

## Before Task 1

- [ ] Create the worktree and branch named above from `main`; run `bun install` in `crates/mediagram-game/client`.
- [ ] Baseline: `cargo test -p mediagram-game --lib` and, in the client, `bun run typecheck && bun test`. Expected: both green. A red baseline is reported before anything is built.
- [ ] Copy this plan and the spec (both untracked in the main checkout) into the worktree and commit them: `docs: design and build plan for Gleich und Gleich and Der Reihe nach`.

---

### Task 1: Rules: dealing, taps, counting

**Files:**
- Create: `src/tap_set_rules.rs`, `src/tap_set_rules_tests.rs`
- Modify: `src/lib.rs`

**Interfaces:**
- Produces:

```rust
/// One set as the game plays it, whichever round it comes from.
pub(crate) struct Task { pub title: &'static str, pub line: &'static str, pub body: Body }
pub(crate) enum Body {
    /// Every name with the topic it belongs to: 0 the left one, 1 the right one.
    Topics { topics: [String; 2], names: Vec<(String, u8)> },
    /// Text and reveal note of every item, in the right order.
    Order { items: Vec<(String, String)> },
}
impl Body { pub(crate) fn len(&self) -> usize }
/// One player's set. Topics: `order[step]` is the name shown at that step, `taps[step]` the topic picked.
/// Order: `order[slot]` is the item lying at that slot (its place in the right order), `taps[n]` the slot tapped n-th.
pub(crate) struct Sheet { pub order: Vec<u8>, pub taps: Vec<u8> }
impl Sheet { pub(crate) fn done(&self) -> bool }
pub(crate) fn deal(body: &Body, rng: &mut impl Rng) -> Sheet;
pub(crate) fn accepts(body: &Body, sheet: &Sheet, step: u8, pick: u8) -> bool;
pub(crate) fn right(body: &Body, sheet: &Sheet) -> u8;
pub(crate) fn longest_run(ranks: &[u8]) -> u8;
pub(crate) fn points(body: &Body, right: u8) -> u32;
```

- [ ] **Step 1: Write the failing tests** in `src/tap_set_rules_tests.rs` (the module is `pub(crate) mod tests`, later tasks reuse the two fixtures)

```rust
/// Names N0..N7: N0, N1, N2 belong left, the other five right.
pub(crate) fn topics() -> Body {
    let names = (0..8).map(|i| (format!("N{i}"), u8::from(i > 2))).collect();
    Body::Topics { topics: ["Links".into(), "Rechts".into()], names }
}
/// Items I0..I4 in the right order, with the notes 1900..1904.
pub(crate) fn order() -> Body {
    Body::Order { items: (0..5).map(|i| (format!("I{i}"), format!("190{i}"))).collect() }
}

#[test]
fn the_longest_run_counts_items_in_order_compared_with_each_other() {
    let runs = [&[1, 2, 3, 4, 0][..], &[0, 1, 2, 3, 4], &[4, 3, 2, 1, 0], &[2, 0, 1], &[3], &[]].map(longest_run);
    assert_eq!(runs, [4, 5, 1, 2, 1, 0]);
}

#[test]
fn an_order_pays_200_per_item_of_its_longest_run() {
    // right order I0 I1 I2 I3 I4, tapped I1 I2 I3 I4 I0
    let sheet = Sheet { order: vec![1, 2, 3, 4, 0], taps: vec![0, 1, 2, 3, 4] };
    assert_eq!((right(&order(), &sheet), points(&order(), 4)), (4, 800));
}

#[test]
fn a_name_pays_125_under_its_topic_and_nothing_unplaced() {
    // shown N6, N0, N3 first: placed right, right, wrong; five names never placed
    let sheet = Sheet { order: vec![6, 0, 3, 1, 2, 4, 5, 7], taps: vec![1, 0, 0] };
    assert_eq!((right(&topics(), &sheet), points(&topics(), 2)), (2, 250));
}

#[test]
fn every_deal_shows_all_entries_differs_between_players_and_never_lies_solved() {
    let mut rng = StdRng::seed_from_u64(7);
    for body in [topics(), order()] {
        let deals: Vec<Vec<u8>> = (0..300).map(|_| deal(&body, &mut rng).order).collect();
        assert!(deals.iter().any(|d| *d != deals[0]));
        for mut d in deals {
            assert!(!matches!(body, Body::Order { .. }) || d != [0, 1, 2, 3, 4]);
            d.sort_unstable();
            assert_eq!(d, (0..body.len() as u8).collect::<Vec<_>>());
        }
    }
}

#[test]
fn only_the_next_step_with_a_free_pick_is_accepted() {
    let t = Sheet { order: (0..8).collect(), taps: vec![0] };
    let on = |step, pick| accepts(&topics(), &t, step, pick);
    assert_eq!([on(1, 1), on(0, 1), on(2, 0), on(1, 2)], [true, false, false, false]);
    let o = Sheet { order: vec![1, 2, 3, 4, 0], taps: vec![3] };
    let on = |step, pick| accepts(&order(), &o, step, pick);
    assert_eq!([on(1, 0), on(1, 3), on(1, 5)], [true, false, false]);
    let full = Sheet { order: vec![1, 2, 3, 4, 0], taps: vec![0, 1, 2, 3, 4] };
    assert!(!accepts(&order(), &full, 5, 0));
}
```

- [ ] **Step 2: Run them and watch them fail**

Run: `cargo test -p mediagram-game --lib -- tap_set_rules::`
Expected: does not compile, `tap_set_rules` has none of these items.

- [ ] **Step 3: Implement the interface above in `src/tap_set_rules.rs`**

`longest_run` is the longest strictly rising subsequence. `deal` shuffles `0..len` and, for an order, shuffles again while it equals the right order. `points` is `right × (1000 / len)`.

- [ ] **Step 4: Run them again.** Expected: 5 passed.

- [ ] **Step 5: Commit** `feat(game): rules for the phone tap sets`

---

### Task 2: The game: stages, taps, the clock

**Files:**
- Create: `src/tap_set_config.rs`, `src/tap_set.rs`, `src/tap_set_tests.rs`
- Modify: `src/protocol_client.rs` (new action), `src/lib.rs`, `src/game_length_tests.rs` (`counts`), `src/game_speed_tests.rs` (`clocks`)

**Interfaces:**
- Consumes: Task 1's `Task`, `Sheet`, `deal`, `accepts`, `right`, `points`.
- Produces:

```rust
// protocol_client.rs, in `Action`:
/// One tap on a `PhoneScreen::TapSet`: `step` is how many taps this player's set already holds,
/// `pick` the topic (0 or 1) or the slot of the tapped item.
SetTap { step: u8, pick: u8 },

// tap_set_config.rs
pub struct TapSetConfig { pub sets: usize, pub announce_ms: ServerTime, pub play_ms: ServerTime,
    pub solution_ms: ServerTime, pub score_step_ms: ServerTime, pub scores_hold_ms: ServerTime }
// Default: 5, 4_000, 45_000, 6_000, 1_500, 4_000
impl TapSetConfig { pub fn at(self, speed: GameSpeed) -> Self; pub fn sized(self, length: GameLength) -> Self }

// tap_set.rs
pub(crate) enum Stage { Announce { opens_at: ServerTime }, Play { opens_at: ServerTime, closes_at: ServerTime },
    Solution { ends_at: ServerTime }, Scores { shown: usize, next_at: ServerTime }, Final }
/// One player's result of the current set.
pub(crate) struct Row { pub player: PlayerId, pub right: u8, pub points: u32 }
pub struct TapSetGame { pub(crate) cfg: TapSetConfig, pub(crate) tasks: Vec<Task>, pub(crate) index: usize,
    pub(crate) stage: Stage, pub(crate) playing: BTreeSet<PlayerId>, pub(crate) sheets: BTreeMap<PlayerId, Sheet>,
    pub(crate) rows: Vec<Row>, pub(crate) totals: BTreeMap<PlayerId, u32>, rng: StdRng }
impl TapSetGame {
    pub(crate) fn new(cfg: TapSetConfig, tasks: Vec<Task>, players: &[Player], now: ServerTime, rng: StdRng) -> Self;
    pub(crate) fn task(&self) -> Option<&Task>;
    pub(crate) fn tap(&mut self, player: PlayerId, step: u8, pick: u8) -> Result<(), ActionError>;
    pub(crate) fn tick(&mut self, players: &mut [Player], now: ServerTime);
}
```

Behaviour the tests pin: a set is played by whoever is connected when it is announced (`playing`, each with a dealt `Sheet`). `tap` works only in `Play`, only for a player in `playing`, only when `accepts` says so; everything else is `ActionError::Ignored`. `Play` ends at `closes_at` or as soon as no connected player in `playing` is unfinished. Then `rows` are built, fewest right first, equal counts in seat order. When `Solution` ends the first row counts at once; every further row `score_step_ms` later; the last row stays `scores_hold_ms`. A row counts when it is shown: its points go to `totals` and to the player's `score` then, not before. After the last set comes `Final`. `new` with no tasks starts in `Final`.

- [ ] **Step 1: Write the failing tests** in `src/tap_set_tests.rs`

Fixture `Table { game, players, now }`: `Table::new(n)` seats players 1..=n (all connected, `Player::for_test`) with the tasks `[topics, order]` built from Task 1's fixtures, `TapSetConfig { sets: 2, ..Default::default() }` and `StdRng::seed_from_u64(1)`. `at(ms)` sets `now` and ticks. `tap(player, step, pick)` calls `game.tap`. `finish(player, right)` taps the whole current set so that exactly `right` count (topics: the first `right` names shown go under their own topic, the rest under the other; order: the items `right..5` in falling order, then `0..right` rising; `right` 0 taps nothing). `connect(player, on)` flips a player's connection the way `Player::for_test` sets it. `restart()` starts a fresh game with the table as it is now, at time 0. `next_set()` runs the clock to the moment the next set's play opens, `play_out()` until `Final`. `scores()` gives the players' `score` in seat order.

```rust
#[test]
fn a_set_is_announced_played_for_45_seconds_then_solved() {
    let mut t = Table::new(3);
    assert_eq!(t.game.stage, Stage::Announce { opens_at: 4_000.0 });
    assert_eq!(t.tap(1, 0, 0), Err(ActionError::Ignored));
    t.at(4_000.0);
    assert_eq!(t.game.stage, Stage::Play { opens_at: 4_000.0, closes_at: 49_000.0 });
    t.at(48_999.0);
    assert!(matches!(t.game.stage, Stage::Play { .. }));
    t.at(49_000.0);
    assert_eq!(t.game.stage, Stage::Solution { ends_at: 55_000.0 });
    assert_eq!(t.tap(1, 0, 0), Err(ActionError::Ignored)); // late taps are dropped without a message
}

#[test]
fn the_set_closes_early_once_every_connected_player_is_done() {
    let mut t = Table::new(3);
    t.at(4_000.0);
    t.connect(3, false);
    t.finish(1, 8);
    t.at(9_000.0);
    assert!(matches!(t.game.stage, Stage::Play { .. }));
    t.finish(2, 8);
    t.at(10_000.0);
    assert_eq!(t.game.stage, Stage::Solution { ends_at: 16_000.0 });
}

#[test]
fn a_second_tap_for_the_same_step_is_ignored() {
    let mut t = Table::new(1);
    t.at(4_000.0);
    assert_eq!([t.tap(1, 0, 0), t.tap(1, 0, 1)], [Ok(()), Err(ActionError::Ignored)]);
    assert_eq!(t.game.sheets[&1].taps, [0]);
}

#[test]
fn a_player_who_drops_and_returns_keeps_their_taps() {
    let mut t = Table::new(2);
    t.at(4_000.0);
    for step in 0..3 { t.tap(1, step, 0).unwrap(); }
    t.connect(1, false);
    t.at(5_000.0);
    t.connect(1, true);
    assert_eq!(t.tap(1, 3, 1), Ok(()));
    assert_eq!(t.game.sheets[&1].taps.len(), 4);
}

#[test]
fn scores_count_row_by_row_fewest_right_first_then_the_next_set_is_announced() {
    let mut t = Table::new(3);
    t.at(4_000.0);
    t.finish(1, 5); t.finish(2, 2); t.finish(3, 2);
    t.at(10_000.0);
    assert_eq!(t.scores(), [0, 0, 0]);
    t.at(16_000.0);
    assert_eq!((t.game.stage, t.scores()), (Stage::Scores { shown: 1, next_at: 17_500.0 }, vec![0, 250, 0]));
    t.at(17_500.0);
    assert_eq!(t.scores(), [0, 250, 250]);
    t.at(19_000.0);
    assert_eq!((t.game.stage, t.scores()), (Stage::Scores { shown: 3, next_at: 23_000.0 }, vec![625, 250, 250]));
    t.at(23_000.0);
    assert_eq!((t.game.index, t.game.stage), (1, Stage::Announce { opens_at: 27_000.0 }));
}

#[test]
fn the_last_set_ends_the_game() {
    let mut t = Table::new(1);
    t.play_out();
    assert_eq!(t.game.stage, Stage::Final);
    assert_eq!(t.tap(1, 0, 0), Err(ActionError::Ignored));
}

#[test]
fn a_player_who_joins_mid_set_sits_it_out_and_plays_the_next() {
    let mut t = Table::new(2);
    t.connect(2, false);
    t.restart(); // announced with only player 1 at the table
    t.at(4_000.0);
    t.connect(2, true);
    assert_eq!(t.tap(2, 0, 0), Err(ActionError::Ignored));
    t.next_set();
    assert_eq!(t.tap(2, 0, 0), Ok(()));
}

#[test]
fn a_set_nobody_plays_runs_through() {
    let mut t = Table::new(1);
    t.connect(1, false);
    t.restart();
    t.play_out();
    assert_eq!((t.game.stage, t.scores()), (Stage::Final, vec![0]));
}

#[test]
fn length_gives_three_five_or_eight_sets_and_tempo_stretches_only_the_play_time() {
    let cfg = TapSetConfig::default;
    assert_eq!([Short, Normal, Long].map(|l| cfg().sized(l).sets), [3, 5, 8]);
    assert_eq!([Relaxed, Normal, Speedrun].map(|s| cfg().at(s).play_ms), [90_000.0, 45_000.0, 22_500.0]);
    assert_eq!(cfg().at(Relaxed).announce_ms, 4_000.0);
}
```

Also add `TapSetConfig::default().sized(length).sets` to `counts` in `game_length_tests.rs` and `TapSetConfig::default().at(speed).play_ms` to `clocks` in `game_speed_tests.rs`.

- [ ] **Step 2: Run and watch them fail**

Run: `cargo test -p mediagram-game --lib -- tap_set::`
Expected: does not compile, `tap_set` is missing.

- [ ] **Step 3: Implement** `TapSetConfig`, `Action::SetTap` and `TapSetGame` with the inherent methods above. If `tap_set.rs` would pass 200 lines, `tick` and the row building move to `src/tap_set_flow.rs`.

- [ ] **Step 4: Run** `cargo test -p mediagram-game --lib -- tap_set game_length game_speed`. Expected: all pass; `client/src/protocol/Action.ts` now holds `set_tap`.

- [ ] **Step 5: Commit** `feat(game): stages and clock of the phone tap sets`

---

### Task 3: Wire types and what each screen gets

**Files:**
- Create: `src/protocol_tap_set.rs`, `src/tap_set_views.rs`, `src/tap_set_views_tests.rs`
- Modify: `src/protocol.rs` (`pub use`), `src/lib.rs`

**Interfaces:**
- Consumes: Task 2's `TapSetGame` and `Stage`.
- Produces (all `Serialize, Deserialize, TS`, `#[ts(export)]`, enums `rename_all = "snake_case"`):

```rust
pub struct TapSetScene { pub title: String, pub task: String, /* 1-based */ pub round: u8, pub rounds: u8,
    /// Gleich und Gleich's two topics; none in Der Reihe nach.
    pub topics: Option<[String; 2]>, pub stage: TapSetStage }
#[serde(tag = "stage")]
pub enum TapSetStage {
    Announce { opens_at: ServerTime },
    /// Who plays and who is done, never what anyone tapped.
    Play { opens_at: ServerTime, closes_at: ServerTime, playing: Vec<PlayerId>, done: Vec<PlayerId> },
    Solution { solution: TapSetSolution },
    /// The rows shown so far, fewest right first; `of` rows in all.
    Scores { solution: TapSetSolution, rows: Vec<TapSetRow>, of: u8 },
    Final,
}
#[serde(tag = "kind")]
pub enum TapSetSolution { Topics { names: [Vec<String>; 2] }, Order { items: Vec<TapSetItem> } }
pub struct TapSetItem { pub text: String, pub note: String }
pub struct TapSetRow { pub player: PlayerId, pub right: u8, pub of: u8, pub points: u32 }
#[serde(tag = "view")]
pub enum TapSetPhone {
    Wait { title: String, text: String },
    /// One name and a key per topic.
    Topics { title: String, task: String, opens_at: ServerTime, closes_at: ServerTime, step: u8, of: u8,
        name: String, topics: [String; 2] },
    /// Every item in this player's order; `taken[slot]` is the number that slot was given, from 1.
    Order { title: String, task: String, opens_at: ServerTime, closes_at: ServerTime, step: u8, of: u8,
        items: Vec<String>, taken: Vec<Option<u8>> },
}
impl TapSetGame { pub(crate) fn phone(&self, player: PlayerId) -> TapSetPhone; pub(crate) fn scene(&self) -> TapSetScene }
```

What a phone gets:

| When | `TapSetPhone` |
|---|---|
| not in `playing` | `Wait { "<title> läuft", "Beim nächsten Satz bist du dabei." }` |
| Announce | `Wait { <title>, "Gleich geht's los" }` |
| Play, taps left | `Topics` or `Order` |
| Play done, Solution, Scores before the own row | `Wait { "Fertig.", "Schau zum Fernseher." }`; with taps missing after the close `"Zeit um."` as title |
| Scores from the own row on | `Wait { "5 von 8", "625 Punkte" }` with the row's numbers |
| Final | `Wait` with empty strings (the room shows the place instead) |

- [ ] **Step 1: Write the failing tests** in `src/tap_set_views_tests.rs` (they use Task 2's `Table`)

```rust
fn wire<T: serde::Serialize>(v: &T) -> String { serde_json::to_string(v).unwrap() }

#[test]
fn a_phone_gets_one_name_at_a_time_and_never_its_topic() {
    let mut t = Table::new(2);
    t.at(4_000.0);
    let TapSetPhone::Topics { step, of, topics, .. } = t.game.phone(1) else { panic!() };
    assert_eq!((step, of, topics), (0, 8, ["Links".to_string(), "Rechts".to_string()]));
    assert_eq!(wire(&t.game.phone(1)).matches("\"N").count(), 1);
    t.tap(1, 0, 0).unwrap();
    assert!(matches!(t.game.phone(1), TapSetPhone::Topics { step: 1, .. }));
}

#[test]
fn an_order_reaches_the_phone_shuffled_numbered_as_tapped_and_without_notes() {
    let mut t = Table::new(1);
    t.next_set();
    t.tap(1, 0, 3).unwrap();
    let TapSetPhone::Order { items, taken, step, of, .. } = t.game.phone(1) else { panic!() };
    assert_ne!(items, ["I0", "I1", "I2", "I3", "I4"]);
    assert_eq!((taken, step, of), (vec![None, None, None, Some(1), None], 1, 5));
    assert!(!wire(&t.game.phone(1)).contains("\"190"));
}

#[test]
fn the_tv_shows_who_is_done_and_nothing_of_the_set_until_the_solution() {
    let mut t = Table::new(2);
    assert!(!wire(&t.game.scene()).contains("\"N"));
    t.at(4_000.0);
    t.finish(2, 3);
    let scene = t.game.scene();
    assert_eq!((scene.title.as_str(), scene.task.as_str(), scene.round, scene.rounds), ("Gleich und Gleich", "Wohin gehört das?", 1, 2));
    let TapSetStage::Play { playing, done, .. } = &scene.stage else { panic!() };
    assert_eq!((playing, done), (&vec![1, 2], &vec![2]));
    assert!(!wire(&scene).contains("\"N"));
}

#[test]
fn the_solution_names_each_topics_names_and_an_orders_items_with_their_notes() {
    let mut t = Table::new(1);
    t.at(4_000.0); t.at(49_000.0);
    let TapSetStage::Solution { solution: TapSetSolution::Topics { names } } = t.game.scene().stage else { panic!() };
    assert_eq!((names[0].len(), names[1].len(), names[0][0].as_str()), (3, 5, "N0"));
    t.next_set(); t.at(t.now + 45_000.0);
    let TapSetStage::Solution { solution: TapSetSolution::Order { items } } = t.game.scene().stage else { panic!() };
    assert_eq!((items[4].text.as_str(), items[4].note.as_str()), ("I4", "1904"));
}

#[test]
fn a_phone_shows_its_result_only_once_the_tv_has_shown_its_row() {
    let mut t = Table::new(2);
    t.at(4_000.0);
    t.finish(1, 5); t.finish(2, 2);
    let wait = |t: &Table, p| match t.game.phone(p) { TapSetPhone::Wait { title, text } => (title, text), _ => panic!() };
    t.at(10_000.0);
    assert_eq!(wait(&t, 1), ("Fertig.".into(), "Schau zum Fernseher.".into()));
    t.at(16_000.0); // player 2's row shows first
    assert_eq!(wait(&t, 2), ("2 von 8".into(), "250 Punkte".into()));
    assert_eq!(wait(&t, 1).0, "Fertig.");
    let TapSetStage::Scores { rows, of, .. } = t.game.scene().stage else { panic!() };
    assert_eq!((rows.len(), of, rows[0].player, rows[0].right, rows[0].of, rows[0].points), (1, 2, 2, 2, 8, 250));
    t.at(17_500.0);
    assert_eq!(wait(&t, 1), ("5 von 8".into(), "625 Punkte".into()));
}

#[test]
fn the_phone_waits_before_the_set_when_time_ran_out_and_when_sitting_out() {
    let mut t = Table::new(2);
    let wait = |t: &Table, p| match t.game.phone(p) { TapSetPhone::Wait { title, text } => (title, text), _ => panic!() };
    assert_eq!(wait(&t, 1), ("Gleich und Gleich".into(), "Gleich geht's los".into()));
    t.at(4_000.0); t.at(49_000.0);
    assert_eq!(wait(&t, 1), ("Zeit um.".into(), "Schau zum Fernseher.".into()));
    assert_eq!(wait(&t, 9), ("Gleich und Gleich läuft".into(), "Beim nächsten Satz bist du dabei.".into()));
}
```

The fixture's first task therefore carries the title "Gleich und Gleich" and the line "Wohin gehört das?".

- [ ] **Step 2: Run** `cargo test -p mediagram-game --lib -- tap_set_views::`. Expected: does not compile, the types are missing.
- [ ] **Step 3: Implement** the types and the two view methods. In `Final` the scene describes the last set.
- [ ] **Step 4: Run again.** Expected: 6 passed, and `client/src/protocol/` holds `TapSetScene.ts`, `TapSetStage.ts`, `TapSetSolution.ts`, `TapSetItem.ts`, `TapSetRow.ts`, `TapSetPhone.ts`.
- [ ] **Step 5: Commit** `feat(game): wire types and views of the phone tap sets`

---

### Task 4: The draw, and Gleich und Gleich's pack

**Files:**
- Create: `src/tap_set_draw.rs`, `src/tap_set_draw_tests.rs`, `src/gleich_und_gleich.rs`, `src/gleich_und_gleich_tests.rs`, `questions/gleich-und-gleich.json`
- Modify: `src/lib.rs`

**Interfaces:**
- Consumes: Task 1's `Task`, `Body`.
- Produces:

```rust
// tap_set_draw.rs
pub(crate) trait PackSet { fn key(&self) -> String; fn kids(&self) -> bool; fn task(&self) -> Task; }
/// A game's `count` sets in random order; in kids mode only marked ones. Sets played tonight (`used`)
/// come back only once all that fit have been played; then those start over, this game's picks excepted.
pub(crate) fn draw<'a, S: PackSet>(pack: &'a [S], count: usize, kids_only: bool, rng: &mut impl Rng,
    used: &mut HashSet<String>) -> Vec<&'a S>;

// gleich_und_gleich.rs
#[derive(Debug, Deserialize)]
pub(crate) struct TopicSet { pub topics: [String; 2], pub names: [Vec<String>; 2], #[serde(default)] pub kids: bool }
pub(crate) static SETS: LazyLock<Vec<TopicSet>>;   // include_str!("../questions/gleich-und-gleich.json")
pub(crate) const NAME: &str = "Gleich und Gleich";
impl PackSet for TopicSet   // key: "gug:{left}|{right}"; task: title NAME, line "Wohin gehört das?"
```

The pack file has one set a line, in the spacing of `questions/letztes-wort.json`:

```json
{"topics": ["DC", "Marvel"], "names": [["Batman", "Superman", "Wonder Woman"], ["Iron Man", "Thor", "Hulk", "Spider-Man", "Black Widow"]], "kids": false},
{"topics": ["Obst", "Gemüse"], "names": [["Apfel", "Banane", "Kirsche", "Birne"], ["Möhre", "Brokkoli", "Kartoffel", "Zwiebel"]], "kids": true},
```

- [ ] **Step 1: Write the failing tests**

`src/tap_set_draw_tests.rs`, over a test-only `struct Fake(&'static str, bool)` whose key is `"t:{name}"`:

| Test | Asserts |
|---|---|
| `a_game_gets_different_sets_and_marks_them_played` | 3 of 6 drawn: all different, their 3 keys in `used` |
| `played_sets_come_back_only_when_the_pack_has_run_out` | two games of 3 from 6 share none; a third game of 3 draws again and `used` then holds exactly its 3 keys of this pack |
| `running_out_forgets_only_this_pack` | a key `"lw:x"` put into `used` beforehand is still there after the pack started over |
| `kids_mode_never_falls_back_to_unmarked_sets` | pack of 2 marked and 4 unmarked, `count` 5, kids mode: exactly the 2 marked come back |
| `a_game_longer_than_the_pack_plays_every_set_once` | `count` 9 of 6: 6 different sets |

`src/gleich_und_gleich_tests.rs`, every message carrying the set's key:

| Test | Rule |
|---|---|
| `every_set_has_eight_names_three_to_five_a_topic` | counts |
| `no_name_stands_twice_in_a_set` | compared in lower case, across both topics |
| `no_two_sets_share_their_topics` | keys are unique, also with the topics swapped |
| `texts_fit_the_phone` | topic at most 18 characters, name at most 28, no single word over 13 |
| `at_least_sixteen_sets_are_marked_for_kids` | so a long kids game does not replay the same eight |
| `a_set_becomes_a_task_with_every_name_under_its_topic` | DC/Marvel example: 8 names, "Batman" with 0, "Thor" with 1, title and line as above |

- [ ] **Step 2: Run** `cargo test -p mediagram-game --lib -- tap_set_draw:: gleich_und_gleich::`. Expected: does not compile.
- [ ] **Step 3: Implement** `draw` (the shape of `letztes_wort_prompts` in `src/letztes_wort_config.rs`, with the kids filter, and forgetting only the keys of sets that fit) and `TopicSet`.
- [ ] **Step 4: Write 30 sets** into `questions/gleich-und-gleich.json`. Rules of the content: both topics are from one world, so the choice needs knowledge (two film universes, two bands, two countries' cities, two kinds of animal); no name anyone could argue into the other topic; names a German family knows without looking up; the split 3/5, 4/4 and 5/3 all occur; at least 16 sets a child of primary-school age can read and solve, marked `"kids": true`.
- [ ] **Step 5: Run again.** Expected: 11 passed.
- [ ] **Step 6: Commit** `feat(game): the night's draw and the Gleich und Gleich pack`

---

### Task 5: Der Reihe nach's pack

**Files:**
- Create: `src/der_reihe_nach.rs`, `src/der_reihe_nach_tests.rs`, `questions/der-reihe-nach.json`
- Modify: `src/lib.rs`

**Interfaces:**
- Consumes: Task 4's `PackSet`.
- Produces:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)] #[serde(rename_all = "lowercase")]
pub(crate) enum OrderKind { Events, Sentence }
#[derive(Debug, Deserialize)]
pub(crate) struct OrderSet { pub kind: OrderKind, /* in the right order */ pub items: [String; 5],
    /// An event set's five years, a year before Christ negative; a sentence has none.
    #[serde(default)] pub years: Vec<i32>, #[serde(default)] pub kids: bool }
pub(crate) static SETS: LazyLock<Vec<OrderSet>>;   // include_str!("../questions/der-reihe-nach.json")
pub(crate) const NAME: &str = "Der Reihe nach";
pub(crate) fn year_text(year: i32) -> String;      // 1969 → "1969", -44 → "44 v. Chr."
impl PackSet for OrderSet   // key: "drn:" + items joined with "|"; line "Was war zuerst?" or "Wie geht der Satz?"
```

```json
{"kind": "events", "items": ["Untergang der Titanic", "Erste Mondlandung", "Fall der Berliner Mauer", "Der Euro kommt als Bargeld", "Das erste iPhone"], "years": [1912, 1969, 1989, 2002, 2007], "kids": false},

{"kind": "sentence", "items": ["Wer anderen", "eine Grube gräbt,", "fällt", "selbst", "hinein."], "kids": true},
```

- [ ] **Step 1: Write the failing tests** in `src/der_reihe_nach_tests.rs`, every message carrying the set's key

| Test | Rule |
|---|---|
| `no_item_stands_twice_in_a_set` | compared in lower case |
| `events_carry_five_years_that_rise_from_item_to_item` | strictly rising, so no two events share a year and the written order is the right one |
| `sentences_carry_no_years` | `years` empty |
| `texts_fit_the_phone` | item at most 38 characters, no single word over 16 |
| `at_least_sixteen_sets_are_marked_for_kids` | |
| `years_read_the_german_way` | `[year_text(1969), year_text(-44)] == ["1969", "44 v. Chr."]` |
| `an_event_set_becomes_a_task_with_its_years_as_notes` | Titanic example: line "Was war zuerst?", item 0 `("Untergang der Titanic", "1912")` |
| `a_sentence_becomes_a_task_without_notes` | line "Wie geht der Satz?", every note empty |

- [ ] **Step 2: Run** `cargo test -p mediagram-game --lib -- der_reihe_nach::`. Expected: does not compile.
- [ ] **Step 3: Implement** `OrderSet`, `year_text` and its `PackSet`.
- [ ] **Step 4: Write 30 sets**: about 20 event sets, then about 10 sentence sets. Events: happenings and inventions with one undisputed year, at least two years apart within a set, checked against a second source while writing. Sentences: sayings, quotes, rhymes and song lines every German speaker can finish, cut into five parts that read right in one order only; German, at most three English song lines, none of those marked. At least 16 sets marked for kids: children's songs and rhymes, and event sets a child can reason out because the happenings lie far apart.
- [ ] **Step 5: Run again.** Expected: 8 passed.
- [ ] **Step 6: Commit** `feat(game): the Der Reihe nach pack`

---

### Task 6: The phone screen and the TV screen

**Files:**
- Create: `client/src/ui/tap-set.ts`, `client/tests/tap-set.test.ts`, `client/src/phone/PhoneTapSet.tsx`, `client/src/phone/tap-set-phone.css`, `client/src/tv/TvTapSet.tsx`, `client/src/tv/tap-set/tap-set.css`

**Interfaces:**
- Consumes: the generated `TapSetPhone`, `TapSetScene` (Task 3) and the action `{ t: "set_tap", step, pick }` (Task 2).
- Produces:

```ts
/** The time left as the phone shows it: 28_000 → "0:28". */
export function clockText(leftMs: number): string;
/** Whether a tap may go out: not while the answer to this step is still on its way. */
export function mayTap(step: number, sentStep: number | null): boolean;
/** The share of the play time left, from 1 down to 0, for the time bar. */
export function shareLeft(now: number, opensAt: number, closesAt: number): number;
export function PhoneTapSet(props: { phone: TapSetPhone; conn: Connection }): JSX.Element;
export function TvTapSet(props: { scene: TapSetScene; players: PlayerInfo[]; conn: Connection }): JSX.Element | null;
```

- [ ] **Step 1: Write the failing test** `client/tests/tap-set.test.ts`

```ts
test("the clock counts whole seconds down", () => {
  expect([28_000, 27_001, 90_000, 0, -5].map(clockText)).toEqual(["0:28", "0:28", "1:30", "0:00", "0:00"]);
});
test("no second tap goes out while the first is on its way", () => {
  expect([mayTap(3, null), mayTap(3, 3), mayTap(4, 3)]).toEqual([true, false, true]);
});
test("the time bar runs from full to empty and stays inside", () => {
  expect([4_000, 26_500, 49_000, 60_000, 0].map((now) => shareLeft(now, 4_000, 49_000))).toEqual([1, 0.5, 0, 0, 1]);
});
```

- [ ] **Step 2: Run** `bun test tests/tap-set.test.ts` in the client. Expected: fails, the module is missing.
- [ ] **Step 3: Implement `client/src/ui/tap-set.ts`** and run again. Expected: 3 pass.
- [ ] **Step 4: Build `PhoneTapSet`.** `wait` draws the plain screen (`section.screen` with `screen-title` and `screen-text`, as `Centered` in `PhoneApp.tsx`). `topics` and `order` follow the two approved mockups `~/.cache/kopfnuss-arena/gleich-und-gleich-mockup-2026-12-08/phone-two-topics.html` and `phone-sorting.html`: take every rule below `.frame` into `tap-set-phone.css` with the class names prefixed `ts-`, and the app's own `section.screen` in place of `.frame`. Keys and items are `<button>`s; a tapped item is disabled and shows its number. The count ("6 von 8") is `step + 1` of `of` for topics and `step` of `of` for the order, with `clockText` beside it, in an `aria-live="polite"` line; the time bar is `aria-hidden`. A tap sends `set_tap` with the screen's `step` and remembers that step; keys are disabled while `!mayTap(step, sent)` and once the clock has run out. The left key is blue, the right one orange, each labelled with its topic.
- [ ] **Step 5: Build `TvTapSet`** in the 2D look of `TvPreisfrage.tsx` (felt ground, display type, cream slabs, `ui/Token` for players, the clock ring of `.pf-clock`). Header: the round's name left, "Satz 2 von 5" and, while playing, the clock right. Announce: the task line large; for topics the two topics as a blue slab left and an orange slab right. Play: the same picture and a row of the playing players' tokens, dimmed until done, then with a check mark. Solution: each topic's names as chips under its slab, or the five items as numbered slabs in a column with the note at the right edge. Scores: the solution takes the left three fifths, the rows come in on the right one by one, each with token, name, "5 von 8" and the points, the newest outlined in yellow. Rows enter with one short CSS transition that `prefers-reduced-motion` switches off. `final` returns `null`. No text on the TV under 28 px at 1080p.
- [ ] **Step 6: Run** `bun run typecheck && bun test` in the client. Expected: both green.
- [ ] **Step 7: Commit** `feat(client): phone and TV screens of the phone tap sets`

---

### Task 7: Both games in the lobby

**Files:**
- Modify: `src/protocol_settings.rs` (`GameKind::GleichUndGleich`, `GameKind::DerReiheNach`, each with a one-line doc comment), `src/protocol.rs` (`PhoneScreen::TapSet { phone: TapSetPhone }`), `src/protocol_tv.rs` (`TvScene::TapSet { scene: TapSetScene }`), `src/tap_set.rs` (`impl Game`), `src/gleich_und_gleich.rs` and `src/der_reihe_nach.rs` (`ENTRY`, `start`), `src/catalogue.rs`, `src/catalogue_tests.rs`, `src/room_settings_tests.rs`, `src/tap_set_tests.rs`, `client/src/phone/PhoneApp.tsx`, `client/src/tv/TvApp.tsx`, `client/src/ui/shelf-games.ts`

**Interfaces:**
- Consumes: everything above.
- Produces: in both game modules

```rust
pub(crate) const ENTRY: CatalogueEntry = CatalogueEntry {
    // Everyone solves the set for themselves, so one player can play alone.
    name: NAME, seats: Seats::Range(1, ROOM_CAP), timed: true, sized: true,
    // The pack marks the sets children can solve; kids mode draws only those.
    kids: Kids::Plays, board: false, pads: false, needs: Need::Nothing, start,
};
fn start(night: &mut Night, ctx: &mut GameCtx, settings: &LobbySettings) -> Box<dyn Game>;
```

`start` is `TapSetConfig::default().at(settings.speed).sized(settings.length)`, one `StdRng::from_os_rng()`, `draw(&SETS, cfg.sets, settings.kids_only, &mut rng, &mut night.history())` turned into tasks, and `TapSetGame::new`. Both kinds stand in `CATALOGUE` right after `GameKind::LetztesWort`, Gleich und Gleich first. `impl Game`: `on_action` passes `Action::SetTap` to `tap` and ignores every other action; `on_tick` calls `tick`; the views wrap `phone` and `scene`; `ranking` is `Some(Ranking::by_score(players))` in `Final`, else `None`.

- [ ] **Step 1: Write the failing tests**

`src/tap_set_tests.rs`:

```rust
#[test]
fn the_game_takes_set_taps_and_ranks_by_points_at_the_end() {
    let mut t = Table::new(2);
    t.at(4_000.0);
    let mut ctx = GameCtx { now: t.now, players: &mut t.players };
    assert_eq!(t.game.on_action(&mut ctx, 1, &Action::SetTap { step: 0, pick: 0 }), Ok(()));
    assert_eq!(t.game.on_action(&mut ctx, 1, &Action::Choose { index: 0, at: 0.0 }), Err(ActionError::Ignored));
    assert!(t.game.ranking(&t.players).is_none());
    t.play_out();
    assert_eq!(t.game.ranking(&t.players).map(|r| r.places.len()), Some(2));
}
```

`src/catalogue_tests.rs`: add both kinds to `every_kind()`, and

```rust
#[test]
fn the_phone_rounds_play_alone_or_with_a_full_room() {
    for (kind, name) in [(GameKind::GleichUndGleich, "Gleich und Gleich"), (GameKind::DerReiheNach, "Der Reihe nach")] {
        let e = CATALOGUE.iter().find(|e| e.kind == kind).unwrap();
        assert_eq!((e.name.as_ref(), e.min, e.max, e.timed, e.sized), (name, 1, ROOM_CAP, true, true));
    }
}
```

`src/room_settings_tests.rs`, with the file's own room and `Configure` helpers: `each_phone_round_opens_with_its_announce_on_the_tv` (for both kinds, after Configure and StartGame with one player the TV scene is `TvScene::TapSet` with the game's name as title, round 1 of 5 and `TapSetStage::Announce`) and `gleich_und_gleich_in_kids_mode_opens_with_a_marked_set` (with `kids_only`, the scene's `topics` are those of a set with `kids: true`).

- [ ] **Step 2: Run** `cargo test -p mediagram-game --lib -- tap_set catalogue room_settings`. Expected: does not compile, the kinds and variants are missing.
- [ ] **Step 3: Implement the Rust side** as described. Run again. Expected: all pass. The regenerated `GameKind.ts`, `PhoneScreen.ts` and `TvScene.ts` now break the client's typecheck until the next step.
- [ ] **Step 4: Wire the client.**

```tsx
// PhoneApp.tsx, in Screen's switch
case "tap_set":
  // keyed by the set, so the next one starts with no tap on its way
  return <PhoneTapSet key={screen.phone.view === "wait" ? "wait" : screen.phone.opens_at} phone={screen.phone} conn={conn} />;

// TvApp.tsx, in SCREENS
tap_set: ending(({ scene }, view, conn) => <TvTapSet scene={scene} players={view.players} conn={conn} />),

// shelf-games.ts, in PLAYABLE
gleich_und_gleich: { group: "mini", blurb: "Zwei Themen, acht Namen: Jeder sortiert auf dem eigenen Handy, was wohin gehört. Erst am Ende zeigt der Fernseher, wer richtig lag." },
der_reihe_nach: { group: "mini", blurb: "Fünf Ereignisse oder die Teile eines Satzes: Tipp sie auf dem Handy in der richtigen Reihenfolge an. Der Fernseher löst auf." },
```

- [ ] **Step 5: Run everything:** `cargo test -p mediagram-game`, `cargo clippy --all-targets --all-features -- -D warnings`, and in the client `bun run typecheck && bun test`. Expected: all green, clippy without a warning. A client test that lists the shelf's games by hand is brought up to date here.
- [ ] **Step 6: Commit** `feat(game): Gleich und Gleich and Der Reihe nach in the lobby`

---

### Task 8: The question editor

**Files:**
- Create: `tools/question-editor/set-form.js`
- Modify: `tools/question-editor/packs.mjs`, `editor.js`, `entry-form.js`, `serve.mjs`, `index.html`

**Interfaces:**
- Produces: `export function setFields(e, changed)` in `set-form.js`: the form elements for a set, or `null` for any other entry.

What changes:
- `packs.mjs`: two entries, `{ file: "gleich-und-gleich.json", label: "Gleich und Gleich (Sätze)", key: { field: "topics", prefix: "gug:" } }` and `{ file: "der-reihe-nach.json", label: "Der Reihe nach (Sätze)", key: { field: "items", prefix: "drn:" }, blankBetween: ["kind"] }`, with a comment that a list field is joined with `|`, as the games' keys are.
- `editor.js`: `usageOf` builds the key as `prefix + [e[field]].flat().join("|")`; `titleOf` falls back to `e.topics?.join(" / ")` and, for a set with a `kind` of `events` or `sentence`, to its items joined with ` › `; `groupOf` falls back to "Ereignisse" or "Satz" for those two kinds.
- `set-form.js`: for a set with `topics`, two columns, each with the topic's text field and its names one per line, and a line "3 + 5 = 8 Namen" that turns into a warning when a side is outside 3 to 5 or the sum is not 8. For a set with `kind`, a select "Ereignisse / Satz" (switching to "Satz" drops `years`, switching back adds five zeros) and five rows in order, each with the text and, for events, the year as a number field. In both, a checkbox "für Kinder lösbar" bound to `kids` as a boolean.
- `entry-form.js`: `entryForm` appends `setFields(e, changed)` when it is not `null`, in place of the generic field loop; note, "geprüft" and delete stay as they are.
- `serve.mjs`: serves `/set-form.js`; `CHECKS` gains `"gleich_und_gleich::"` and `"der_reihe_nach::"`.
- `index.html`: the few CSS rules the two columns and the five rows need.

- [ ] **Step 1: The check that must fail first.** Run `bun tools/question-editor/pack-format.mjs` in `crates/mediagram-game`. Expected before the change: neither new pack is listed.
- [ ] **Step 2: Make the changes above.**
- [ ] **Step 3: Run it again.** Expected: `ok   gleich-und-gleich.json` and `ok   der-reihe-nach.json`, exit code 0. If one says `DIFF`, the pack file is rewritten in the editor's layout, not the editor changed.
- [ ] **Step 4: Walk the editor in the browser.** Start it with `SPIELTISCH_URL=http://127.0.0.1:9 PORT=8793 bun tools/question-editor/serve.mjs`. For each pack: open it, open one set, take a screenshot and look at it; change one name, press "Speichern", and check that `git diff --stat` shows one changed line in that pack; undo the change the same way; press "Prüfen" and read "✓ Alle Pakete halten die Regeln der Spiele ein." Then break one set (delete a name), press "Prüfen", and read the failing rule with the set's key; undo.
- [ ] **Step 5: Commit** `feat(question-editor): Gleich und Gleich and Der Reihe nach sets`

---

### Task 9: Version, the whole suite, and the look on real screens

**Files:**
- Modify: `crates/mediagram-game/Cargo.toml`, `crates/spieltisch-core/Cargo.toml`, `crates/mediagram-game/client/package.json`, `android/spieltisch/build.gradle.kts` (`versionName`), `ios/controller/Info.plist` (`CFBundleShortVersionString`), `Cargo.lock`

- [ ] **Step 1: Bump the Spieltisch line to 0.214.0** by pattern in the five manifests, then check that a search for the old number finds none of them.
- [ ] **Step 2: Run the suite:** `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all`, in the client `bun run typecheck && bun test`, and `git status` shows no regenerated binding left uncommitted. Expected: all green.
- [ ] **Step 3: Fit check for the longest texts.** A throwaway page in the scratch folder loads the client's real `styles.css` and `tap-set-phone.css` and shows, 360 px wide, the longest topic pair and name of the one pack and the set with the longest items of the other. Screenshot it and look. If anything overflows or wraps badly, lower the limits in `texts_fit_the_phone` until the rule test catches that text, shorten the sets it then names, and run the pack tests again.
- [ ] **Step 4: Play both games on the dev host.** Build the client (through a script file, see the hook rule), start `cargo run -p mediagram-game --bin game-night-dev` on a free `GAME_PORT`, open the TV page at 1920×1080 and the phone page at 390×844, join as one player, set the tempo to "Entspannt" and play one set of each game. Screenshot every stage on both screens: announce, play, the done line, solution, scores, the phone's own result. Look at every picture; fix what is wrong (clipped text, a key under the fold, a row off the screen) with its test where logic was at fault, and shoot it again.
- [ ] **Step 5: Show and record.** Copy the pictures to `~/.cache/kopfnuss-arena/progress-report/` and bring the progress report up to date (built, what the user has to look at, what is still open), then copy it to the share. Open the TV pictures for the user with full paths.
- [ ] **Step 6: Commit** `chore(spieltisch): 0.214.0`
