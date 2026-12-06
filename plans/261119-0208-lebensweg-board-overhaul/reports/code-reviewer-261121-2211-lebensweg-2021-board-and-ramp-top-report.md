# Code review: the board re-laid from the 2021 copy, and its top (2026-11-21)

Reviewer: `code-reviewer` agent, reading only. The page changed four times under it (the top went from a flat round to the
ramp while it read); its findings hold for the page of 22:36. It could not write this file; these are its findings as
returned, with what was done about each. Scope: the prototype page and `export-board-from-prototype.mjs`.

Verdict: the 14 stretches, `stretch` and the street's lines are right; the ramp top measured clean but for one disc.

## Findings

| # | Finding | Done |
|---|---|---|
| 1 | The ramp's top disc hung over the rounded crest: 7 cm of air under its uphill rim | The crest's rounding is 30 cm (was 50) and the three discs sit on the ramp's even part only. Measured after: no disc's rim more than 1 mm off its ground |
| – | Found on that measurement: the ramp's first disc 4.6 cm in the ground on one side, 1.6 cm in the air on the other (the ramp is twisted: its foot follows the ledge's climb) | Discs lie on the full slope under them, across as well as along |
| 2 | "No room for family": the Familie branch had no building since the ramp | Sited from the stretch after the fork, where the ledge has room |
| 3 | The comment promised "the original's mix"; the stretch never repeats a Zahltag: 16 of 153 fields against 16 of 117 | Comment says what it does and that it is a placeholder: the rules lay the board that keeps every kind's share |
| 4 | Cameras kept by hand drifted when the mountain turned (the district shot aimed 3 m off) | The export works every shot out in the page from what it is of |
| 5 | Variant C: a top field off the board got a NaN height (no `pierY`) | Falls back to the water's height, then 0 |
| 6 | Leftovers: `house`, `slope`, two comments, the log's angle (37° printed, 39.6° the even part) | Removed, corrected. `PROPS.mine` and `PROPS.farm` stay unused until the landmarks are redone |
| 7 | The demo's driver never passed Baby, Zwillinge or the ramp, so twins and the cars' pitch never ran | The driver takes Familie and the ramp |
| 8 | HUD: "160 Felder" counted the 7 STOP discs | Says "160 Scheiben, 7 davon STOPs" |

Not changed: `stretch` repeats a Zahltag only if a stretch has fewer other fields than extras (not on this board);
discs on the summit and the ramp all show age 67 in the demo's HUD (they have no place on the trunk).

## Found fine

All 14 `seq` strings equal the transcription letter for letter (117 fields, kind totals as counted); `stretch` gives
round(n × 1.3) everywhere, 153 in all, and cannot spin. `underRoad`'s signs; selection and build call it alike. The
street: main line 112 points, five side lines of 14, 9, 12, 18 and 5, the last one STOP → three ramp discs → finish; no two
forks back to back. Closest pair of discs 11 cm rim to rim (Prüfung STOP and Ausbildung's last). Variants B and C load.

## Open

- On the summit the stream comes out of a headwall under the road, with no source, wherever that road runs within 2 m of
  the rim. Meant (there is no room for a pool there, and the house stands beyond the road); the user has not seen it named.
- The reviewer left notes in `crates/mediagram-game/tools/lebensweg-board/.claude/agent-memory/code-reviewer/` (untracked,
  inside the tools folder: keep them out of a commit of it) and pictures of the flat round in `/tmp/lw-review/`.
