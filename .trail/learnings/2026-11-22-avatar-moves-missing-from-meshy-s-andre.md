---
title: "Avatar moves missing from Meshy's library are made from a written description and fitted to every avatar"
author: Andre
date: 2026-11-22
branch: feat/controller
id: l-00769235
scope: repo
status: active
src: agent
touches:
  - crates/mediagram-game/tools/make-ceremony-avatars.mjs
---

## Decided
- Spielwiese needed a run and a sit-and-steer move on all 22 avatars. The run is Meshy preset Run 3 (action 15). Meshy's library has no driving or steering preset, so the steering move is one Meshy text-to-motion clip (prime, 10 credits), applied to each avatar's rig like a preset (3 credits each). 142 Meshy credits for both on 22 avatars, with the user's yes (2026-11-22).
- The rigs used are the ones made on the Meshy MCP account for Zündstoff (`zuendstoff_rig` in meshy-tasks.json). The older `rig` ids belong to another account and cannot be animated from here.

## Tried and ruled out
- Feeding Meshy's file straight to add-gestures.sh: Run 3 has no keys on two end bones of the head (head_end, headfront), and the skeleton fitter stops with "a joint has no track". Each downloaded file is first passed through prepare_meshy_clip_gltf.py, which gives those bones a still track and gives the clip a clean name (Meshy calls them "Armature|Run_03|baselayer" and "retarget_clip").

## Watch out
- The avatars live only in the main checkout's assets/game-night/avatars; they are not committed on any branch, so a worktree has none. Make TV copies with make-ceremony-avatars.mjs --in=<main checkout>/assets/game-night/avatars/.
- make-ceremony-avatars needs KTX-Software's ktx: it is at ~/.local/opt/ktx, needing PATH and LD_LIBRARY_PATH set.
- Downloading 44 Meshy results in parallel hits a rate limit (the status comes back empty); rerunning fetches only what is missing.

In the code: assets/game-night/avatars/prepare_meshy_clip_gltf.py, add-gestures.sh (pins Run_03 in place), spielwiese-clip-tasks.txt (task ids), crates/mediagram-game/tools/make-ceremony-avatars.mjs (KEEP += Run_03, Sit_Steer).
