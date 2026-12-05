# Feldzug — the territory-conquest game

> For agentic workers: use superpowers:subagent-driven-development or superpowers:executing-plans, one phase
> file at a time. Steps are checkboxes.

Branch `feat/feldzug`, worktree `mediagram-feldzug`, from `main` 9ca88ef9 (Spieltisch 0.195.3).

**Goal:** Feldzug playable on the TV with phones: the original's rules and balance on our own map, in the look
the user chose.
**Architecture:** a Spieltisch game like Grand Allee: the Rust host keeps the rules (`src/feldzug/`), the TV page
draws a Blender-baked landscape board with live metal figures, players act on their phones.
**Stack:** Rust (`mediagram-game`), TypeScript + three.js 0.170 (`client/`), Blender 5.3 + Cycles (tools).
**Specs:** look `concept/look-board-and-figures.md` · rules and board structure `research/original-rules-and-board-structure.md`.

## Decisions (user)

- 2026-11-24: landscape board at "step 2 clearly reduced", tin figures under "coloured lacquer" (look document).
- 2026-11-25: "document looks right". Then, with a picture of the original's board: "our needs structured like"
  it. Read as: six regions of 12, 9, 7, 6, 4 and 4 territories with the original's values, the original's links
  between regions and its number of ways into each. Shapes, coasts, names and the arrangement inside a region
  are ours: not Earth, not a territory-for-territory copy.
- 2026-11-28: "yes A", to: the original's network territory to territory, drawn with our shapes, coasts, terrain
  and names. Bots had shown region shares up to 16 points off with the structure counts alone. This replaces "the
  arrangement inside a region is ours" above; the map stays not Earth and carries none of the original's names.
- 2026-11-29: "ugly map structure"; asked what, picked "Territory shapes" and asked "cant we use earth". Earth cut
  into the original's territories would be the original's board, so declined; instead "yes go" to territories
  shaped like countries on our map, same network. Redrawn the same day (`map_dual.py`, `relax_map.py`).

## Phases

| # | Phase | Status |
|---|---|---|
| 1 | [Rules and numbers](phase-01-rules-and-numbers.md): rules module with tests, coded from the rulebook | done 2026-11-25, reviewed, uncommitted |
| 2 | [Map and balance](phase-02-map-and-balance-with-bots.md): our map in that structure, bots, original graph vs ours | done 2026-11-28: the original's network, our drawing; same numbers ([report](reports/feldzug-balance-original-graph-vs-ours-report.md)); worst-case room to phase 3 |
| 3 | [Territories and cards](phase-03-territories-and-cards.md): names, terrain, card looks, where names show | outline |
| 4 | [Event animations](phase-04-event-animations.md): dice, attack, conquest and the rest as storyboards | outline |
| 5 | [Screen mockups](phase-05-screen-mockups.md): TV and phone rendered, user picks | outline |
| 6 | [Board and figures](phase-06-board-and-figures.md): builder, bake, light figures, funstation spike | outline |
| 7 | [Live game and wiring](phase-07-live-game-and-wiring.md): host stages, phone, TV scene, catalogue | outline |
| 8 | [Play test](phase-08-play-test.md): full game in the browser, then on the funstation | outline |

Phases 1 and 2 are full task lists. Phases 3–8 name their deliverables and gates; their task lists are written
when their inputs exist (the map, the user's picks), because each is its own piece of work.
The funstation spike (phase 6, step 1) needs only the study files and may run any time: it is the largest risk.

## Global constraints

- Rules: every coded rule cites its R-number; a rule not in the research file is not coded without asking.
- Names and art are ours: no territory, region or card text of the original anywhere in the repo's shipped files.
- Non-test `.rs` files stay under 200 lines; TV modules under 200 lines, like `client/src/tv/grand-allee/`.
- Pictures before views: every look is rendered, checked at full size, opened and copied to
  `/media/DBI/Altmueller/temp/` before the user is asked; geometry QA before any 3D is shown.
- Heavy Blender jobs (bake, remesh) run under `systemd-run --user -p MemoryMax=…`.
- Commits only on the user's say; each task ends where it could be committed alone. Version: next free
  Spieltisch minor at merge time, all five manifests. `scripts/check.sh` green before merging.

## Review focus (inputs no rule names, each pinned by a test in its phase)

1. The deck runs out in a long game → traded sets are shuffled back in (phase 1, task 4).
2. A phone asleep on its owner's turn, with 5 cards in hand → the house trades, places and ends the turn (phase 7).
3. TV reload or phone reconnect in the middle of a battle → the same scene from the host's state (phase 7).
4. 100 and more armies on one territory → three figures at most, the disc's numeral still fits (phase 7).
5. A player eliminated early waits for the rest of a long game → measured in phase 2, shown to the user.

## Mine, to correct (rules the rulebook leaves open or a phone changes)

- The defender always rolls the most dice allowed; the rulebook lets the defender choose 1 or 2 each roll.
- Out of cards: the traded sets are shuffled into a new deck.
- Two traded cards show territories of the player: the 2 extra armies go on the first one picked.
- 2–6 players as the original, two with the neutral army; no computer opponents; the house plays for an absent player.
- Played to the end (the lobby's length does nothing). If phase 2 measures hours, the rulebook's shorter
  variants come back as a question with the numbers.

## Open

- Sixth seat: orange `#fb8500` instead of the second pink `#f15bb5` in Feldzug? (asked 2026-11-24, unanswered)
- No saved game across a host restart; a TV reload and a sleeping phone are covered by the host's state.
