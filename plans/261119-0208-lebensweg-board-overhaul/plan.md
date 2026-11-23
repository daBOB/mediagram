# Lebensweg: the Lebensberg board, overhauled in Blender

User, 2026-11-19: "use skill blender-director the overhaul 3d board of lebensweg. get better textures use blender
addons, nice shading effects." Follow-ups, 2026-11-20: "the players road should more looks like a street" · "at the
top we can decide early retirement or still working" · "many fields are where a get event cards. we need a screen to
reveal that card during the game" (that one is the game's: `plans/261114-0030-lebensweg-browser-game/`, phases 4–6).

Status (2026-11-21): **re-laid from the user's 2021 board, with the top as their board has it; shown, waiting for the
user's verdict** on the top, the lower and broader mountain, and still on the look and the street. Nothing is in the game
yet: the TV view is phase 7 of the browser-game plan and waits for the concept phases.

## The board since 2026-11-21 (the user's own 2021 copy)

The user sent a photo of the whole board; it is transcribed in
`plans/261114-0030-lebensweg-browser-game/research/spiel-des-lebens-2021-board-from-photo.md`. The prototype's `BOARD` is now
its 14 stretches as kinds in order, × 1.3: **160 fields** (117 on the original, 7 STOPs counted). Discs: Aktion ivory with a
card, Zahltag green, a new peg (Freund, Haustier, Baby, Zwillinge) blue, Haus purple, Beruf rose, Geldanlage orange, STOP red.
Names of stretches and STOPs are ours and placeholders.

**The top** (user, 2026-11-21, in four steps: "the finish line is the retirement house … we get a shortcut to the end
or we do an extra round to the top"; on a flat round on the summit: "i like more the idea at the retirement branch it
goes a ramp with strong inclination to the house or player drives outside to the house"; on a long way of a third of a
turn: "no if we work longer use the full circle and make the house more glamerous, pompous"):
- The STOP "Vorruhestand?" stands on the ledge one whole turn below the road's end; the retirement house stands on the
  summit above it.
- **Ja**: a ramp straight up the wall, 2 m at 38°, two discs on it, one on the level above, then the finish.
- **Nein**: the whole last turn round the mountain to the same finish. Its 17 fields lie 2.6 m apart (1.08 elsewhere):
  the round is the user's, the field count the original's, so the fields are spread, as on a fork's shorter lane.
- **The house** is a palace: ivory walls on a raised sandstone terrace, a portico of four columns under a pediment with
  a gilt sun, a steep slate roof with gilt cresting, two round towers, steps with a red runner between gilt urns, a
  fountain. It faces the finish.
- Discs on the ramp lie on the slope, cars pitch with it. The ramp is its own mesh named like the ledges, so the build
  lays the street on it. The mountain is turned so start and STOP lie as far right and left of the front as each other.

