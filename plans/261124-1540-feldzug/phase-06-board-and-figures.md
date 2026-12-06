# Phase 6 — Board and figures

Status: outline · Depends on phase 3 (map, names, spots); step 1 depends on nothing

Spec: `concept/look-board-and-figures.md`. Template: `crates/mediagram-game/tools/kopfnuss-arena/` (a lit Cycles
set baked to one atlas, drawn unlit on the TV; `build_arena.py`, `kn_bake.py`, `kn_export.py`).

## Step 1: the funstation spike (may run any time)

Everything shown so far is a Blender render. Before the builder is written, a bare three.js page on the
funstation (`ssh mediagram@192.168.0.42`) draws:

- the stand-in board of the look study, baked once to an atlas;
- the three figures as light versions (a few thousand triangles, detail baked into a normal and a cavity
  picture), with a metal material and one small room picture for reflections;
- 126 figures and 42 discs, the most a full board holds, from the TV camera and from the close-up.

It answers: does the metal read as metal without ray tracing; does the baked resin sea hold from the close-up
camera; are the 1,400 trees one merged baked mesh or instances; what is the frame rate. Two pictures side by
side (Cycles, funstation) go to the user. If the metal fails, the fallbacks are named with pictures before
anything else is built.

## The builder

`crates/mediagram-game/tools/feldzug-board/`, the study scripts moved in and split by concern, reading
`maps/feldzug-world.json`, `tools/feldzug-map/ids.png` and the spots:

| Output in `client/public/feldzug/` | Holds |
|---|---|
| `feldzug-board.glb` | baked terrain, sea, tray, trees, houses; per land an empty for the disc and three for figures, named by land index; the TV camera |
| `feldzug-figures.glb` | soldier, rider, cannon, the disc; base plate as its own material |
| the room picture | what the metal reflects |

Budget: both files together under 8 MB (Kopfnuss 4.9 MB, Grand Allee 6.6 MB).

## Steps

- [ ] Step 1 above, and the user's yes to the funstation picture.
- [ ] Builder: map → terrain, masks, trees, houses, borders, sea routes → bake under a memory cap → export.
      One set again and export again in seconds, like `--rebake`.
- [ ] Light figures: retopology, UVs, bake from the sculpts in `~/.cache/feldzug-board/tin-figures/`;
      the sculpts and their Meshy task ids are in the look document.
- [ ] Blender asset QA on every mesh and review sheets from all sides, before anything is shown.
- [ ] `client/tests/feldzug-assets.test.ts`, like `kopfnuss-arena-assets.test.ts`: 42 lands with four empties
      each, matching `maps/feldzug-world.json`; the files within the budget.

## Success

The funstation draws the real board with a full set of figures at its display rate, and the user has
approved that picture next to the Cycles one.
