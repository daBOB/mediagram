# Code review: Lebensweg 2021 rules engine (uncommitted, branch feat/lebensweg-board-overhaul)

Scope: `crates/mediagram-game/src/lebensweg/` (mod, board, stretch, walk, cards, numbers, rules, asks, turn, fields,
actions, stops, bots, play), `src/bin/lebensweg-sim.rs`, the four test files, the card list. ~1,900 LOC.
Checked against `research/spiel-des-lebens-2021-rules.md`, `…-board-from-photo.md`, phase-01 "As built for 2021",
the user's decisions, **and Hasbro's own booklet PDF** (`~/.cache/lebensweg-board/spiel-des-lebens-2021-photos/hasbro-f0800-rules-en-us.pdf`,
read with `pdftotext`). The booklet's wording is more precise than the research summary in one place: careers.

## Verification done

- `cargo test -p mediagram-game lebensweg`: 21 pass. Simulator ran (300 and 2,000 games a row).
- **Fuzz** (copy of the module in a scratch crate, repo untouched): 1–6 players × both boards × 1,500 seeds, every ask
  answered at random (also out-of-range indices). After every answer: careers, houses and actions conserved (pile + held
  + shown on the pending ask = 20 / 11 / 55, no duplicates); investment numbers unique; a card's pending effect set iff
  the ask is Player/Choice; every ask goes to the turn player; never "no ask and not over". At the end: all retired,
  arrival order 0..n, no houses or loans left. **No failure, no panic, no hang** (max 249 asks a game).
- **Mutation checks**: deleting all five same-turn spins (exam, Lebensmitte, Hochzeit?, Nachwuchs?, Vorruhestand?) leaves
  all 21 tests green (see T1). Re-spinning everyone on a tie is caught by the tie test.
- Board vs photo: all 14 stretches match field by field; counts 117/5/1 and routes 67–95 hold.
- Card list vs photo transcription: all 86 effect lines match; parser reads all of them.

## Findings

### B1 — bug: Ausbildung start always offers two takeable careers (booklet: degree cards among the two are lost)
`stops.rs:52` (`draw_careers(2, false)`), `rules.rs:147-163`.
Booklet, Career Path: *"Take the top two Career cards … Career cards with a diploma are reserved for college grads only!
If you draw one, you can only take the other non-degree job. If both cards drawn have diplomas, draw one additional card
until you reach a profession that doesn't require a degree."* `concept/fields.md:64` (checked 2026-11-22) and the approved
job-choice mockup (`concept/life-decision-screens-mockup.html:138`, "Nur mit Studium · nicht für dich", greyed) say the same.
The engine skips degree cards until it has **two** non-degree ones, so the Ausbildung player always picks the better of two.
Scenario: top of pile Arzt, Koch → booklet: Koch only; engine: Koch or the next non-degree card.
The test `beruf_keeps_one_of_two_careers_without_a_degree…` (`turn_tests.rs:61-73`, asserts `cards.len() == 2`) codifies the wrong reading.

### B2 — bug: a Career field gives non-graduates a free redraw past degree cards
`fields.rs:33-38` (`draw_careers(1, degree)`), `rules.rs:147-163`.
Booklet, Career Spaces: *"If you draw one but didn't go to college, you must keep your current career."* The engine sends
the degree card under the pile and draws on until a non-degree card comes, so a non-graduate gets a real choice at every
Career field instead of ~half of them. Root cause for B1 and B2: `research/spiel-des-lebens-2021-rules.md:14-15,38`
paraphrases the booklet loosely ("draw on until one without", "diploma rule as at the start"); the code follows the
paraphrase. Not on the "As built" list of decided readings.

