# Phase 1 — Rules and numbers

Status: **built for the 2021 edition** (2026-11-22, user: "lets implement 2021 rules"; "As built for 2021" below) ·
the 2000 edition's engine it replaced: history under "Built for the 2000 edition" · Priority: first

## Redo on the 2021 edition (plan, 2026-11-21)

Sources: `research/spiel-des-lebens-2021-rules.md` (Hasbro's booklet), `…-2021-board-from-photo.md` (117 fields, 5 STOPPs,
one finish), `…-2021-ending-and-cards-from-photos.md` (20 careers, 11 houses, 55 action cards).

**Ours stays ours:** the name, the Lebensberg and its layout, every text, the careers' and houses' names and pictures,
the drivers. **From the original:** the rules, the board's structure and order of field kinds, the numbers.

### What the engine becomes (`src/lebensweg/`, the 2000 rules are replaced, not kept beside)

| Part | 2021 |
|---|---|
| Board | The 14 stretches in their order, × 1.3 by the stretcher (Geldanlage and Haus fields keep their number, phase 2); 5 STOPPs; the midlife fork is decided by the spin's colour, the other three by the player; one end. |
| Field kinds | Aktion, Zahltag, a peg (Freund, Haustier, Baby; Zwillinge two), Haus, Beruf, Geldanlage. No life tokens, taxes, career fields, stocks, insurance. |
| Zahltag | Passing pays the salary, landing the bonus salary instead. |
| Start | 250K. Hochschule: 100K at once, exam STOPP (1–2 fail and try again next turn; 3+ four career cards, keep one). Beruf: two career cards, keep one without a diploma. |
| STOPPs | Heirat? and Familienzuwachs?: Ja = 50K and a peg; both spin again. Midlife-Crisis: red or black sets the way (confirmed by the user 2026-11-22: "midlife crisis decided by the spinner"). Vorruhestand?: Ja the short cut, Nein the extra round. |
| Action cards | 55, drawn and put back under the deck: bank or players pay or get, per peg, spin × 10K, red or black, all spin and the highest wins, A or B. A tie for the highest number: only the tied players spin again, until one is highest (neither the card nor the English F0800 booklet has a rule; user, 2026-11-22: "1, yes"). |
| Geldanlage | 50K for a free spinner number; pays 10K, 20K, 20K, 30K, 40K, 50K each time anyone spins it (the original's card has five steps, 10K to 50K; phase 2); landing again: one level up, or move the card. |
| Haus | Buy one of two drawn, sell one by a red or black spin, or nothing; several houses allowed. |
| Loans | 50K each when cash runs out, 60K back. |
| End | Bonus by arrival 200K, 100K, 50K, 10K; retired players still take part in action cards and investments; then houses sold, 50K per peg, loans off, cash counted. |
| Bots, simulator | A bot per decision (path, marry, family, invest, house, A or B, retire early, new career); `lebensweg-sim` compares the original board with 4 players against ours with 2 to 6. |

### Numbers on our longer board (proposal, bots decide as in phase 2)

What happens once grows × 1.3 (start money, tuition, wedding and family costs, Geldanlage price, house prices and sale
prices); what a field or card pays stays (salaries, action cards, 50K per peg, loans), because the board has 1.3 times
the fields. The arrival bonus stays as printed (200K, 100K, 50K, 10K): the bots' finding in phase 2, 2026-11-24.

### Needs the user's word

1. **5th and 6th car** (the original seats 4): bonus 10K each like the 4th? And two more Invest cards. Answered
   2026-11-22: "okay they get also 10K"; every player has an Invest card.
2. **Careers and houses**: the original's 20 salary pairs and 11 price sets under our own names (proposal), or its professions?
3. **The spinner**: which numbers are red? Answered 2026-11-22 by the user's photo of the spinner: the odd ones (1, 3, 5,
   7, 9), black the even ones. See `concept/fields.md`, "The spinner".

### Steps
- [x] `board.rs` from the 14 stretches + tests (117 fields at × 1, routes 67 to 95 spaces, every route ends at Ruhestand).
- [x] Cards and effects: careers, houses, the 55 action effects, Geldanlage, loans + tests per effect.
- [x] Turn: STOPPs, bonus salary, retirement order, end count + seeded whole games.
- [x] Bots and `lebensweg-sim`. Then phase 2 again on this board (first numbers below).

### As built for 2021 (2026-11-22)

