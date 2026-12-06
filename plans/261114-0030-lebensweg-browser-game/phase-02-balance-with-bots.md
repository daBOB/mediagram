# Phase 2 — Balance with bots

Status: **done for the 2021 edition** (2026-11-25) · Depends on phase 1

## Context
Template: `crates/mediagram-game/src/bin/grand-allee-sim.rs`, `src/grand_allee/bots.rs`. Standing rule: clones keep
the original's balance, measured with bots, not assumed.

## Steps (2021 edition)
- [x] `src/lebensweg/bots.rs`: a coin toss at every choice and per seat for the habits (invest, houses).
- [x] `bin/lebensweg-sim.rs`: N games on the original board (`more` 1.0) and on ours (1.3), 2, 4 and 6 players.
- [x] Measure per board: minutes at the TV's pace, turns, win share per choice, habit and career, loans.
- [x] Tune our board until its shares match the original's; record the table.
- [x] Report: `reports/lebensweg-balance-2021-original-vs-ours-261124-report.md`.

## Outcome (2026-11-25)
The engine of 2026-11-22 was off by up to 12 points: Studium +10 / +12 / +9 at 2 / 4 / 6 players, Geldanlage
+1 / +9 / +11, the short cut at Vorruhestand? +2 / +6 / +5, Hochzeit +7 at 6 players. Five changes brought every choice
within 3 points of the original:

1. A fork's lead in Zahltage grows with the board: Ausbildung has three Zahltage against Studium's none (`stretch.rs`).
2. Geldanlage fields never come twice: 10 as on the original (`stretch.rs`).
3. Haus fields never come twice: 8 as on the original (`stretch.rs`).
4. The arrival bonus is not scaled: 200K, 100K, 50K, 10K as printed (`numbers.rs`, `stops.rs`).
5. Our Geldanlage card has one more step: 10K, 20K, 20K, 30K, 40K, 50K (`Rules::invest_ladder`). The user's call of
   2026-11-25 ("okay the the geldanlage cards"); it brought Geldanlage from +3 / +4 to 0 / +1 at 4 / 6 players
   (−2 at 2 players).

The Geldanlage card is the only card that differs from the original's; no price changed. Game length × 1.19:
4 players 19 min against the original's 16, 6 players 29 against 24.

## Success
Our board's win shares per choice match the original's (± 3 points over 20,000 games); game length known.

## History: the 2000 edition (done 2026-11-14)
No money tuning was needed there: the gaps came from which spaces the stretch doubled, fixed by keeping every kind at
1.3 × along the board. Report: `reports/lebensweg-balance-original-vs-ours-report.md`.