**Impact measured** (scratch copy with the booklet's draw, 2,000 games a row, Studium / Ausbildung win share):

| Board | Players | As built | Booklet draw |
|---|---|---|---|
| original | 4 | 1.01 / 1.00 | **1.12 / 0.88** |
| original | 6 | 1.01 / 0.99 | 1.09 / 0.91 |
| ours | 4 | 1.12 / 0.88 | **1.24 / 0.76** |
| ours | 6 | 1.12 / 0.88 | 1.20 / 0.80 |

The phase-01 table's "original board: Studium fair" conclusion rests on B1/B2. Fix (one function): draw `n` from the top,
keep the takeable ones, put the rest under; only when none is takeable and it is the start, draw on until one is. At a
Career field a non-graduate who draws a degree card gets no ask (keeps the career; the card goes under).

### B3 — bug (low): the start path is chosen after the first spin is known
`turn.rs:99-108` → `walk.rs:47` → `turn.rs:129-132`, `stops.rs:43-55`.
Booklet setup step 5: *"Each player chooses their path … Park at the start of the path you picked"*, before anyone spins.
The engine spins first and asks Studium/Ausbildung with the number known. Scenario: a 1 → pick Ausbildung and land on
its first Zahltag for the bonus salary; a 10 → pick Studium and reach the exam this turn. Bots pick at random, so the
simulator does not see it; humans can. Not on the decided list. Fix: on a seat's first `Step::Turn` at Start, queue the
Fork ask (and the Ausbildung career ask) before the spin; `Halt::Fork` then never fires.

### T1 — test gap: "spin at once / spin again / the turn ends" is not proven by any test
`turn_tests.rs:41-59` (exam), `90-109` (decision STOPs), `111-121` (Lebensmitte) all use `game(1)`. With one player the
next turn's `Question::Turn` is indistinguishable from a same-turn re-spin: removing `then(Step::Turn)` from both arms of
`stops.rs:14` and `:22` keeps all 21 tests green (verified by mutation). Equally unproven: a failed exam ends the turn.
Fix: `game(2)` and assert `g.ask().unwrap().player == 0` after the STOP (and `== 1` after a failed exam).

### T2 — nit: untested branches
`turn_tests.rs:207-208` tests the Colour cards only on black; Choice A (`Part::Peg`) is never played; the tie test
(`:220`) would be airtight with a trailing spare spin that must stay unused (it currently passes on "p2 wins").
`seeded_bot_games_end_with_everyone_retired` (`:254`) proves it only implicitly (the play loop ends only when `over`).

### R1 — risk (live wiring, phase 7): `answer` trusts its caller
`turn.rs:136-138`: no player id, and an out-of-range index silently becomes the last option (often "No" or the last
card). Fine for bots; the phone handler must check `ask.player` and reject bad indices before calling it.

### N1 — nits
- `bots.rs:37-41`: a house-habit bot whose House ask lacks Buy (pile empty) gets `at(Buy) = None → 0` = **Sell**.
  Measured: 7 of 7,732 house-bot House asks at 6 players, 0 at 2–4. Negligible for the numbers.
- `actions.rs:23-31`: with 1 player, "von einem" and the duel do nothing (no one to ask); with 2 players the phone is
  asked to pick from a single name. Auto-pick a lone option when the live UI comes.
- `play.rs:61`: a tied final worth goes to the lowest seat (tiny seat-0 bias in win shares).
- Simulator career table: bots never keep Schneider (worst on every comparison), so its cell is always "–".
- `rules.rs:103-110`: `pay` loops forever if `Rules.loan <= 0` (pub field; only reachable by a bad hand-made `Rules`).

## Confirmed correct (spot list)
Zahltag pass = salary, land = bonus instead (STOP/Home never "land"); exam 1–2 fail, 3+ four careers, three back under;
Hochzeit?/Nachwuchs? Ja = once(50K) + a peg, then spin; Vorruhestand? Ja = branch 0; Lebensmitte odd = red = Krise (1);
investment 65K, one number each, 10/20/30/40/50/50…, any spin incl. card/sale/contest spins, retired still paid, landing
again = level up + pay or move to level 0; houses: two drawn, one kept, the other under, sale by colour × 1.3, card under;
loans in whole 50K, 60K each at the end; bonus 260/130/65/13/13/13K by arrival; end = houses sold by spin, 50K per peg
(driver excluded), loans off; Aktion card always back under; "alle drehen"/duel ties re-spin only the tied;
who pays whom on every card kind; one-off vs per-field scaling as decided.

## Recommended actions
1. Fix B1 + B2 in `draw_careers` / `chose_path` / the Career field; correct the research summary's two lines; adjust the
   Beruf test; rerun the simulator and update phase-01's table (Studium will show ~1.1–1.2).
2. Fix B3 (ask the path before the first spin).
3. Make T1's three tests two-player and assert who is asked next.

## Unresolved questions
- The booklet text extraction cuts the Invest "OR," branch; the research's "move to another free number, start at 10K"
  is taken as given.
- After B1/B2, Studium leads on both boards: a tuning question for phase 2, not a rules one.

**Status:** DONE_WITH_CONCERNS
**Summary:** The step queue, money flows, piles and end count are correct and survived an 18,000-game random-answer fuzz
with no lost cards, stale asks, panics or hangs. Two rule bugs in the career draw (B1, B2) make Ausbildung look fairer
than the booklet's game is (original board 1.01 → 1.12 Studium); the start path is chosen after the spin (B3); and no
test proves the same-turn re-spins.
