---
title: "Quiz questions are edited in the repo with a local editor, and the host only reports which ones it asked"
author: Andre
date: 2026-11-28
branch: main
cost: { minutes: 1, tokens: 1706 }
id: l-2a90a43f
scope: repo
status: active
src: agent
---

## Decided
2026-11-29, the user asked for "an editorial system" for the quiz questions and answers, then said "just dive in", so the shape is my call, unchallenged. The packs are compiled into the host, so the editor edits the repo files on the dev box and git is their history; edits reach the TV with the next Spieltisch release. The host appends every question a game draws to a history file beside the game log, across nights, and the editor reads it over the LAN to show how often and when each question was asked. The editor's "Prüfen" button runs the packs' own Rust tests, so their rules live in one place, not copied into JS.

## Tried and ruled out
Editing on the host (a page served by the game server, writing override files in the app's data folder): a stale override would hide every later release's fix to the same question, the edits would never reach the repo where other sessions add questions, and any guest phone on the LAN could open the page.

## Watch out
- The history file is a record for the editor; the picking of questions per night reads only the night's own set.
- A general question's history key is its text, so changing a question's wording starts its count again.
- Each pack file keeps its own layout (one entry per line or indented, blank lines between groups). The editor writes that layout back; run `bun pack-format.mjs` after hand edits to see whether a file still matches it.

In the code: crates/mediagram-game/src/question_history.rs (`Asked`, `AskedGuard`, `/question-history`), crates/mediagram-game/tools/question-editor/ (`serve.mjs`, `packs.mjs` for the key prefix per pack, `pack-format.mjs`).
