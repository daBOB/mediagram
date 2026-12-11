---
title: "A bot-played show only proves sound and films with a TV page watching, and a headless browser cannot judge the round films"
author: Andre
date: 2026-12-11
branch: main
cost: { minutes: 90, tokens: 862180 }
id: l-0647391d
scope: repo
status: active
src: agent
touches:
  - Cargo.lock
  - android/spieltisch/build.gradle.kts
  - crates/mediagram-game/Cargo.toml
  - crates/mediagram-game/client/package.json
  - crates/mediagram-game/client/src/tv/kopfnuss/KopfnussBumper.tsx
  - crates/mediagram-game/client/src/tv/kopfnuss/arena-engine.ts
  - crates/mediagram-game/client/src/tv/kopfnuss/arena-worlds.ts
  - crates/mediagram-game/client/src/tv/kopfnuss/host-lines.ts
  - crates/mediagram-game/client/src/tv/kopfnuss/host-moments.ts
  - crates/mediagram-game/client/src/tv/kopfnuss/host-voice.ts
---

## Decided
2026-12-11, after the user's "run a test game and check also if the host sounds are working": a whole Kopfnuss show was played by four bot phones on a dev host with the TV page open in a headless browser, and a small recorder on that page wrote down every film, sound and host line with the stage it began in. That is the check for anything the TV plays: the bots alone prove only that the show runs through. The run found five faults no unit test had: the host's first line was lost (it came before his list of lines had loaded), a word on an answer ran into the next vote or film (the show's own question is followed by a vote or a round film, never by the next question), he hovered outside the picture at the doors and behind the question card over the floor answers, and a round film given up for starting late played on unseen.

## Tried and ruled out
- Starting the bots with --start while a TV page is open, and pressing a key on the lobby for sound permission first: the run ended in a plain quiz that had started by itself. Cause not found. What works: bots sit down and choose Kopfnuss, then Enter on the TV page starts the show, and that key press is also the gesture the browser wants before it plays sound.
- Running the test suites beside it: at load 41 the browse server stopped answering, its command-line tool started a fresh one with an empty page, and the recording was gone.
- Judging the round films in that browser: it draws on the processor and shows a film's first picture after 0.7 to 0.9 s, and the TV gives a film 0.9 s before it shows the round's name instead. With the film render paused 8 of 8 played in one run and 2 of 8 in the next. Films have to be watched on a real box.

## Watch out
- The game's own sounds (Web Audio) are created when Kopfnuss appears, after the Enter press, and stay silent until another key: press F9 once the show runs. On the box the WebView allows sound without a gesture.
- A pause event also fires at a media element's natural end, so "paused" in the recorder's data is not proof that a line was cut.
- The host's lines are mostly 4 to 6 s and the show's stages 4 to 5 s. A line is only picked if it ends before the next clock, so a stage that is too short silences him without any error.

In the code: the tools live outside the repo in ~/.cache/kopfnuss-arena/show-look/controller/ (test-game-prepare.sh, test-game-run.sh, test-game-probe.js, test-game-report.py, kopfnuss-bots.mjs), described in ~/.cache/kopfnuss-arena/show-look/README.txt. Host voice: crates/mediagram-game/client/src/tv/kopfnuss/host-moments.ts, host-lines.ts, host-voice.ts; film start rule: kopfnuss-bumper.ts (FILM_MS, LATE_MS).
