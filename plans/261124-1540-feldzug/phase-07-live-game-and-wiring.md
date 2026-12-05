# Phase 7 — Live game and wiring

Status: outline · Depends on phases 1, 2, 5 and 6

## Context

- Template: `src/grand_allee/live*.rs` (stages on the host's clock, an ask per decision, the house answering
  for an absent player), `protocol_grand_allee.rs`, `client/src/tv/grand-allee/`, `client/src/phone/PhoneFluechtig.tsx`.
- Dispatch: `protocol_settings.rs` (`GameKind`), `protocol_tv.rs` (`TvScene`), `protocol.rs` (`PhoneScreen`),
  `catalogue.rs` (`CATALOGUE` and the exhaustive `entry`), `client/src/tv/TvApp.tsx`, `client/src/phone/PhoneApp.tsx`,
  `client/src/ui/shelf-games.ts` (Feldzug is listed as "soon", 2–6 players).

## Host (`src/feldzug/`)

- `live.rs`, `live_turn.rs`: stages Intro → Claim → First armies → per turn Trade, Place, Attack, Roll, Move in,
  Fortify → Over, all on `ctx.now`. The dice are rolled by the host and shown for the storyboard's time.
  Who starts is rolled and shown (R7); that seat claims first and takes the first turn (R8). With two
  players a setup turn is 2 own armies, then 1 neutral (R27).
- `live_config.rs`: `FeldzugConfig` (clocks, show times, `seed`, dice for tests), `at(speed)` stretches the
  decision clocks only; `ENTRY`: `Seats::Range(2, 6)`, `timed: true`, `sized: false`, `Kids::Plays`,
  `Need::Nothing`. Its clocks join `clocks()` in `src/game_speed_tests.rs`.
- The house: `Bot { house: true }` answers when a clock runs out or a player is absent; it trades when it
  must, places, never attacks, ends the turn.
- `live_views.rs` + `src/protocol_feldzug.rs`: `FeldzugScene` (per land owner and armies, the step, the battle
  being shown, the players' strip) and `FeldzugPhone` (what this player may do now, their own cards). Views are
  pure: the same state gives the same scene at any moment.
- `play.rs` moves from the bare `Table` onto the live game, so the simulator measures the real clocks.

Tests that pin the review focus:

- `a_sleeping_phone_costs_one_clock_a_turn`: absent with 5 cards → the house trades, places, ends the turn.
- `the_scene_is_the_same_after_a_reload`: mid-battle, two calls of `tv_scene` and `phone_screen` are equal,
  and equal again after the player reconnects.
- `nobody_sees_another_hand`: `phone_screen` of seat 0 holds no card of seat 1.
- `a_player_who_leaves_for_good_is_played_by_the_house_until_out`.

## Client

- Phone: `PhoneFeldzug.tsx` and its parts, as picked in phase 5.
- TV: `TvFeldzug.tsx` and `client/src/tv/feldzug/` (assets, board, pieces, discs, dice, camera, events, hud,
  sound cues), each under 200 lines. The colour of a seat is the lobby's (`PLAYER_COLORS`), with the sixth
  as decided.
- `figuresFor(armies)`, the look study's rule: cannons `min(armies / 10, 2)`, riders `(armies % 10) / 5`,
  soldiers `armies % 5`, the first three of that list. Test: 1 → soldier · 4 → three soldiers ·
  7 → rider, two soldiers · 27 → cannon, cannon, rider · 150 → two cannons; the disc shows `150` inside its rim.

## Steps

- [ ] Rebase `feat/feldzug` onto `main` first: this phase touches `catalogue.rs`, `lib.rs` and the protocol.
- [ ] Host stages and views with their tests; `cargo test` regenerates the ts-rs types in `client/src/protocol`.
- [ ] Phone, then TV, against a live game from `game-night-dev`; a screenshot per stage into `reports/`.
- [ ] The shelf entry loses its "soon" badge; the intro cards explain the rules in German.
- [ ] Version: next free Spieltisch minor, all five manifests.

## Success

`cargo test -p mediagram-game`, `bun run typecheck`, `bun test` and `bun run build` green; a game can be
started from the lobby and played to its end with phones.
