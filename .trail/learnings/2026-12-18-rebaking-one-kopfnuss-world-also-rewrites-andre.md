---
title: "Rebaking one Kopfnuss world also rewrites the door hall and evening worlds, so restore those unless they were meant to change"
author: Andre
date: 2026-12-18
branch: feat/kopfnuss-intro-stage
id: l-6bf2239f
scope: repo
status: active
src: agent
touches:
  - crates/mediagram-game/tools/kopfnuss-arena/build_arena.py
---

## Decided
2026-12-18, while adding the staircase world for the show's intro: after baking only the new world, the door hall and evening world files came out changed too (each about 40 KB smaller). Nobody had asked for them to change, so the committed copies were restored and only the new world was committed.

## Watch out
A bake of one world exports more than that world. Before committing, check which world files git shows as modified, and put back any you did not mean to change. Why those two change was not looked into: it may be a change in their source since their last bake, or a difference in the export. The worlds that shipped and that users saw are the committed ones.

In the code: `blender -b --python crates/mediagram-game/tools/kopfnuss-arena/build_arena.py -- --bake --rebake Entrance` modified `client/public/kopfnuss/world-doors.glb` and `world-evening.glb`; restored with `git checkout -- <those two files>`.
