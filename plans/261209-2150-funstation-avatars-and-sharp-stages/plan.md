# Avatars and 3D stages made for the funstation (Spieltisch 0.223.0)

User, 2026-12-09: "the avatars can be optimized for our funstation and doesn't need to fit anymore into skybox".
Chose: avatars **and** canvases (highest resolution that keeps the 30 fps floor, measured on the funstation);
textures colour 4096 / normal 2048. Shading stays matte Lambert (earlier user look choice, not reopened).

## Found
- Funstation (Renoir Vega, 1 GiB carve-out, Mesa 26 GLES 3.2) renders Android at 3840x2160, DPR 4 → TV page is
  960x540 CSS. Stages drew at: Kopfnuss arena 960x540 (pixel ratio 1), podium + table games 1920x1080 (cap 2).
- Mesa lists ASTC (software fallback, no HW decoder) and BC7 (native). three's KTX2Loader takes ASTC first →
  avatars unpacked to RGBA on upload (4× memory).
- Installed Spieltisch 0.211.0 carries the stale Nov 15 avatar copies (WebP, 5 clips): the release script ran the
  avatar tool only if the folder existed, and the tool did nothing once the Meshy files moved to HomePi.

## Steps
- [x] `src/tv/render-scale.ts`: start at the screen's own resolution, drop to the scale a slow stretch fits; used by
      ceremony, arena, table host (replaces the ceremony's own stepper; box DPR 2 keeps its 2 as the start)
- [x] `src/tv/ktx2-loader.ts`: BC7 before ASTC when the GPU has BC7; used by ceremony, arena cast, Grand Allee
- [x] `make-ceremony-avatars.mjs` defaults 4096 / 2048; refuses with no avatars
- [x] `release-spieltisch.sh` always rebuilds the avatars (rm the folder first)
- [x] tests: render-scale, ktx2-loader
- [x] test build on the funstation: scales the stages settle at, fps, BC7 in use, look at 4K
- [x] docs (system-architecture: ceremony avatars section, changelog)
- [ ] review, check.sh, commit; merge to main once the queued Kopfnuss branches (0.218–0.222) are in

## Review
Renumbered 0.219.0 → 0.223.0 on 2026-12-10: the Kopfnuss branches waiting to merge hold 0.218–0.222.

Funstation, 0.223.0 sideloaded over the channel's 0.217.0 on 2026-12-11 (user's go), four bots, page measured over
WebView DevTools (rAF timing, the same the adaptive scale uses):
- Kopfnuss arena: 3532x2008 (scale 4) the whole game, 45–67 fps per 4 s sample (frames at 16.7 / 25 ms)
- podium: 3532x1664 (scale 4), 86 fps
- Zündstoff (table stage): 3840x2160 (scale 4), 50 fps, but with flat figures: its loader had no KTX2 (found in review)
- no stage stepped down; the step-down path and the table HUD's re-layout after it are covered by the unit test only
- WebGL offers EXT_texture_compression_bptc and WEBGL_compressed_texture_astc → BC7 is taken
- GPU memory: VRAM (1 GiB carve-out) full throughout, GTT 0.85 GB in the lobby → up to 2.0 GB in games
- 4096 avatars look crisp on the podium at 4K (screenshot reviewed); avatar ~800 px tall there
- build: 22 avatars 245 MB, about 1 min each; APK 387 MB

Review (code-reviewer, 2026-12-11), fixed:
- Zündstoff's GLTFLoader had no KTX2Loader: UASTC copies (made since 0.192.8) failed → flat figures; only the stale WebP
  copies ever worked. Now ktx2Loader(renderer), disposed after the seats load. Not yet seen on the funstation.
- arena confetti: custom point shader sized in buffer pixels, tuned at ratio 1 → shared `pixelRatio` uniform
- a pause (background) or a run of loads could fill a window and lower the scale for good → each frame counts
  at most 0.1 s, also towards the window's 2.5 s (tests: pause, six 500 ms stalls; both fail without the cap)
- release script swaps the avatars in only when the new set is finished (made under android/spieltisch's Gradle output dir)
- tool: a missing --in folder gives the "sync-game-assets.sh pull" message, not ENOENT
Left: displays at ≤32 Hz would drop every stage to its floor (the funstation runs 120 Hz); merge conflicts with
feat/kopfnuss-worlds in arena-engine.ts / arena-cast.ts (re-apply the renderScale / ktx2Loader lines).
check.sh: all steps pass except code_standards (crates/mediagram-game/src/room.rs is 201 lines on main since 444229fb).
