# Lebensweg balance on the 2021 rules: the original board against ours (bots)

Date 2026-11-24. Tool: `cargo run --release -p mediagram-game --bin lebensweg-sim -- --games 20000`
(`crates/mediagram-game/src/bin/lebensweg-sim.rs`, bots `src/lebensweg/bots.rs`, recorder `src/lebensweg/play.rs`).
20,000 games per row; a fair share is 1.00 (wins × players ÷ seats); ±0.02 is noise for a choice, ±0.04 for a career.
The 2000 edition's report is `lebensweg-balance-original-vs-ours-report.md`.

**Original** = the user's 2021 board (117 fields, board × 1.0, the booklet's money). **Ours** = every stretch × 1.3
(160 fields with STOPs and Start). Bots: a coin toss at every choice (path, Hochzeit, Nachwuchs, Vorruhestand) and
per seat for the habits (invests or not, buys houses or not), so every way is compared fairly; best career by salary.
The original seats 4; its rows for 6 are the same rules with six cars.

## Result

State of 2026-11-24, before the extra step on the Geldanlage card; the numbers with it are in the section
"Built 2026-11-25" below.

| Board | Players | Minutes p50 (p10–p90) | Turns / player | Studium / Ausbildung | Hochzeit ja / nein | Kinder ja / nein | Freie Fahrt / Krise | Vorruhestand ja / nein | Geldanlage / keine | Haus / keins | Winner worth p50 | Seats with loans |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| original | 2 | 8 (7–9) | 18 | 1.05 / 0.95 | 0.99 / 1.01 | 1.02 / 0.98 | 1.03 / 0.97 | 0.90 / 1.10 | 1.03 / 0.97 | 1.02 / 0.98 | 1330k | 5 % |
| original | 4 | 16 (14–17) | 18 | 1.13 / 0.87 | 1.02 / 0.98 | 1.04 / 0.96 | 1.02 / 0.98 | 0.83 / 1.17 | 1.23 / 0.77 | 1.08 / 0.92 | 1360k | 4 % |
| original | 6 | 24 (22–25) | 18 | 1.09 / 0.91 | 1.03 / 0.97 | 1.03 / 0.97 | 0.98 / 1.02 | 0.82 / 1.18 | 1.49 / 0.50 | 1.10 / 0.90 | 1480k | 5 % |
| ours | 2 | 9 (8–10) | 23 | 1.05 / 0.95 | 0.96 / 1.04 | 1.02 / 0.98 | 1.00 / 1.00 | 0.90 / 1.10 | 1.03 / 0.97 | 1.02 / 0.98 | 1695k | 5 % |
| ours | 4 | 19 (17–21) | 23 | 1.14 / 0.86 | 0.99 / 1.01 | 1.05 / 0.95 | 0.98 / 1.02 | 0.84 / 1.16 | 1.26 / 0.74 | 1.10 / 0.90 | 1745k | 5 % |
| ours | 6 | 29 (27–31) | 23 | 1.09 / 0.91 | 1.03 / 0.97 | 1.03 / 0.97 | 0.94 / 1.06 | 0.82 / 1.18 | 1.53 / 0.46 | 1.11 / 0.89 | 1910k | 6 % |

Gap ours − original in points of win share, at 2 / 4 / 6 players (the first value of each pair):

| Choice | Before (2026-11-22 engine) | Now |
|---|---|---|
| Studium | +10 / +12 / +9 | 0 / +1 / 0 |
| Hochzeit ja | −3 / 0 / +7 | −3 / −3 / 0 |
| Kinder ja | −1 / −3 / −2 | 0 / +1 / 0 |
| Vorruhestand ja | +2 / +6 / +5 | 0 / +1 / 0 |
| Geldanlage | +1 / +9 / +11 | 0 / +3 / +4 |
| Haus | 0 / +3 / +1 | 0 / +2 / +1 |
| Freie Fahrt (the spinner decides, no choice) | −1 / −1 / +1 | −3 / −4 / −4 |

60,000 games at 4 players confirm it: Studium +1, Hochzeit −1, Kinder +1, Vorruhestand +1, Geldanlage +4, Haus +2,
Freie Fahrt −5. Every choice is within 3 points of the original except Geldanlage (+3 to +4).

