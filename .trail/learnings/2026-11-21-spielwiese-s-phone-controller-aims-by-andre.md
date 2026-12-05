---
title: "Spielwiese's phone controller aims by gyroscope, needs the app, and the TV runs the minigames"
author: Andre
date: 2026-11-21
branch: feat/controller
id: l-32452a56
scope: repo
status: active
src: agent
touches:
  - docs/superpowers/specs/2026-11-21-motion-controller-design.md
  - crates/mediagram-game/src/room_loop.rs
---

## Decided
2026-11-21/22, user: the phone becomes a motion controller for Spielwiese (the party board): stick, aim, throw, wheel, rumble. Native apps only ("we will have native apps no browser apps"); Spielwiese blocks the lobby while a phone is in a browser or has no gyroscope. Aim must really point at the TV; the user chose the gyroscope (Switch way): corners once per player per seat, "point at the middle" at every aim minigame. The wheel tilts by gyroscope fused with gravity, no calibration. Players are their own 3D avatars; look images with Nano Banana 2 and a board as template (which board: ask at the look step).
My calls in the approved design: apps read fused sensors and hand samples to the page over the bridge, the page draws the pads and sends on its one WebSocket; pad frames relay host -> TV without a view flush; the TV page runs each minigame and reports places.

## Tried and ruled out
- Camera aiming (Wii way): right from every seat, but phone held like filming, camera permission, screen finder on two platforms, glare. Kept as the upgrade if side seats miss.
- A calibration scene in the TV settings: one couch seat's corners are wrong for up to 8 players around the room.
- Touch stand-ins / HTTPS so browsers get motion: the user wants native apps.
- Host runs minigames in Rust: every steer would wait for a tick and a state stream back.
- Apps with their own connection: repeats seats, tokens, reconnects (same reason as the drawing board).

## Watch out
- Room::flush re-renders and encodes every connection's whole view after EVERY incoming frame; 60 pad frames/s from 8 phones must skip it.
- First build step is a delay gate: over 100 ms phone-to-TV on the funstation stops the project.
- Avatars lack a run and a sit/steer clip: Meshy for all 22, about 130 credits, ask before spending.

In the code: docs/superpowers/specs/2026-11-21-motion-controller-design.md; crates/mediagram-game/src/room_loop.rs, room_views.rs:11 (flush); client/src/phone/app-bridge.ts (bridge); branch feat/controller.
