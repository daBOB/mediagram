---
title: "A push check can fail on another checkout's files when a worktree builds into main's cargo output"
author: Andre
date: 2026-12-11
branch: main
cost: { minutes: 11, tokens: 190205 }
id: l-03994aea
scope: repo
status: active
src: agent
touches:
  - AGENTS.md
  - android/.claude/agent-memory/code-reviewer/MEMORY.md
  - android/.claude/agent-memory/code-reviewer/connected-tests-uninstall-household-devices.md
  - crates/mediagram-game/.claude/agent-memory/code-reviewer/MEMORY.md
  - crates/mediagram-game/.claude/agent-memory/code-reviewer/project-timed-choice-freeze-hazard.md
  - crates/mediagram-game/client/.claude/agent-memory/code-reviewer/MEMORY.md
  - crates/mediagram-game/client/.claude/agent-memory/code-reviewer/review-environment-workarounds.md
  - plans/261110-2230-spieltisch-app/reports/fingerprint-check.log
  - plans/261110-2230-spieltisch-app/reports/fingerprint-emulator.log
  - plans/261110-2230-spieltisch-app/reports/fingerprint-generate-bindings.log
---

## Decided
2026-12-11: a push from main was refused because the line-limit test named a game source file as 201 lines. In main that file had been 195 lines for an hour. No code was changed. Forcing that one test to rebuild in the main checkout made the whole check pass.

## Tried and ruled out
- Shortening the file: it was already under the limit in main, so there was nothing to shorten.
- A shared output folder through a symlink or cargo config: there is none, main's output folder is its own.

## Watch out
A test binary built from one checkout into another checkout's output folder keeps the first checkout's path, because the path is fixed when the test is compiled. Cargo still calls that binary fresh while the second checkout's sources are older than it. Tests that read the source tree then check the wrong checkout: red for a clean tree, and just as easily green for a broken one. So do not point a worktree's cargo at main's output folder. If the check complains about a file that is fine, rebuild that test before touching the file.

How it got there is inferred, not proven: four worktrees held the 201-line version, and sessions do run cargo in one worktree with the output folder of another so nothing is built twice.

In the code: `crates/mediagram/tests/code_standards.rs` reads `env!("CARGO_MANIFEST_DIR")`. Fix on the spot: `touch crates/mediagram/tests/code_standards.rs`, then `scripts/check.sh`. About 25 other tests reach fixtures through the same compile-time path. Reading `CARGO_MANIFEST_DIR` when the test runs would make this one test immune; not done.
