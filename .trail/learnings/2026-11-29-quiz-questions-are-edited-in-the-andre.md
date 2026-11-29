---
title: "Quiz questions are edited in the repo, and the host's question history carries each pack's cycle across nights"
author: Andre
date: 2026-11-29
branch: main
cost: { minutes: 11, tokens: 237697 }
id: l-a73b00ec
scope: repo
status: active
replaces: l-2a90a43f
src: agent
touches:
  - Cargo.lock
  - android/spieltisch/build.gradle.kts
  - crates/mediagram-game/Cargo.toml
  - crates/mediagram-game/client/package.json
  - crates/mediagram-game/questions/fakten.json
  - crates/mediagram-game/src/dreifelder_config_tests.rs
  - crates/mediagram-game/src/factory.rs
  - crates/mediagram-game/src/host.rs
  - crates/mediagram-game/src/kopfnuss_supply.rs
  - crates/mediagram-game/src/kopfnuss_supply_tests.rs
---

## Decided
2026-11-29, the user asked for "an editorial system" for the quiz questions and answers, then said "just dive in" and later "keep going", so the shape is my call, unchallenged. The packs are compiled into the host, so the editor edits the repo files on the dev box and git is their history; edits reach the TV with the next Spieltisch release. The editor's "Prüfen" button runs the packs' own Rust tests, so their rules live in one place, not copied into JS.

The host appends every question key a game draws (`asked`) and every key a pack forgets when it starts over (`cleared`) to a history file beside the game log, and replays that file when it starts. So a new night continues each pack's cycle where the last night left it and repeats nothing until that pack has run out. The editor reads the same file over the LAN to show how often and when each question was asked.

## Tried and ruled out
- Editing on the host (a page served by the game server, writing override files in the app's data folder): a stale override would hide every later release's fix to the same question, the edits would never reach the repo where other sessions add questions, and any guest phone on the LAN could open the page.
- Teaching each game to prefer least-used questions: seven drawing helpers, each with its own start-over rule, would all change. Replaying the set into the shared history needs none of them to change.

## Watch out
- Lines are written per lock from the set's change, so a question cleared and drawn again under one lock writes no line: the replayed set is right, the editor's count is one short. Counts are draws, not questions shown (a Kopfnuss finale deck counts whole).
- A general question's history key is its text, so changing a question's wording starts its count and its cycle again.
- Deleting the history file on the box gives the next night a fresh start but also loses the editor's counts. Preisfrage keeps its own per-run set and is not in the file.
- Each pack file keeps its own layout (one entry per line or indented, blank lines between groups). The editor writes that layout back; run `bun pack-format.mjs` after hand edits to see whether a file still matches it.

In the code: crates/mediagram-game/src/question_history.rs (`Asked::new` replays, `AskedGuard` drop writes `asked`/`cleared`, `/question-history`), crates/mediagram-game/tools/question-editor/ (`serve.mjs`, `packs.mjs` for the key prefix per pack, `pack-format.mjs`).