`src/lebensweg/`: `layout.rs` (the 14 stretches with the look prototype's names and ages), `board.rs` (the field graph
built from it: a fork after each STOP whose branch 0 is Ja; Midlife: black 0, red 1), `stretch.rs` (which fields come twice), `cards.rs` (reads the card list
`tools/lebensweg-cards/lebensweg-cards.json`: title and effect line of all 86 cards are one entry, the rules parse the
line), `rules.rs` (table, money, loans, piles), `turn.rs` (steps, spins, walk, Zahltag), `fields.rs`, `actions.rs`,
`stops.rs`, `bots.rs`, `play.rs`, `bin/lebensweg-sim.rs`. The 2000 files `spaces.rs`, `perks.rs`, `effects.rs` are gone
(in git on main). `cargo test -p mediagram-game lebensweg`: 22 green; the crate's 687 green; clippy clean.

Code review (`reports/code-reviewer-261122-2215-lebensweg-2021-rules-engine-report.md`, 18,000 fuzzed games without a
lost card, a stale choice or a hang) found three rule bugs, all fixed the same night against the booklet's own words:
the Beruf start offered two takeable careers (the booklet: a diploma card drawn leaves only the other; two diploma cards,
draw on until one without); a Career field gave players without a degree a redraw (the booklet: keep the current
career); the path was picked after the first spin was known (now every player picks before anyone spins). The cause was
my loose summary of the booklet (corrected in `research/spiel-des-lebens-2021-rules.md`). Tests now prove with two
players that the exam, Lebensmitte and the decision STOPs spin in the same turn (removing that spin fails three tests).
For the live game: `Game::answer` takes no player and clamps the option; the phone handler must check both.

**Test table** (user, 2026-11-22: "can we do a test run in the browser", picked the quick table over TV + phones):
`cargo run -p mediagram-game --bin lebensweg-test-table`, then http://127.0.0.1:8793. One page
(`tools/lebensweg-test-table/test-table.html`, read from disk on every load) on the real engine: the board as rows of
coloured fields, each seat a person or a bot, the question with its options as buttons, a log with each card's effect
and who gained or lost what. For trying the rules only; not the look.

