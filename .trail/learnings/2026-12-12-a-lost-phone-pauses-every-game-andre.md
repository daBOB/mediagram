---
title: "A lost phone pauses every game until it is back or the leader goes on, every start waits for everyone's Bereit, and an early buzzer press locks for a second th…"
author: Andre
date: 2026-12-12
branch: feat/kopfnuss-night-fixes
id: l-0322336d
scope: repo
status: active
src: agent
touches:
  - crates/mediagram-game/client/src/phone/PhoneHowTo.tsx
  - crates/mediagram-game/client/src/tv/TvLobby.tsx
  - crates/mediagram-game/client/src/tv/lobby/tv-shelf.css
  - crates/mediagram-game/client/src/ui/game-pause.css
  - plans/261212-1905-kopfnuss-game-night-fixes/plan.md
  - scripts/stage-kopfnuss-host-lines.sh
  - crates/mediagram-game/src/room_pause.rs
---

## Decided
2026-12-12, after the user's game night of 2026-12-11 ("wait for the leader, then dive in on all of it"):
- A phone gone for 3 s pauses whatever game runs. The room runs games on its own clock (host time minus the pauses) and stops it while paused, so every deadline the games already send stays right. No timer lets a missing player go: the user chose that the leader (or the TV) taps "Ohne <Name> weiter". Everyone back → a 3 s countdown, then on.
- Before any game every connected player except the leader taps "Bereit"; the leader's start counts as theirs. Readiness clears when a game starts.
- A buzzer press before it opens, or during the lock, locks that player for 1 s from that press, so drumming keeps the lock on. A new picture's buzzers open 1 s after it shows.
- Every Kopfnuss step is announced after its film, Hot Seat included (an older test said Hot Seat needs none; that was reversed on purpose). It goes on once every phone tapped "Verstanden" and the host's line had time, or after 45 s.

## Tried and ruled out
- The game's steps on the TV lobby: at 1600x900 they pushed the "Noch nicht bereit" line under the shelf tabs. The phones show the steps beside "Bereit" instead.
- A title (h1) on a phone screen that borrows the lobby layout: the controller frame hides `.lobby` titles on every phone but the leader's.

## Watch out
- Any script or bot that starts a game must send `set_ready` from every non-leader phone first, or the start is refused ("… ist noch nicht bereit."). The sim, smoke.mjs and the tests do; the show-look scripts in ~/.cache/kopfnuss-arena/show-look do not yet.
- The stand-by picture and the host lines are the user's files and stay out of git (public repo). Stage them with scripts/stage-kopfnuss-host-lines.sh: into the Android assets by default, or into client/public/kopfnuss-host (gitignored) for the dev host, then rebuild the client and the host.

In the code: crates/mediagram-game/src/room_pause.rs (GameClock, PAUSE_AFTER_MS, RESUME_MS), src/early_lock.rs (EARLY_LOCK_MS), room_start.rs (unready), kopfnuss_flow.rs (announce), client/src/ui/GamePause.tsx, client/src/ui/how-to.ts.