**The mountain changed with the board**, not by choice of look: the 2021 board needs about 144 steps of road instead
of 170 (44 of them the top's full turn). It has 2.3 turns instead of 2.8, is 39 m wide and 6.9 m high; a turn rises
3 m instead of 2.4, so it keeps its height for its width. The road ends 5 m from the middle (3.6 before): room for the
palace.

Checks on this board: `qa_board.py` every count 0 (160 fields on the street, 40,492 tufts). The street's lift is
14 mm instead of 8 (set for a steeper version, kept). Found by the checks on the way, in versions since replaced: a road
along the summit's edge, a ramp crest too sharp for the street, a disc hanging over that crest, a disc half in the
twisted ramp's foot.

Tried and dropped: a loop with two tangent straights on the plateau (never cleared the rim near the road's end); one
more round of the spiral flat on the summit with a straight short cut (shown; the user preferred the ramp; copy in
`~/.cache/lebensweg-board/prototype-flat-round-top-261121.html`); the ramp with a long way of a third of a turn and a
road across the summit (shown; the user wanted the full circle; copy `prototype-ramp-third-turn-261121.html`).

Out of git: `~/.cache/lebensweg-board/board-2000-edition/` (the board before: GLB, blend, pictures) and
`prototype-before-2021-board-261121.html` beside it.

## What changed against the prototype

- **Same board, new surfaces.** The prototype's own geometry is exported as one GLB (1.08 M triangles); layout,
  fields, models and the checked geometry stay, but for the street.
- **Scans at 2K** (Poly Haven, CC0, 20 sets), mapped in world space, so nothing repeats in step.
- **Shading**: turf tinted per life stage; warm grey rock in strata with dark crevices and moss; a wandering snow
  line with snow patches on firs, boulders and roofs; resin water over a pebble bed; streaked falls with spray;
  flocked tree crowns; enamelled field discs; dirt in the corners of buildings.
- **Static grass**: 55,370 tufts and wild flowers by geometry nodes, in the colour of the stage they stand in.
- **Light**: one soft sun, the scanned sky as fill, Cycles bounce light, close-up depth of field, a room backdrop.
- **Colour**: Khronos PBR Neutral, not AgX (AgX greyed the field discs and the autumn trees).
- **The street** (2026-11-20): the gravel strips are gone. One asphalt ribbon is laid through the fields, smooth
  in the bends, 0.82 m wide (gravel: 0.78), with a white line along each edge and one dash between every two fields.
  At a fork the paint stops where the two streets are one surface. Pavements and lamps of the office district stay.
- **The fork on the top terrace** (2026-11-20; replaced on 2026-11-21 by the top above): **Weiterarbeiten** (10 fields, one
  pay day) or **Vorruhestand** (4 fields, a short cut). Along Weiterarbeiten the stage keeps the original's fields
  and mix × 1.3 (34 fields: 5 pay, 8 life, 12 pay-out, 1 collect). Villa am See / Landhaus stay after it.

## Kept (user's earlier decisions)

Lebensberg as a realistic miniature on a table, organic cliffs, waterfall, office district, soft snow line, the
lobby avatars at the wheel, no ageing looks. Cameras: the prototype's overview, four close-ups, one on the new fork.

## Changed without being asked

- Rock is warm grey mountain stone, not red-brown sandstone. Office blocks are smooth plaster (the `concrete` scan
  made them look planked). Snow lies on roofs and trees too; grass stands through the first drifts.
- The table is lighter wood; the stream bed is pebbles. No add-on beyond the bundled glTF importer ("Real Snow" is
  not out for 5.3; scans come from Poly Haven's API).
- Prototype, 2026-11-20: a slit in the rock under the summit is closed (up to 30 cm had no wall where the last turn
  meets the summit; the new layout opened it). The cars' lanes are 10 cm apart, so their wheels stay on the street.
- **The fork as built is not what the user meant** (2026-11-21, with a photo of their 2021 board): the finish is one
  retirement house; before it a STOP "Vorruhestand?" sends a car up a short cut to the house (Ja: a Zahltag and one field) or
  on an extra round to the top (Nein: 13 fields, two Zahltage). The board still shows the fork of 2026-11-20 with two homes.

## Files

- Builder: `crates/mediagram-game/tools/lebensweg-board/` (`lw_street.py` lays the street); reuses `tools/kopfnuss-arena/`.
- Out of git: `~/.cache/lebensweg-board/` (GLB, scans, `lebensberg.blend`, pictures; `gravel-road/` = the first look).
- Sheets: `reports/lebensweg-board-2021-top-palace-and-overview.jpg` (the board as it is now); of the board before:
  `reports/lebensweg-board-before-after.jpg`, `-street-close-ups.jpg`, `-after-overview.jpg`.

## Rebuild

```sh
cd crates/mediagram-game/tools/lebensweg-board
bun export-board-from-prototype.mjs          # 20 s: before shots, cameras.json (with the street's lines), lebensberg.glb
python3 fetch_board_textures.py              # once
E="--python-exit-code 1"                     # without it Blender exits 0 when the script fails
blender -b $E --python build_board.py -- --shots overview,waterfall,start,district,summit,retirement   # full size
blender -b $E --python build_board.py -- --shots start --size 50 --samples 48                          # a look in 20 s
blender -b $E ~/.cache/lebensweg-board/lebensberg.blend --python qa_board.py
```

## Checks (2026-11-20)

`qa_board.py`, every count 0: materials not replaced, images without pixels; the street: all 199 fields on it, no
ground through it, nowhere off the ground, nothing but fields and cars in its edges; tufts: none missing, roots on
the ground, off road and water, below the snow cut, not under buildings, rocks, cars, the shell or a ledge's lip;
mist balls against falls. Found on the way: 170,000 tufts under the foot disc and the hollow mountain, 553 under a
ledge's lip, snow caps on trees on green ledges, the slit under the summit.

Code reviews: `reports/code-reviewer-261119-0208-…` (first build), `reports/code-reviewer-261120-0015-…` (street, fork),
`reports/code-reviewer-261121-2211-…` (the 2021 board and the ramp top). The export now works its cameras out from the board.

## Open

- [ ] User's verdict on the look and the street (sheets in `reports/`).
- [x] The Lebensberg re-laid from the 2021 board, with its top (2026-11-21, section above). A fork with an Abfindung of
      45,000 was built into the rules that day and taken out again (user: "no"); the patch is
      `~/.cache/lebensweg-board/rejected-abfindung-fork-261121.patch`.
- [ ] User's verdict on the top (ramp, full circle, palace) and on the mountain's new size and turn (start front right).
- [ ] Landmarks on the new board are the old props put where they fit (the "family" playground landed a terrace off its
      branch; a balloon stands for the midlife detour): to redo with the fields concept.
- [ ] The game: bake light into the board and measure it on the funstation. Tufts, spray, glints, water and the
      street's paint need runtime counterparts; none is built.
  Not looked at: the prototype's plain tent, mine and chapel, the school's striped roof. Nothing is committed.
