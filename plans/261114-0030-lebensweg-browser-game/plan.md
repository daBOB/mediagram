# Lebensweg — the playable game, first in the browser

Branch `feat/lebensweg-board-overhaul` (worktree `mediagram-lebensweg-board`, on `main` 0.195.3 since 2026-11-24).
The 2000 edition's engine went to `main` from `feat/lebensweg` (`2452886f`); that branch and its worktree are gone.
Look: prototype on `prototype/lebensweg` (`plans/261112-0055-lebensweg/`, commit `f157740e`).

## Decision (user, 2026-11-14)

"can we start it as browser game ?" → a **Spieltisch game** like Grand Allee: the Rust host keeps the
rules, the TV page (`/tv`) shows the Lebensberg, every player spins and picks on their phone, the lobby
avatars drive the cars. The TV page is played in a desktop browser first (live light runs on a PC
graphics card); the TV box follows after the bake, with no rewrite. Not chosen: a one-browser hot-seat
game (would be a second build later).

## What already exists and is reused

- Host, lobby, avatars, seats, absent players' turns (`house_at`), game log: `crates/mediagram-game/src/`.
- Phone: `PhoneScreen::Sheet` (money lines + options + clock), as Grand Allee uses it. No new phone screen.
- TV: the prototype's board code (terrain, road, waterfall, district, cars with avatars, camera, HUD).
- Template for a money board game: `src/grand_allee/` (rules, bots, live loop, views) and `bin/grand-allee-sim.rs`.

## Phases

| # | Phase | Status |
|---|---|---|
| 1 | [Rules and numbers](phase-01-rules-and-numbers.md): the original's rules, money × 1.3, Rust rules module with tests | built for 2021 (2026-11-22), open questions in the phase |
| 2 | [Balance with bots](phase-02-balance-with-bots.md): `lebensweg-sim`, original board vs ours | done for 2021 (2026-11-24); the Geldanlage ladder is the user's call |
| 3 | [Fields](phase-03-fields.md): a title, story and tile look for every field; staging of the STOPs and forks | waits for the 2021 board |
| 4 | [Cards](phase-04-cards.md): Aktion, Beruf, Haus, Geldanlage (2021 edition): texts, pictures, where they show. First draft of 86 cards with pictures: `concept/cards.md` | in progress |
| 5 | [Event animations](phase-05-event-animations.md): a storyboard per event, key frames rendered, game length re-measured | pending |
| 6 | [Screen mockups](phase-06-screen-mockups.md): TV and phone rendered, user picks before views are written | pending |
| 7 | [TV board and wiring](phase-07-tv-board-and-wiring.md): prototype ported into modules, game registered | pending |
| 8 | [Play test in the browser](phase-08-play-test-in-browser.md): full game with phones, screenshots, QA | pending |

Concept first (user, 2026-11-14): "We are still a long way from finishing the concept phase. We still need to
define the fields and cards, as well as the event animations." Phases 3–5 are that concept; no views before it.

**The original is the 2021 edition, the user's own copy (Hasbro F0800), since 2026-11-21.** The user sent a photo of
its ending and photographed its cards; asked which edition to follow, they picked "2021, my board" over the 2013 plan
and over today's rules. It has Aktion, Haustier, Geldanlage, Haus and Beruf fields, a "Vorruhestand?" STOP before one
retirement house, and (user's pick) a bonus by order of arrival there. Research so far:
`research/spiel-des-lebens-2021-rules.md` (Hasbro's booklet: bonus 200K, 100K, 50K, 10K) and
`research/spiel-des-lebens-2021-ending-and-cards-from-photos.md` (the ending, all 86 cards) and
`research/spiel-des-lebens-2021-board-from-photo.md` (the whole board: 117 fields, 5 STOPPs, one finish). The plan for the
rules on this edition is at the top of phase 1 and waits for the user's OK.

Before that, the original was the 2013 German edition (user, 2026-11-14: "we need to get closer to Spiel des Lebens", with its
rules sheet). Phases 1–2 were done on the 2000 US edition: done there, to redo on the 2013 rules and board.
Rules and what changes: `research/spiel-des-lebens-2013-rules.md`. Board: 151 spaces read from two board photos
(`research/spiel-des-lebens-2013-board-from-photos.md`, ~30 rows partial). Cards: only the life tiles found
(`research/spiel-des-lebens-2013-cards-from-photos.md`, 2015 printing); career, house and investment values missing.

## Key dependencies

- Phase 1 needs the research (`research/original-rules-and-numbers.md`).
- Phase 7 waits for the user's picks in phases 3–6 (standing rule: renders before views).
- Version: Spieltisch line, next free minor at merge time (above 0.191.0: main and the funstation run it), all five manifests; check main's version right before committing.

## Out of scope (later)

- TV box: baked light, KTX2 atlases, merged meshes (open item of the look prototype).
- A shared board-graph engine: Lebensweg's graph stays in its own module until a second graph board needs it.
- Ageing looks on the drivers (user: "no forget the ageing").

## Open questions

- Geldanlage: one more step on the pay-out ladder (10K, 20K, 20K, 30K, 40K, 50K)? It is the last choice more than
  3 points off the original (+3 to +4); the step brings it to 0 / +1. See phase 2.
- Game length: bots at an assumed pace: 4 players 19 min (original 16), 6 players 29 (24). A test night measures it.
- The amounts on the user's board, checked against the German booklet.