Read the rules this way where the booklet leaves room (mine; confirmed by the user 2026-11-22: "yes every spin pays
investments, keep the rest"):
- **Every spin pays investments**: moves, the exam, Lebensmitte, card spins, house sales.
- **Spins on a card** are drawn by the engine at once (no ask); the live game shows them on the spinner (phase 5).
- **Investing is a choice** on landing; landing again: one level up and its pay-out, or move to a free number (level 0).
- **"je Mitfahrer"** counts the pegs in the car, not the driver (as at the end, 50K a peg).
- **Exam**: on arrival the player spins at once; 1–2 fail, again on each next turn; 3+ four careers, keep one.
- **The path** (Hochschule or Beruf) is asked of each player in seat order before the first spin.
- **Houses at the end**: each sold by a spin (red or black price), before pegs and loans are counted.
- **Loans** are never paid back early (60K back at the end, flat: paying early never gains).
- **5th and 6th car**: bonus 10K each like the 4th (the user's answer to question 1); every player has an Invest card.

Simulator after the fixes (2,000 bot games a row, `--players 2,4,6`; win share vs fair, 1.00 = fair). These are the
numbers before the balance; phase 2 tuned the board on 2026-11-24, and its report has today's:

| Board | Players | Minutes p50 | Turns / player | Studium / Ausbildung | Vorruhestand ja / nein | Geldanlage / keine | Haus / keins |
|---|---|---|---|---|---|---|---|
| original | 4 | 16 | 18 | 1.11 / 0.89 | 0.83 / 1.16 | 1.23 / 0.75 | 1.11 / 0.89 |
| ours | 4 | 19 | 23 | 1.25 / 0.76 | 0.91 / 1.09 | 1.31 / 0.67 | 1.12 / 0.88 |
| ours | 6 | 29 | 23 | 1.20 / 0.80 | 0.85 / 1.15 | 1.63 / 0.36 | 1.10 / 0.90 |

Hochzeit, Kinder and the midlife ways are within 0.9–1.1. For phase 2: Studium wins more than its share, on the
original board too and more on ours (1.25); investing pays more the more players spin (1.63 at 6); the long way at
Vorruhestand? beats the short cut. Careers follow the salaries (ours: Arzt 1.98, Schauspieler 0.27).

---

# Built for the 2000 edition (history)

Status: done (2026-11-14)

## Context
- Research: `research/original-rules-and-numbers.md` (the original's rules and every number, with sources).
- Board data: `BOARD` / `MORE` in the look prototype (`prototype/lebensweg`, `plans/261112-0055-lebensweg/lebensweg-diorama-look-prototype.html:89-117`).
- Template: `crates/mediagram-game/src/grand_allee/` (rules.rs, money.rs, board.rs, play.rs, live*.rs).

## Requirements
- Same rules and numbers as the original edition the board follows; our own names (no Hasbro/MB names, no "LIFE").
- Every stretch and every field kind × 1.3 (`MORE`), already so in `BOARD`; money scaled so a game earns and spends
  like the original (checked in phase 2, not assumed).
- The host owns the board: it expands `BOARD` into fields (kind, stage, branch) with a fixed seed and sends them to
  the TV; the TV only lays them out. One source of truth, no second copy of the field kinds in TypeScript.
- Board as a graph (`Vec<Field { kind, stage, branch, next: Vec<usize> }>`), forks are fields with two exits.

## Architecture
`src/lebensweg/`: `board.rs` (BOARD data, expansion, graph), `rules.rs` (spin, move, pass/land effects, forks, STOPs,
cards, loans, retirement, score; pure functions on a `Table` state), `cards.rs` (careers, salaries, houses, life
tokens, event texts), `live*.rs` (the `Game` impl: turns, clocks, absent players, views), `protocol_lebensweg.rs`.

## Steps
- [x] Read the research; rule table below (each rule → number → source).
- [x] `board.rs` + tests: the original's 142 spaces in order (148 fields at 1×), 192 at 1.3×, every route reaches a home.
- [x] `rules.rs`/`turn.rs`/`effects.rs`/`perks.rs` + tests: spin, move, forks, STOPs, every space effect, loans, perks,
      retirement, estate tokens, score.
- [x] `cards.rs`, `spaces.rs`: careers, salaries, houses, stocks, 25 + 8 tokens, 142 space texts in our own words.
- [x] `cargo test -p mediagram-game lebensweg`: 29 green, incl. 20 seeded 4-player games that end cleanly; clippy clean.

## Rules as built

Sources: R = 2000 rulebook (Hasbro PDF), C = fan clone GamingPackXV4 (`research/…` §14–15). Rulebook wins on conflict.

| Rule | Number | Source |
|---|---|---|
| Players, spinner | 2–6, 1–10; between two numbers = spin again (5 % here, clone's wheel 16 %: tuning knob) | R, C |
| Start money | 10,000 × 1.3 = 13,000 | R |
| Studium | tuition 40,000 × 1.3 in loans of 20,000; opens degree careers; Berufswahl STOP: 3 careers, 3 salaries, keep 1 each | R |
| Ausbildung | 1 career (no degree) + 1 salary at random at Start; drives through Berufswahl | R |
| Payday | salary on every payday field passed or landed | R |
| Careers | 9 (Buchhaltung, Kunst, Profisport, IT-Beratung, Medizin, Bühne, Polizei, Vertrieb, Lehramt), perks as on the cards | C (card texts) |
| Perk amounts | Polizei 5,000 on a 10 (R; clone 10,000), Kunst 10,000 on a 1, IT 50,000 on a gap, Vertrieb 5,000 per purchase | R, C |
| Salaries | 20,000–100,000, taxes 5,000–45,000 | C |
| Houses | 9 deeds 40,000–200,000 × 1.3, insurance 10,000–50,000 × 1.3; 1 drawn at random at Hauskauf | R (random draw), C (deeds) |
| Car insurance / stock | 10,000 × 1.3 / 50,000 × 1.3; stock pays 10,000 per spin of its number | R |
| Loans | automatic in 20,000; 5,000 interest each, repaid at retirement | R |
| Hochzeit | partner + 1 token + spin again | R |
| Spaces | 142 in the clone's order; career fields pay the career's holder, taxes to Buchhaltung | C |
| Tokens | 25 (+7 at 1.3: 32, bots) worth 10,000–50,000; when the pile is empty a token is taken from another player | C (values), R (stealing) |
| Retirement | end fork: Villa am See (richest takes 4 × 1.3 = 5 set-aside tokens, shared on a tie) or Landhaus (+1 token, safe) | R |
| Score | cash + token values | R |

Clone defects not copied: owners paying their own career field (B1) and Buchhaltung its own taxes (B2), Vertrieb
earning on its own purchases (B3), retirement debt dropped (B4: here the debt stays in the cash), tile values dealt
by seat (B8: here every token keeps its value). Clone space 54 prints 1,500, read as 15,000. Clone space 81
("sell or buy a house" STOP) is in neither rulebook and left out.

Change against the look prototype: its field kinds were spread at random by kind count; the board now follows the
original's space order, so it has 192 fields instead of 195 (phase 4 re-lays and re-checks the board). Which spaces come twice is `stretch.rs` (phase 2: chosen so every kind stays at 1.3 ×).

Not built (no effect on the outcome): repaying a loan early (interest is flat, so it never pays off).

## Success
Unit tests cover every field kind and every STOP; a seeded game played by `rules.rs` alone ends with a winner.

## Risks
- The fan clone and the rulebooks disagree → follow the rulebook, note the difference.
- Money × 1.3 skews the forks (risky vs safe path) → phase 2 measures it.
