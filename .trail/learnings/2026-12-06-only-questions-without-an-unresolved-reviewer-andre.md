---
title: Only questions without an unresolved reviewer flag get the checked mark
author: Andre
date: 2026-12-06
branch: main
cost: { minutes: 1, tokens: 1351 }
id: l-6c8740ee
scope: repo
status: active
src: agent
touches:
  - crates/mediagram-game/questions/allgemein.json
  - crates/mediagram-game/questions/outquizzed.json
  - crates/mediagram-game/tools/question-editor/editor.js
---

## Decided
The checked mark in a question pack means "proofed with no unresolved doubt". Questions a reviewer flagged and nobody fixed stay unchecked, so the editor's "Ungeprüft" filter lists exactly the ones that need a decision.

## Tried and ruled out
- Checking every proofed question regardless of flags: it would hide the doubtful ones.
- Rewriting answers that a pack's own note says were accepted on purpose (Outquizzed: NES counts as Nintendo's first console, Schröder counts in the top 15), or the user's audited Sag's-doch-einfach puzzles: those are the user's call, not a reviewer's.

## Watch out
A reviewer's verdict rests on its own knowledge: picture questions were judged by answer and source URL only, and German dub names could not be verified. Report indexes predate the duplicate removals, so map findings by question text, not position.

In the code: the "checked" field in crates/mediagram-game/questions/allgemein.json and crates/mediagram-game/questions/outquizzed.json; editor at crates/mediagram-game/tools/question-editor/editor.js.
