# Kopfnuss Controller Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Put every phone screen into one toy plastic frame held in landscape, give the Kopfnuss question screen its approved layout, redraw the five power plays on it with this evening's rules, and deal power plays once a quiz round into a bag that keeps their kind.

**Architecture:** The controller is one web client (`crates/mediagram-game/client/src/phone/`) that browsers open and both apps show in a web view, so the frame is one React wrapper around `Screen` in `PhoneApp.tsx`. The answer keys stay real buttons in the page whether a power play is on or not; a power play is one transparent 2D canvas over them that draws its cover and reads the finger. The WebGL layer and its shaders go. The box (Rust) deals, keeps the bag and settles throws; the phone judges rubbing, tapping, cutting and when a key is free.

**Tech Stack:** Rust game crate (`crates/mediagram-game`, ts-rs bindings), React/TypeScript client (bun tests, vite stub preview), canvas 2D.

**Spec:** `docs/superpowers/specs/2026-12-10-kopfnuss-controller-design.md`

## Global Constraints

- Base: `feat/kopfnuss-worlds` (Spieltisch 0.221.0). Branch `feat/kopfnuss-controller`, worktree `../mediagram-kopfnuss-controller`. Merges after the power plays, Gipfelsturm, the simulation and the worlds.
- Spieltisch 0.222.0 in the five manifests and the iOS plist, bumped by pattern. No new app build is needed.
- Reference size 820 × 378; grip 150 wide; answer block 366 wide; keys 163 × 162, corners 24; colours `#2c6bed`, `#f2862e`, `#f6c731`, `#e5487f`, ink `#1b2440`; type Bricolage Grotesque 800.
- Reference pages (the look to match, each with `?t=` stills): `~/.cache/kopfnuss-arena/controller-mockups-2026-12-10/controller-{answers-as-buttons,fire-live,ropes-live,slime-live,frost-live,dark-live,frost-goo-live,fire-dark-live}.html`.
- Every cover is there in full from the moment the answers open. Only the fire grows.
- Eiszeit: one layer of ice a key for every hit (three at most), eight taps crack a layer, taps on a key do not answer for 400 ms after its last layer breaks. Verschnürt: 3, 5, 6 ropes a key, top to bottom, a stroke cuts the first rope it crosses. Glibber: rub, free at 60 % clear, closes after 1.5, 1.0, 0.75 s. Lauffeuer: each key from its own lower edge, 6, 4, 3 s. Lichtkegel: as today.
- Eiszeit + Glibber: green ice, no slime cover, harder to read. Lauffeuer + Lichtkegel: the flames show, they lift about a tenth of the dark within some 36 px.
- Dealing: one power play by lot for every connected player when a `StepKind::Questions` step is entered; bag of at most three, kinds kept; at a vote a player may throw one from the bag; the hill gets the bag as a count.
- The two upright motion pads (`pad/AimPad.tsx`, `pad/ThrowPad.tsx`, `pad/AimCalibration.tsx`) stay upright.
- No Nintendo name, logo or artwork. The repo is public.
- Files under 200 lines; no plan or finding names in code, tests or commits; conventional commits; never `cargo fmt` the game crates; a shell hook refuses commands containing `node_modules`, `dist`, `build`, `vendor` or `target` (run such commands from scratchpad scripts).
- Looks are judged as rendered pictures, by the builder first, through the stub preview (`cd crates/mediagram-game/client && bun run preview`), never a real game on a device.

## Review Focus

1. A player who joins or comes back after a round's deal: no power play is dealt late, and a bag survives a reconnect (Task 1 `a_latecomer_is_dealt_nothing_until_the_next_round`).
2. A vote with an empty bag, or with nobody else at the table: the sheet is done after the category tap (Task 1 `an_empty_bag_ends_the_sheet_at_the_vote`).
3. Fast tapping through the last layer of ice must not lock an answer (Task 5 `taps_do_not_answer_right_after_the_ice_breaks`).
4. A browser held upright: the page is sideways and a touch lands on the key under the finger (Task 3 `a_touch_on_a_turned_page_maps_to_the_frame`).
5. A choice with two, three, five or eight options: every option is on screen at 667 × 375 (Task 4 picture check, `keys_fit_for_every_count`).