Careers retired with, 4 players, 60,000 games (win vs fair), original / ours: Arzt 1.80 / 1.85 · Anwalt 1.31 / 1.30 ·
Astronom 1.03 / 1.03 · Ingenieur 0.97 / 0.95 · Bürgermeister 1.00 / 0.98 · Tierarzt 0.75 / 0.72 · Pilot 0.67 / 0.57 ·
Steuerberater 0.56 / 0.50 · Meteorologe 0.51 / 0.50 · Lehrer 0.21 / 0.19 · Uhrmacher 1.33 / 1.35 · Koch 1.11 / 1.14 ·
Bergretter 1.10 / 1.05 · Radiomoderator 0.81 / 0.78 · Skilehrer 0.63 / 0.63 · Bergführer 0.61 / 0.58 ·
Musiker 0.43 / 0.42 · Holzschnitzer 0.45 / 0.39 · Schauspieler 0.35 / 0.32 · Schneider 0.32 / 0.28.
All within ±6 except Pilot (−10, already −12 before the tuning).

Game length: × 1.19 (4 players 19 min against 16; 2 players 9 against 8; 6 players 29 against 24), 23 turns a
player against 18. The pace is assumed (`play.rs`), so the ratio is what the bots know.

## What the bots changed

The first stretch (2026-11-22) kept every kind at 1.3 × along the board and never copied a Zahltag on a fork's branch.
Four changes, all in `src/lebensweg/stretch.rs` but the last:

1. **A fork's lead in Zahltage grows with the board.** Ausbildung has two Zahltage, Studium none. The old rule froze
   both and put the missing Zahltage on the road, where every car passes them (5 became 9). So Ausbildung's lead of
   two stayed two on a board 1.3 × as long, and Studium won 12 points more. Now Ausbildung's last Zahltag comes twice
   (three against none; 2.6 would be exact). Studium is back at the original's share at 2, 4 and 6 players.
2. **Geldanlage fields never come twice** (10, not 13). Every one is a chance to buy, and with more chances more
   investors bought, and earlier. It also took the second Geldanlage out of the Hochzeit branch, which made
   Hochzeit win 7 points more at 6 players. Geldanlage: +9 / +11 → +4 / +5 at 4 / 6 players.
3. **Haus fields never come twice** (8, not 11), for the same reason. Haus: +4 → +2 at 4 players, and Geldanlage
   one point closer (+3 / +4).
4. **The arrival bonus is not scaled**: 200K, 100K, 50K, 10K as printed (it was 260K, 130K, 65K, 13K;
   `numbers.rs`, `stops.rs`). The long way at Vorruhestand? has two Zahltage against one on the short cut; 2.6 cannot
   be laid, and with a bonus × 1.3 the short cut won 6 points more. With the printed bonus it matches (0 / +1 / 0).

The board now: Aktion 85 (original 60), Zahltag 20 (16), Geldanlage 10 (10), Haus 8 (8), Freund 10 (8), Beruf 9 (7),
Haustier 7 (5), Baby 3 (2), Zwillinge 1 (1): 152 fields, 7 STOPs and Start. `lebensweg-sim --fields` lists them.

## Tried and not taken

| Change | Result | Why not |
|---|---|---|
| A third Zahltag on the long way at Vorruhestand? | Vorruhestand ja 0.84 / 0.75 / 0.75 (original 0.90 / 0.83 / 0.82) | 8 points too far the other way |
| Each fork branch stretched on its own (no kind doubled by the running count) | Hochzeit ja 0.96 / 0.94 / 0.93 | 5 to 7 points too low |
| Hochzeit and Nachwuchs for 50K instead of 65K | Hochzeit ja 0.98 / 1.02 / 1.05, Kinder ja 1.04 / 1.08 / 1.05 | moves the gap from Hochzeit to Kinder |
| Geldanlage for 80K or 100K instead of 65K | Geldanlage −2 / −5 points at 4 players | weak, and an odd price |
| Beruf fields also never twice | no choice moved more than 1 point | not needed |
| A longer pay-out ladder alone, Geldanlage fields still × 1.3 | Geldanlage 1.25 at 4 players, Hochzeit ja still 1.10 at 6 | does not fix Hochzeit |

