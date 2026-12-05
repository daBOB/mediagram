---
title: "Nerd Quiz questions are extracted as asked, from a five-episode pilot first"
author: Andre
date: 2026-12-05
branch: main
cost: { minutes: 1, tokens: 1133 }
id: l-5136325d
scope: repo
status: active
src: agent
---

## Decided
2026-12-05, the user chose a pilot of 5 recent Nerd Quiz episodes (season 13 rounds 1-3 and finale, season 12 round 2) before scaling up, and chose to keep each question and answer as the show asked it, with its YouTube source and timestamp. This follows the existing outquizzed catalogue, not the rewrite-fresh approach used for Sag's doch einfach.
In the code: crates/mediagram-game/questions/nerd-quiz.json (new, same item shape as outquizzed.json: kind, category, text, correct, also, note, source youtube:ID@mm:ss). Transcripts come from yt-dlp German auto-captions, deduplicated to [mm:ss] lines.

## Tried and ruled out
One full season or every episode: too many tokens before the user has seen the yield and quality. Rewriting as fresh multiple-choice questions: not wanted this time.

## Watch out
Only plain-text questions are extracted. Picture, logo, sound and estimate questions are skipped because captions cannot carry them. Auto-captions garble names, so uncertain answers carry a note and nothing is fact-checked yet.