---

### Task 1: The box deals once a quiz round into a bag that keeps kinds

**Files:**
- Modify: `crates/mediagram-game/src/kopfnuss.rs` (`bag`), `kopfnuss_flow.rs` (`enter_step`, `open_pick`, `resolve`, `enter_hill`), `kopfnuss_picks.rs` (`Sheet`, `Step`, `tap`), `kopfnuss_views.rs` (the vote's prompts and news), `kopfnuss_config.rs` (comment on `bag_max`)
- Test: `kopfnuss_picks_tests.rs`, `kopfnuss_tests.rs`, `kopfnuss_power_tests.rs`, `kopfnuss_hill_tests.rs`

**Interfaces:**
- Produces: `KopfnussGame.bag: BTreeMap<PlayerId, Vec<PowerPlay>>`; `fn deal_round(&mut self, players: &[Player])` (one by lot to every connected player whose bag holds fewer than `cfg.bag_max`); `Step::{Vote, Throw, Target, Done}`; `Sheet { bag: Vec<PowerPlay>, targets: Vec<PlayerId>, vote: Option<u8>, thrown: Option<u8>, passed: bool, target: Option<PlayerId>, step_at: ServerTime }` with `fn play(&self) -> Option<PowerPlay>` (the bag's item at `thrown`); `Sheet::tap(index, offered_categories, now, gap, early) -> bool` unchanged in signature. On `Step::Throw` tap `i < bag.len()` sets `thrown`, tap `i == bag.len()` ("Nicht werfen") sets `passed`.
- `Hill::new` keeps taking `BTreeMap<PlayerId, u8>`: `enter_hill` passes each bag's length and leaves `self.bag` in place.

- [ ] **Step 1: Write the failing tests**

```rust
// kopfnuss_picks_tests.rs
#[test] fn an_empty_bag_ends_the_sheet_at_the_vote()          // bag [], targets [b]: after the vote tap step() == Step::Done
#[test] fn a_full_sheet_goes_vote_throw_target_done()          // bag [Eiszeit, Glibber]: taps 1, 1, 0 → vote Some(1), thrown Some(1), play() == Some(Glibber), target Some(b)
#[test] fn the_key_after_the_bag_passes()                      // bag [Eiszeit]: vote, then tap 1 → passed, step() == Step::Done, play() == None
#[test] fn nobody_to_throw_at_skips_the_throw()                // targets []: after the vote tap step() == Step::Done
// kopfnuss_tests.rs
#[test] fn a_quiz_round_deals_one_power_play_to_everyone()     // entering step 0: every player's bag.len() == 1; after its three questions still 1 without throws
#[test] fn three_quiz_rounds_fill_a_bag_nobody_threw_from()    // steps 0, 3, 5 entered: bag.len() == 3, and a fourth deal leaves it at 3
#[test] fn a_guest_round_deals_nothing()                       // entering step 1: bags unchanged
#[test] fn a_throw_leaves_the_bag_and_lands_on_its_target()    // a threw bag[0] at b: a's bag is shorter by that item, landed.counts[b][play] == 1
#[test] fn a_latecomer_is_dealt_nothing_until_the_next_round() // a player connected after the deal: bag empty at this round's votes, 1 after the next deal
#[test] fn the_hill_gets_the_bag_as_a_count()                  // bag [Eiszeit, Lauffeuer] → hill.bag[a] == 2
```

- [ ] **Step 2: Run them and see them fail**

Run: `cargo test -p mediagram-game kopfnuss` (from a scratchpad script). Expected: FAIL to compile (`Step::Throw`, `Sheet.bag` unknown).

- [ ] **Step 3: Implement.** `enter_step` calls `deal_round` before `open_pick` only when `self.asked == 0`. `open_pick` copies each player's bag into their sheet. `resolve` builds `Sent` from sheets with both `play()` and `target`, removes that one item from the thrower's bag, and no longer adds for keeping. The phone's vote: `Step::Vote` "Welche Kategorie?"; `Step::Throw` prompt "Power-Play werfen?" with one key per bag item (`play.name()`) and a last key "Nicht werfen"; `Step::Target` prompt `"{name}: {hint}. Auf wen?"` with the targets. `news` drops the "Behalten" line.

- [ ] **Step 4: Run the tests.** Expected: PASS, and the whole crate's suite passes (`cargo test -p mediagram-game`).

- [ ] **Step 5: Commit** `feat(kopfnuss): deal one power play a quiz round into a bag that keeps kinds`

### Task 2: The phone is told its bag and the question

**Files:**
- Modify: `src/protocol_phone.rs` (`PhoneView`, `PhoneScreen::Choice`), `src/game.rs` (trait `Game`), `src/room_views.rs:82`, `src/kopfnuss_views.rs`, `src/quiz_views.rs`, every other place that builds `PhoneScreen::Choice` or `PhoneView` (compiler-led), `client/src/protocol/*` (generated)
- Test: `src/kopfnuss_show_views_tests.rs`, `src/quiz_tests.rs`

**Interfaces:**
- Produces: `PhoneView { me, screen, buzz, bag: Vec<PowerPlay>, hide_points: bool }`; `Game::phone_bag(&self, player: PlayerId) -> Vec<PowerPlay>` with a default of `vec![]`; Kopfnuss returns the player's bag, on the hill only its first `hill.bag[player]` items. `Game::hides_points(&self) -> bool` with a default of `false`; Kopfnuss says `true` from the hill on. `PhoneScreen::Choice { question: Option<String>, .. }`: the question's text. `Quiz::phone_view` sets it; a Kopfnuss question's `prompt` becomes `"{step title} · Frage {asked + 1}"`.

- [ ] **Step 1: Failing tests**

```rust
#[test] fn the_phone_reads_the_question()                 // quiz_tests: phone_view(p) is Choice with question == Some(round.text)
#[test] fn a_kopfnuss_question_names_its_round()          // prompt == "Qual der Wahl · Frage 2" on the second question of step 0
#[test] fn the_phone_is_told_its_bag()                    // room flush: PhoneView.bag == the player's bag; [] in the lobby and in another game
#[test] fn on_the_hill_the_bag_shrinks_with_every_throw() // bag of 2, one hill throw → phone_bag(a).len() == 1
#[test] fn the_hill_hides_points_on_the_phone()           // hides_points(): false at a vote, true at Stage::Hill and Stage::Final
```

- [ ] **Step 2: Run, see FAIL to compile.**
- [ ] **Step 3: Implement**, then regenerate the bindings (`cargo test -p mediagram-game export_bindings`, the way `client/src/protocol` is made today; check `git status client/src/protocol` shows `PhoneView.ts` and `PhoneScreen.ts`).
- [ ] **Step 4: Run** `cargo test -p mediagram-game` and `cd client && bunx tsc --noEmit`. Expected: PASS, no type errors (fix call sites of `Choice`).
- [ ] **Step 5: Commit** `feat(kopfnuss): tell the phone its bag and the question's text`

### Task 3: The frame on every screen, held in landscape

**Files:**
- Create: `client/src/phone/PhoneFrame.tsx`, `client/src/phone/phone-frame.css`, `client/src/phone/landscape.ts`
- Modify: `client/src/phone/PhoneApp.tsx` (wrap `Screen`, `JoinScreen` and `Centered`; not `BoardPage`), `client/src/ui/power-plays.ts` (a mark per power play for the slots)
- Test: `client/tests/landscape.test.ts`, `client/tests/phone-frame.test.ts`

**Interfaces:**
- Produces: `<PhoneFrame me={PlayerInfo | null} bag={PowerPlay[]} tricks={PowerLoad[]} hidePoints={boolean} upright={boolean}>{children}</PhoneFrame>`; `landscape.ts`: `isUpright(w: number, h: number): boolean`, `turned(point: [number, number], w: number, h: number): [number, number]` (a touch in the window to the turned frame's coordinates), `useLandscape(holdUpright: boolean): { sideways: boolean }` which, in the app, calls the bridge's `startMotion` with `{ orientation: "landscape", rate: 0 }` (as `pad/StickPad.tsx` does) and, in a browser, reports `sideways` while the window is upright. `holdUpright` is true while a pad of kind aim or throw is up.
- The grip shows avatar head, name, points (not when `hidePoints`), one pill per `tricks` entry (`POWER_NAMES[play]`, `×n` from two up), three slots with the bag's marks.

- [ ] **Step 1: Failing tests**

```ts
test("a window taller than wide is upright", () => { expect(isUpright(375, 667)).toBe(true); expect(isUpright(667, 375)).toBe(false); });
test("a touch on a turned page maps to the frame", () => { expect(turned([375, 0], 375, 667)).toEqual([0, 0]); expect(turned([0, 667], 375, 667)).toEqual([667, 375]); });
test("the grip shows three slots, filled from the bag", () => { /* render to string: 3 .slot, 2 with a mark for bag ["eiszeit", "lauffeuer"] */ });
test("points stay off the grip when the screen hides them", () => { /* hidePoints: no "Punkte" in the markup */ });
```

- [ ] **Step 2: Run** `cd client && bun test tests/landscape.test.ts tests/phone-frame.test.ts`. Expected: FAIL, modules missing.
- [ ] **Step 3: Implement.** CSS from `controller-answers-as-buttons.html` (`.phone`, `.grip`, `.who`, `.bag`, `.slot`, `.play`); the frame scales with `min(100vw / 820, 100vh / 378)` and respects `env(safe-area-inset-*)`; `.phone.sideways` turns the frame a quarter turn about the window. `hidePoints` is the view's `hide_points`.
- [ ] **Step 4: Run the tests, then look.** Expected: PASS. Shoot lobby, wait and choice in the stub preview at 820 × 378, 667 × 375 and 375 × 667 (turned); judge each against `controller-answers-as-buttons.png`.
- [ ] **Step 5: Commit** `feat(spieltisch): one landscape frame around every phone screen`

### Task 4: The question screen: question in the middle, answers as moulded keys

**Files:**
- Modify: `client/src/phone/ChoiceScreen.tsx`, `client/src/styles.css` (the `.choice`, `.keys`, `.key` rules move out), `client/src/phone/numbered-keys.css`
- Create: `client/src/phone/choice-screen.css`, `client/src/phone/key-grid.ts`
- Test: `client/tests/key-grid.test.ts`

**Interfaces:**
- Produces: `keyGrid(count: number): { cols: number; rows: number }` (1 → 1×1, 2 → 2×1, 3–4 → 2×2, 5–6 → 3×2, 7–9 → 3×3); the screen's two parts `.choice-glass` (prompt, clock, meter, `question ?? prompt` large, status) and `.keys` (366 wide at reference size). A choice with one option draws as one round button (the BUZZ shape).

- [ ] **Step 1: Failing test**

```ts
test("keys fit for every count", () => { for (const [n, cols, rows] of [[1,1,1],[2,2,1],[3,2,2],[4,2,2],[5,3,2],[6,3,2],[8,3,3]]) expect(keyGrid(n)).toEqual({ cols, rows }); });
```

- [ ] **Step 2: Run, see FAIL.**
- [ ] **Step 3: Implement.** Key CSS as in the reference page: text centred, mark in the upper left corner, `box-shadow: inset 0 4px 0 #ffffff70, inset 0 -6px 0 #00000035, 0 5px 0 #00000045, 0 9px 12px #0006`.
- [ ] **Step 4: Run the tests, then look.** Expected: PASS. Stub scenes with 1, 2, 3, 4, 5 and 8 options at 820 × 378 and 667 × 375: every option on screen, no text cut; the four-option scene matches `controller-answers-as-buttons.png`.
- [ ] **Step 5: Commit** `feat(spieltisch): the question in the middle, the answers as moulded keys`

### Task 5: The power plays' rules on the phone

**Files:**
- Modify: `client/src/phone/power/power-rules.ts`, `power-gate.ts`, `power-scene.ts` (`buttonRects` stays; ropes' geometry), `PowerChoice.tsx` (state and pointer handling only)
- Create: `client/src/phone/power/ice.ts`
- Test: `client/tests/power-rules.test.ts`, `power-gate.test.ts`, `client/tests/power-ice.test.ts`

**Interfaces:**
- Produces: `ropeCount(count) = Math.round(3 * strength(count))` (3, 5, 6); `ropesFor(count, opensAt, rects)`: each rope from its key's top edge to its bottom edge, spread evenly across the key; `firstCut(from, to, ropes, cut: Set<number>): number | null` replaces `cutsBy` (the uncut rope the stroke crosses first along its way); `ICE_TAPS = 8`, `ICE_REST_MS = 400`, `iceLayers(count) = Math.min(3, Math.max(1, count))`; `class Ice { constructor(buttons: number, layers: number); tap(button: number, now: number): "crack" | "break" | null; left(button: number): number; taps(button: number): number; brokeAt(button: number): number | null }`; `PowerState { rects, ropes, cut, ice: Ice | null, slime: WipeMask | null }` (`frost` goes); `freed(button, loads, state, now)`: with Eiszeit `ice.left(button) === 0 && now >= ice.brokeAt(button) + ICE_REST_MS`; with Eiszeit and Glibber together no slime mask exists and only the ice decides.
- A tap on a key with ice on it is an ice tap and never the first half of a double tap.

- [ ] **Step 1: Failing tests**

```ts
test("three ropes a key, five and six when it lands again", () => expect([1,2,3,5].map(ropeCount)).toEqual([3,5,6,6]));
test("every rope runs from its key's top to its bottom", () => { /* a.y == rect.y, b.y == rect.y + rect.h, a.x within the rect */ });
test("a stroke cuts only the first rope it crosses", () => { /* a stroke across three ropes left to right → firstCut == the leftmost; again with it cut → the middle one */ });
test("eight taps break a layer of ice", () => { /* 7 × "crack", the 8th "break"; left 1 → 0 */ });
test("ice two layers thick takes sixteen taps", () => { /* layers 2: left(b) == 2, 1 after 8, 0 after 16 */ });
test("taps do not answer right after the ice breaks", () => { /* freed false at brokeAt + 399, true at + 400 */ });
test("with goo on the ice there is nothing to rub", () => { /* loads eiszeit + glibber, slime null: freed follows the ice alone */ });
```

- [ ] **Step 2: Run, see FAIL.**
- [ ] **Step 3: Implement.** In `PowerChoice`, a short still touch on a key with ice calls `ice.tap`; a move rubs the slime and asks `firstCut` once per stroke segment.
- [ ] **Step 4: Run** `bun test` (whole client) and `bunx tsc --noEmit`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(kopfnuss): ice is tapped, ropes run top to bottom and are cut one at a time`

### Task 6: One 2D layer over the real keys: fire, ropes, the dark

**Files:**
- Modify: `client/src/phone/power/PowerChoice.tsx` (the keys are the page's buttons, placed from `buttonRects`; one canvas over them), `power-scene.ts` (keeps `buttonRects`, `fireShare`, `loadOf`; its drawing and its `Scene` type go)
- Create: `client/src/phone/power/paint-fire.ts`, `paint-ropes.ts`, `paint-dark.ts`, `paint.ts` (the order: burnt parts, slime, ice, ropes, the dark, flames, finger marks)
- Delete: `client/src/phone/power/gl-layer.ts`, `power-frame.ts`, `shaders/`, and their tests
- Test: `client/tests/power-paint.test.ts`

**Interfaces:**
- Produces: every painter is `(ctx: CanvasRenderingContext2D, scene: Painted) => void` with `Painted = { rects: Rect[] in canvas pixels, now: number, opensAt: number, loads: PowerLoad[], state: PowerState, light: Point | null }`; `paint(ctx, scene)` in `paint.ts`; pure helpers that tests can reach: `burnFront(rect, share, x, now): number`, `ropePath(rope, rects): Point[]`, `fireGlow(inDark: boolean): { lift: number; reach: number }` (`{ lift: 0.1, reach: 36 }` in the dark).
- The drawing is the reference pages' code with their fixed key places replaced by `rects`.

- [ ] **Step 1: Failing tests**

```ts
test("an unburnt key has its front at its lower edge", () => expect(burnFront(rect, 0, rect.x + 10, 0)).toBeCloseTo(rect.y + rect.h, 0));
test("a burnt key has its front at its top", () => expect(burnFront(rect, 1, rect.x + 10, 0)).toBeLessThanOrEqual(rect.y + 2));
test("in the dark a fire lifts a tenth of it, close by", () => expect(fireGlow(true)).toEqual({ lift: 0.1, reach: 36 }));
test("nothing is painted before the answers open", () => { /* a recording ctx: paint() with now < opensAt makes no draw call */ });
```

- [ ] **Step 2: Run, see FAIL.**
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run the tests, then look.** Expected: PASS. Stub scenes for Lauffeuer, Verschnürt (one and two hits), Lichtkegel and Lauffeuer with Lichtkegel, each shot at three moments and judged beside its reference page at the same `?t=`.
- [ ] **Step 5: Commit** `feat(kopfnuss): fire, ropes and the dark drawn over the real keys`

### Task 7: Slime and ice, plain and green

**Files:**
- Create: `client/src/phone/power/paint-slime.ts`, `paint-ice.ts`, `ice-sheets.ts` (the ice over a key for n layers, plain or green, made once), `ice-cracks.ts` (cracks and pieces, seeded per key and layer)
- Modify: `paint.ts`, `PowerChoice.tsx` (jolt, chips and pieces from `Ice`'s events)
- Test: `client/tests/power-ice-look.test.ts`

**Interfaces:**
- Produces: `iceLook(layers: number, goo: boolean): { haze: number; blur: number; tint: "ice" | "goo" }` (`haze = min(0.92, 0.34 + 0.28 * (layers - 1) + (goo ? 0.34 : 0))`, `blur = 2.5 * layers * (goo ? 1.9 : 1)`); `cracksFor(seed: number, tapIndex: number, rect: Rect): Point[][]` (the same for the same seed); `piecesFor(seed: number, rect: Rect): Triangle[]` (32); the slime's field at half the canvas's size.
- With Eiszeit and Glibber together only the green ice is painted.

- [ ] **Step 1: Failing tests**

```ts
test("more layers hide more", () => expect(iceLook(2, false).haze).toBeGreaterThan(iceLook(1, false).haze));
test("goo makes the ice green and harder to read", () => { const a = iceLook(1, false), b = iceLook(1, true); expect(b.tint).toBe("goo"); expect(b.haze).toBeGreaterThan(a.haze); expect(b.blur).toBeGreaterThan(a.blur); });
test("a key's cracks are the same on every redraw", () => expect(cracksFor(7, 3, rect)).toEqual(cracksFor(7, 3, rect)));
test("a layer breaks into pieces that cover its key", () => { /* 32 triangles, their areas sum to the key's bounding area within 1 % */ });
```

- [ ] **Step 2: Run, see FAIL.**
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run the tests, then look and measure.** Expected: PASS. Stub scenes for Glibber, Eiszeit (one, two and three hits) and Eiszeit with Glibber, judged beside `controller-slime-live.html`, `controller-frost-live.html` and `controller-frost-goo-compare.png`. Frame time with Glibber and Lichtkegel together in the preview at 4× CPU slowdown: under 33 ms.
- [ ] **Step 5: Commit** `feat(kopfnuss): slime that covers from the start, ice that cracks, green ice with goo`

### Task 8: The practice round, the hints and the simulation follow the new rules

**Files:**
- Modify: `src/kopfnuss_practice.rs`, the power plays' `hint()` texts (where `PowerPlay::hint` lives), `src/kopfnuss_sim/power.rs`, `src/kopfnuss_sim/bot.rs`
- Test: `src/kopfnuss_practice_tests.rs`, `src/kopfnuss_sim/bot_tests.rs`, `src/kopfnuss_sim/show_tests.rs`

**Interfaces:**
- Produces: hints: Eiszeit "Tippe das Eis kaputt: 8-mal je Schicht", Verschnürt "Wisch die Seile durch, eins nach dem anderen", Glibber "Wisch den Glibber weg, er läuft zurück", Lauffeuer and Lichtkegel as today. `power::vote(options, public, rng) -> u8` handles the throw step: at keys ending in "Nicht werfen" a bot throws its first power play with a chance of one in three (two in three from `LATE_STEP` on is dropped), else passes; at a target step it picks whoever leads, as today.

- [ ] **Step 1: Failing tests**

```rust
#[test] fn a_bot_passes_two_votes_in_three()            // 3000 draws: the "Nicht werfen" key between 60 % and 73 %
#[test] fn the_practice_names_tapping_for_ice()         // the practice stage's hint for Eiszeit contains "Tippe"
#[test] fn a_whole_show_plays_with_the_new_dealing()    // one seeded show to its end: no panic, every bag ≤ 3 at every vote
```

- [ ] **Step 2: Run, see FAIL.**
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test -p mediagram-game`, then the simulation: `cargo run --release -p mediagram-game --bin kopfnuss-sim -- --shows 300 --players 2,3,4,6,8 --mix all --sample` (scratchpad script). Expected: PASS; 300 shows end, none panics; keep its report for the user.
- [ ] **Step 5: Commit** `feat(kopfnuss): practice, hints and the simulation follow the new power plays`

### Task 9: Every other screen beside the grip

**Files:**
- Modify: the stylesheets of the thirteen other screen kinds (`client/src/styles.css`, `client/src/phone/*.css`, `client/src/phone/pad/*`), only where a screen breaks in the frame

- [ ] **Step 1:** Shoot every screen kind in the stub preview at 820 × 378 and 667 × 375 (lobby, wait, cards, sheet, fluechtig, price, estimate, letztes_wort, tap_set, nachtwache, pad of every kind, outcome, final, join). List what is cut, overlaps or needs scrolling.
- [ ] **Step 2:** Fix each listed screen: its parts keep their look and are rearranged to fit beside the grip. The upright pads (aim, throw, their calibration) keep the whole upright screen and no frame.
- [ ] **Step 3:** Shoot again; every screen passes at both sizes. `bun test` and `bunx tsc --noEmit` pass.
- [ ] **Step 4: Commit** `feat(spieltisch): every phone screen fits beside the grip in landscape`

### Task 10: Version, changelog, report

- [ ] **Step 1:** Spieltisch 0.222.0 by pattern in `crates/mediagram-game/Cargo.toml`, `crates/spieltisch-core/Cargo.toml`, `crates/mediagram-game/client/package.json`, `android/spieltisch/build.gradle.kts`, `ios/controller/Info.plist`, and `Cargo.lock`.
- [ ] **Step 2:** `docs/project-changelog.md`: "0.222.0 (Spieltisch) — the controller: a toy handheld in landscape, power plays you can touch, and precious". Copy the eight reference pages (without the 3D pilot) into `plans/261210-2248-kopfnuss-controller/reports/mockup-source/`.
- [ ] **Step 3:** `cargo test -p mediagram-game`, `cargo clippy -p mediagram-game`, `bun test`, `bunx tsc --noEmit`: all pass.
- [ ] **Step 4:** Pictures of the built controller (question screen, each power play, both pairs, six other screens) into the Kopfnuss progress report; sync it to the share.
- [ ] **Step 5: Commit** `chore(spieltisch): 0.222.0`
