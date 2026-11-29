---
title: Kopfnuss has no fun fact screen; the user called it nonsense
author: Andre
date: 2026-11-29
branch: main
cost: { minutes: 15, tokens: 73346 }
id: l-1166fcf5
scope: repo
status: active
src: agent
touches:
  - Cargo.lock
  - android/spieltisch/build.gradle.kts
  - crates/mediagram-game/Cargo.toml
  - crates/mediagram-game/client/package.json
  - crates/mediagram-game/client/src/protocol/KopfnussStage.ts
  - crates/mediagram-game/client/src/tv/kopfnuss/KopfnussClimb.tsx
  - crates/mediagram-game/client/src/tv/kopfnuss/kopfnuss.css
  - crates/mediagram-game/client/tests/kopfnuss-sound-cues.test.ts
  - crates/mediagram-game/src/kopfnuss.rs
---

## Decided
2026-11-29, the user saw the Kopfnuss fun facts in the question editor ("Russland erstreckt sich über elf Zeitzonen.") and called the "Wusstest du schon?" fact after the summit "crazy nonsense" and "bullshit", though the Nov 8 design notes list it as user-confirmed. It is removed, with its pack. Kopfnuss now ends: summit (winner shown 6 s) → ceremony.

## Watch out
- Don't bring back filler trivia or "did you know" screens between game moments; ask first.
- The protocol stage is still called `fact` (no text): the TV arena's Blender camera for the winner moment is named "Fact" in the GLB, so renaming it means rebuilding the arena.

In the code: crates/mediagram-game/src/kopfnuss.rs (`Stage::Summit`, `summit_ms` in kopfnuss_config.rs), protocol_kopfnuss.rs (`KopfnussStage::Fact`), client/src/tv/kopfnuss/arena-view.ts / arena-cast.ts (kind "fact" = winner spot).
