---
title: A test program built from another checkout can make the push check judge the wrong files
author: Andre
date: 2026-12-11
branch: main
cost: { minutes: 9, tokens: 241632 }
id: l-f70bca2b
scope: repo
status: active
replaces: l-03994aea
src: agent
touches:
  - docs/project-changelog.md
  - Cargo.lock
  - android/spieltisch/build.gradle.kts
  - crates/mediagram-game/Cargo.toml
  - crates/mediagram-game/client/package.json
  - crates/mediagram-game/client/src/tv/kopfnuss/host-moments.ts
  - crates/mediagram-game/client/tests/kopfnuss-host-voice.test.ts
  - crates/spieltisch-core/Cargo.toml
  - ios/controller/Info.plist
  - crates/mediagram-game/client/src/tv/TvApp.tsx
---

## Decided
2026-12-11: a push from main was refused because the line-limit test counted a game source file at 201 lines; in main it had 195. The test's program had been built from another checkout into main's cargo output and kept that checkout's path. The code-standards tests now ask at run time which checkout they are in (media 0.211.2).

## Tried and ruled out
- Shortening the file: it was already under the limit in main.
- Changing the other tests that reach fixtures through the compile-time path: a program built elsewhere still runs the other checkout's code, so the path is not what is wrong with them.

## Watch out
Cargo calls a test program fresh while this checkout's sources are older than it, wherever it was built. A worktree's cargo pointed at another checkout's output folder therefore leaves programs that test the wrong code, red or green. Keep each checkout's output its own. If the check complains about a file that is fine, rebuild that test before touching the file. How the program got into main's output is inferred, not proven: four worktrees held the 201-line file.

In the code: `manifest_dir()` in `crates/mediagram/tests/code_standards.rs`. To force a rebuild: `touch` the test file, then `scripts/check.sh`.
