# Motion controller and Spielwiese's first minigames — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The phone becomes a motion controller (stick, aim, throw, wheel, rumble) and Spielwiese plays four minigames with it on the funstation.

**Architecture:** The apps read fused motion sensors and hand samples to the box's phone page over `window.mediagramApp`; the page draws the pads, turns samples into pad frames and sends them on its one WebSocket. The Rust host relays pad frames straight to the TV without a view flush. The TV page runs each minigame in three.js with the players' 3D avatars and reports the places; the host keeps stages and points.

**Tech Stack:** Rust (`crates/mediagram-game`, ts-rs), React + three.js (`crates/mediagram-game/client`, bun), Kotlin (`android/controller`, Robolectric), Swift (`ios/controller`, xtool, `ControllerCore` tested on Linux).

**Spec:** `docs/superpowers/specs/2026-11-21-motion-controller-design.md` (approved 2026-11-22).

Worktree `/home/andre/Workspace/mediagram-controller`, branch `feat/controller`. Paths below are relative to it; `game/` means `crates/mediagram-game/`.

## Global Constraints

- Spielwiese needs the Spieltisch app with a gyroscope on every seated phone; nothing else about other games or the browser path changes.
- Pad frames: at most 60 a second per phone while something changes, plus one every 250 ms while held still.
- A pad frame or a TV rumble never triggers `Room::flush`.
- Aim, wheel and throw maths live once, in TypeScript in the page; the apps only deliver samples.
- Funstation 3D: never below 30 fps with 8 animated avatars; measure with the shipped avatars.
- Meshy and Nano Banana spending: show the cost, wait for the user's yes.
- All player-facing text German. Code comments explain the why and never name plans, phases or tasks.
- Files stay small and single-purpose (under ~200 lines); follow the neighbouring game's layout (`kritzelei*`, `zuendstoff*`).
- Generated `game/client/src/protocol/*.ts` come from `cargo test` and are committed with the Rust change (`scripts/check.sh` fails otherwise).
- Spieltisch version line bumps once, minor, in phase 08, in every manifest CLAUDE.md § Versioning lists, by pattern (other sessions move `main`).
- Conventional commits, no AI references.

## Review Focus

1. Aim corners that straddle the yaw wrap (one corner at +170°, the other at −170°) must give a steady cursor, not a jump across the screen — test in phase 04.
2. A phone that reloads mid-minigame restarts `seq` at 0; the TV must take its frames again instead of ignoring them as old — test in phase 01.
3. A phone that goes quiet (sleeps, app backgrounded) must read as neutral on the TV after 500 ms, not keep steering hard left — test in phase 01.
4. A wheel held landscape the other way round (rotation 270 instead of 90) must steer the same way, not inverted — test in phase 04.
5. Two players hitting the same crow in the same TV frame: the earlier `at` gets it — test in phase 07.

## Phases

| # | Phase | Depends on | Status |
|---|---|---|---|
| 01 | [Pad fast lane and delay gate](phase-01-pad-fast-lane-and-delay-gate.md) — **gate** | — | code done; delay measurement owed (funstation + phone) |
| 02 | [Android sensor bridge and rumble](phase-02-android-sensor-bridge-and-rumble.md) | 01 | code done; hardware check owed |
| 03 | [iOS sensor bridge and rumble](phase-03-ios-sensor-bridge-and-rumble.md) | 01 | code done; hardware check owed |
| 04 | [Page pads: aim, throw, wheel](phase-04-page-pads-aim-throw-wheel.md) | 01 | done |
| 05 | [Look and avatar clips (user gates)](phase-05-look-and-avatar-clips.md) | — | clips done; look pictures made, user's pick owed |
| 06 | [Spielwiese game flow in the host](phase-06-spielwiese-game-flow.md) | 01 | done |
| 07 | [TV minigames](phase-07-tv-minigames.md) | 04, 05, 06 | loop + four rules done; scenes and fps wait on 05 |
| 08 | [Device walk, version, merge](phase-08-device-walk-version-merge.md) | all | todo |

02, 03, 04, 05 and 06 can run side by side once 01 has passed its gate.

## Key dependencies

- Funstation (`mediagram@192.168.0.43`) reachable for phases 01, 07 and 08.
- An Android phone and an iPhone with the Spieltisch controller app (iPhone needs Developer Mode, weekly re-sign).
- Meshy credits (~130) and Nano Banana 2 for phase 05, after the user's yes.