## Built 2026-11-25: one more step on the Geldanlage card

Geldanlage was the one choice still outside 3 points (+3 to +4). The user took the extra step ("okay the the
geldanlage cards"): our card pays **10K, 20K, 20K, 30K, 40K, 50K**, the original's 10K, 20K, 30K, 40K, 50K
(`Rules::invest_ladder` in `numbers.rs`; the original board keeps its five steps). The original's rows are unchanged.

| Board | Players | Minutes p50 (p10–p90) | Turns / player | Studium / Ausbildung | Hochzeit ja / nein | Kinder ja / nein | Freie Fahrt / Krise | Vorruhestand ja / nein | Geldanlage / keine | Haus / keins | Winner worth p50 | Seats with loans |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| ours | 2 | 9 (8–10) | 23 | 1.06 / 0.94 | 0.96 / 1.04 | 1.02 / 0.98 | 1.01 / 0.99 | 0.90 / 1.10 | 1.01 / 0.99 | 1.02 / 0.98 | 1690k | 5 % |
| ours | 4 | 19 (17–21) | 23 | 1.15 / 0.85 | 1.00 / 1.00 | 1.05 / 0.95 | 0.98 / 1.02 | 0.84 / 1.16 | 1.23 / 0.77 | 1.11 / 0.89 | 1732k | 5 % |
| ours | 6 | 29 (27–31) | 23 | 1.10 / 0.90 | 1.03 / 0.97 | 1.03 / 0.97 | 0.95 / 1.05 | 0.82 / 1.18 | 1.50 / 0.50 | 1.12 / 0.88 | 1890k | 6 % |

Gap ours − original at 2 / 4 / 6 players: Studium +1 / +2 / +1 · Hochzeit ja −3 / −2 / 0 · Kinder ja 0 / +1 / 0 ·
Vorruhestand ja 0 / +1 / 0 · **Geldanlage −2 / 0 / +1** · Haus 0 / +3 / +2 · Freie Fahrt −2 / −4 / −3.
60,000 games at 4 players: Studium +2, Hochzeit −1, Kinder +2, Vorruhestand +1, Geldanlage +1, Haus +2, Freie Fahrt −4.
Every choice is within 3 points of the original.

Careers, 4 players, 60,000 games, original / ours: Arzt 1.80 / 1.87 · Anwalt 1.31 / 1.31 · Astronom 1.03 / 1.02 ·
Ingenieur 0.97 / 0.94 · Bürgermeister 1.00 / 0.99 · Tierarzt 0.75 / 0.72 · Pilot 0.67 / 0.56 ·
Steuerberater 0.56 / 0.48 · Meteorologe 0.51 / 0.48 · Lehrer 0.21 / 0.18 · Uhrmacher 1.33 / 1.35 · Koch 1.11 / 1.15 ·
Bergretter 1.10 / 1.05 · Radiomoderator 0.81 / 0.77 · Skilehrer 0.63 / 0.61 · Bergführer 0.61 / 0.56 ·
Musiker 0.43 / 0.40 · Holzschnitzer 0.45 / 0.38 · Schauspieler 0.35 / 0.30 · Schneider 0.32 / 0.26.
Within ±8 except Pilot (−11). Against the run without the step every career moved 0 to 2 points, inside a career's
noise, but in one direction: the best-paid job up, the low-paid ones down. With investments paying less, the salary
counts for more.

## Unresolved

- Lebensmitte: Krise now pays a little more than Freie Fahrt (4 points at 4 and 6 players). The spinner decides it,
  so no player can use it. The printed bonus, which fixed Vorruhestand?, is what moved it.
- Pilot wins 11 points less than on the original (10 before the Geldanlage step, 12 before the tuning). The careers
  spread a little wider with the step: Arzt +7, Steuerberater −8, Holzschnitzer −7.
- The look prototype stretches the board with its own placeholder rule, so the Blender board's field colours do not
  follow this list yet. Phase 7 lays the TV board from the host's fields.
- Pace is assumed; a test night measures it.
- Bots play simple habits; shares hold for these bots only.
