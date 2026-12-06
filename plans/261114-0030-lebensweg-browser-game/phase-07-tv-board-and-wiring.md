# Phase 7 — TV board and wiring

Status: pending · Depends on phases 3–6

## Context
- Prototype: one 1,117-line HTML file; split by concern into `client/src/tv/lebensweg/` modules under 200 lines,
  like `client/src/tv/grand-allee/`.
- Dispatch: `client/src/tv/TvApp.tsx`, `src/protocol.rs` (`TvScene`), `src/factory.rs`, `src/catalogue.rs`
  (2–6 players), `GameKind`. Phone: existing `Sheet` (`client/src/phone/PhoneSheet.tsx`).

## Steps
- [x] The branch sits on main: `feat/lebensweg-board-overhaul` was fast-forwarded to main (Spieltisch 0.195.3) on
      2026-11-24, with the 2021 engine committed on top.
- [ ] Tempo and lobby length: since 0.192.7 a game declares `pub(crate) const ENTRY: CatalogueEntry` beside its config
      (`timed`, `sized`, the factory) and `catalogue.rs` maps the kind to it. Model: `grand_allee/live_config.rs`.
      Lebensweg is `timed: true`: `LebenswegConfig::at(speed)` runs only the phone decision clock through
      `speed.stretch(ms)`; spin, walk and news timings stay; add its clock to `clocks()` in `src/game_speed_tests.rs`.
      It is played to its end, so `sized: false`, unless the user wants Short / Normal / Long to pick the board's
      stretch (`more`).
- [ ] `GameKind::Lebensweg`, catalogue entry, factory, `TvScene::Lebensweg`, ts-rs types exported.
- [ ] TV modules: terrain + cliffs, road + fields (from the host's field list), waterfall, district, landmarks,
      cars with the seated avatar, camera (overview / focus on the player to move), HUD, spinner.
- [ ] Textures and the sky bundled under `client/public/lebensweg/` (the prototype fetched them from Poly Haven).
- [ ] `/game-avatars/<id>.glb` in a desktop browser: the Android app serves them from its APK today
      (`GamePageClient.kt`); `game-night-dev` gets the same route from the generated folder.
- [ ] Fix the prototype's open flaws while porting: overview label overlaps, the brown cliff-foot line near Start,
      plain tent/mine/chapel (Blender, asset QA).
- [ ] Geometry QA (board + Blender asset QA) before showing anything.
- [ ] Version: next free Spieltisch minor in all five manifests (CLAUDE.md § Versioning).

## Success
`bun run build`, `cargo test -p mediagram-game`, typecheck green; the TV page draws the board from a live game.
