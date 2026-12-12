---
title: "A lost phone pauses every game until it is back or the leader goes on, the leader decides too when someone is not ready, and an early buzzer press locks for a…"
author: Andre
date: 2026-12-12
branch: feat/kopfnuss-night-fixes
id: l-19b86073
scope: repo
status: active
replaces: l-0322336d
src: agent
touches:
  - crates/mediagram-game/client/src/lobby.css
  - crates/mediagram-game/client/src/phone/PhoneLobby.tsx
  - crates/mediagram-game/client/src/protocol/Action.ts
  - crates/mediagram-game/client/src/tv/kopfnuss/host-voice.ts
  - crates/mediagram-game/client/src/ui/GamePause.tsx
  - crates/mediagram-game/src/early_lock.rs
  - crates/mediagram-game/src/protocol_client.rs
  - crates/mediagram-game/src/room.rs
  - crates/mediagram-game/src/room_pause.rs
  - crates/mediagram-game/src/room_pause_tests.rs
---

## Decided
2026-12-12, after the user's game night of 2026-12-11 ("wait for the leader, then dive in on all of it"):
- A phone silent for 6 s (the host pings every 2 s; browsers answer by themselves) counts as gone, and 3 s later the game pauses. The room's clock stops, so no answer time is lost. No timer lets a missing player go: the user chose that the leader (or the TV) taps "Ohne <Name> weiter".
- Before any game every player but the leader taps "Bereit". The leader can start without someone who is not looking ("Ohne <Name> starten"), the same call as in the pause.
- An early buzzer press locks that player for 1 s, re-armed by each further press; the lock's end forgives the same 150 ms as the opening.
- Every Kopfnuss step is announced after its film, Hot Seat included (reversing an older test). It goes on once every phone tapped "Verstanden" and the host's line had time, or after 45 s.

## Tried and ruled out
- Relying on the socket closing: a phone that walks off the Wi-Fi never closes it, and the host kept the player seated for about 15 minutes. That is why the host pings.
- The game's steps on the TV lobby: they pushed the "Noch nicht bereit" line under the shelf tabs at 1600x900. The phones show them.
- A title (h1) on a phone screen that borrows the lobby layout: the controller frame hides it on every phone but the leader's.

## Watch out
- A script or bot that starts a game must send `set_ready` from every non-leader phone first. The show-look scripts in ~/.cache/kopfnuss-arena/show-look do not yet.
- The stand-by picture and host lines are the user's files and stay out of git (public repo): scripts/stage-kopfnuss-host-lines.sh stages them into the Android assets, or into client/public/kopfnuss-host (gitignored) for the dev host.

In the code: crates/mediagram-game/src/server.rs (PING_EVERY, SILENT_AFTER), room_pause.rs, early_lock.rs, room_start.rs (unready, StartAnyway), kopfnuss_flow.rs (announce), client/src/ui/GamePause.tsx, client/src/ui/how-to.ts.
