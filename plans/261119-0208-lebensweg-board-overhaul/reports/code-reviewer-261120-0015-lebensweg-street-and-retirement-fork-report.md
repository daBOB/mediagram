# Code review: the street and the retirement fork (2026-11-20)

Reviewer: `code-reviewer` agent, reading only (Cycles held all cores). It replayed `lw_street` in numpy on the real
`cameras.json` and read the node names in the GLB. It could not write this file; these are its findings as
returned, with what was done about each.

Scope: `lw_street.py` (new), `lw_terrain.street`, `build_board.py`, `qa_board.py::street_checks`, the `STREETS`
lines of the export, and the prototype diff (fork, summit wall, car lanes).

Verdict: nothing breaks a rebuild of today's board. Two latent ways to a silently wrong street, one claim about
the board's mix that did not survive the × 1.3 rounding, two gaps in the checks.

## Would corrupt a rebuild (latent)

| Finding | Done |
|---|---|
| A stopped export leaves the new GLB beside the old `cameras.json`: the build lays the street through the old fields without an error | The upload deletes `cameras.json` first; a half export now fails at the build's first line |
| Two forks back to back: the way from one second branch to the next is never laid, and no check sees it | The export stops with that message. Today a run or STOP lies between all forks |

## Board data

The fork's comment and the plan said the working route keeps the original's mix. True in the listed numbers
(16 + 8 + 2 = 26; pay 4, life 6, minus 9, plus 1), but every stretch is rounded on its own after × 1.3: the board
had 6 pay days and 7 life fields there instead of 5 and 8.

Done: split changed to run 3/3/6/1, Weiterarbeiten 1/2/3, Lebensabend life 1. The exported board now counts 26 pay
and 48 life fields (27 and 47 before), which is the old board plus Vorruhestand's one life field. Weiterarbeiten
therefore carries one pay day, not two. What the two ways give is still the user's to decide.

## Checks

| Finding | Done |
|---|---|
| `v.index % 3 != 1` tied the edge test to the ribbon's row of three | Every vertex is tested; fields and cars are excluded by their root's name |
| Nothing counted faces turned down, the one thing the ribbon can get wrong silently | New count |
| The curve leaves the straight line between fields by up to 11 cm, the prototype keeps things clear of the line only | Comment corrected; the count for this build is 0 |

## Cosmetic

- A dead end's 0.31 m run-out was a knot of the curve: overshoot after long stretches, folding from 2.4 m (Landhaus
  is 2.2 m). Now the curve runs through the fields only and the run-out is straight.
- A branch's dusty verge lay across the main way's lane in a fork's mouth. The verge is now off where `lw_marks` is.
- The piece of rock that closes the slit restarted the texture's run in the prototype (a smooth strip in the
  "before" picture). It carries on the ledge wall's run now; the dead `if (pw)` is gone.
- The HUD's "Original" count included Vorruhestand's three fields. The branch is marked as ours and left out.
- Stale docstrings and comments in `lw_terrain.py`, `qa_board.py`, `lw_street.py` corrected.

## Found fine

Catmull-Rom indices, the dash counter (a whole number at every field on all six lines), joins and mouths, face
winding (0 of 5,698 down), UV and attribute order, the ray cast's fallback, `STREETS` against `routeFor`, Map Range
SMOOTHSTEP with From Min > From Max (Cycles source), the build's ordering, no leftover of the gravel road, all 20
scans used, the `pw` wall fix, files under 200 lines.

## After the fixes

Export 20 s. `qa_board.py`: every count 0 (199 fields on the street, 55,370 tufts, no faces down).

## Unresolved

- `crates/mediagram-game/src/lebensweg/board.rs` on `feat/lebensweg` has no retirement fork: the rules and the bots
  do not know it. Intended until the user says what the two ways give.
- Not checked by the reviewer or by me: the shader in Eevee (the board renders in Cycles).
