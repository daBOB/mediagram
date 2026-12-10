---
title: "3D stages and avatars are made for the funstation now: native 4K sharpness down to 30 fps, 4096 colour maps, BC7 before ASTC"
author: Andre
date: 2026-12-09
branch: feat/funstation-avatars
id: l-fca22a84
scope: repo
status: active
src: agent
touches:
  - Cargo.lock
  - android/spieltisch/build.gradle.kts
  - crates/mediagram-game/Cargo.toml
  - crates/mediagram-game/client/package.json
  - crates/mediagram-game/client/src/tv/ceremony/ceremony-stage.ts
  - crates/mediagram-game/client/src/tv/grand-allee/grand-allee-assets.ts
  - crates/mediagram-game/client/src/tv/kopfnuss/arena-cast.ts
  - crates/mediagram-game/client/src/tv/kopfnuss/arena-engine.ts
  - crates/mediagram-game/client/src/tv/table/stage-host.ts
  - crates/mediagram-game/tools/make-ceremony-avatars.mjs
---

## Decided
2026-12-09, the user: the avatars "doesn't need to fit anymore into skybox" (the Skyworth TV box); 3D is played on the funstation. Asked to choose, the user took avatars AND canvases (raise every 3D stage to the highest resolution that holds the 30 fps floor, measured on the funstation) and avatar textures colour 4096 / normal 2048 (about 12 MB per avatar, about 260 MB for all 22).
- Every 3D stage (awards podium, Kopfnuss arena, table games) starts at the screen's own resolution and drops once to the scale a slow stretch of frames fits (pixels grow with the scale squared), never climbing back. On the funstation the screen's own is 3840x2160 at devicePixelRatio 4; before, the arena drew at 960x540 and the podium and table games at 1920x1080.
- KTX2 textures go to BC7 before ASTC on any GPU that lists BC7: the funstation's Radeon (Renoir) lists ASTC only as Mesa's software fallback and unpacks it to full RGBA (4x the memory). Mali on the TV box has no BC7 and keeps ASTC.
- Shading stays matte Lambert (an earlier look choice of the user's, not reopened).
- Releases always rebuild the avatar copies from the Meshy files and refuse without them.

## Tried and ruled out
- Avatar files only, stages left as they were: the stages' low canvases (960x540 in Kopfnuss) would hide sharper textures.
- 4096 / 4096 textures: 18 MB per avatar (+310 MB in the APK) for normal detail that only shows close up.
- More triangles: the copies already carry Meshy's full ~51k-triangle mesh; more means regenerating and re-fixing every avatar.
- meshoptimizer extras from its README (attribute-aware or permissive simplification, more compression): the copies are not simplified and geometry plus clips are already about 660 KB of a 4.3 MB file; textures are the rest.

## Watch out
- Spieltisch 0.211.0, on the funstation on 2026-12-09, carried the stale November 15 avatar copies (WebP, 5 clips): the release script only ran the avatar tool when the avatars folder existed, the tool did nothing once the Meshy files moved to the home server, and the leftover 22 files passed the count check.
- A full avatar rebuild at 4096 takes several minutes per release; the Meshy files must be pulled first (scripts/sync-game-assets.sh pull).
- three's KTX2Loader reads workerConfig when its workers start, so the BC7 preference has to be set right after detectSupport, before the first load.

In the code:
- crates/mediagram-game/client/src/tv/render-scale.ts (SLOW_FRAME 1/32, 2.5 s windows, slowest tenth left out), used by ceremony/ceremony-stage.ts (min 1.25), kopfnuss/arena-engine.ts, table/stage-host.ts (re-lays out its HUD on a change)
- crates/mediagram-game/client/src/tv/ktx2-loader.ts, used by ceremony-stage.ts, kopfnuss/arena-cast.ts, grand-allee/grand-allee-assets.ts
- crates/mediagram-game/tools/make-ceremony-avatars.mjs defaults --tex=4096 --ntex=2048
- scripts/release-spieltisch.sh: rm -rf the game-avatars folder, then rebuild
- Funstation probes: `sudo -n waydroid shell -- dumpsys SurfaceFlinger` (GLES extensions), `wm density` (640 = DPR 4)
