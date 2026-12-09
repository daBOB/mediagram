# Kopfnuss Gipfelsturm: design

Date: 2026-12-09. Decided with the user; his words are quoted where they set a rule. *My call* marks a proposal he
has heard and not objected to, which may still change. Earlier decisions (6 December) that he replaced today are
named as replaced.

## Intent

Gipfelsturm is the last step of the Kopfnuss show: the endgame on a hill. The points players collected through the
show decide where they start; then they race up in rounds of short quiz puzzles, throwing their saved power plays at
each other, and "it ends when to first palyer reach the top." Today's build is the old climb (10 candy slabs, each
phone answering its own stream of questions for 90 s, start +3/+2/+1 by rank). This design replaces it.

## Goals

- The hill: 20 steps, start from the share of the leader's points, ends when the first player reaches the top.
- Rounds: a quiz drawn by lot (Folge or Vokale, from the Sag's doch einfach pack), two puzzles of it, then first and
  second place climb.
- Folge and Vokale as buzzer puzzles; the guessing that settles a tie for first.
- "Behalten" at the vote and the bag of saved power plays; the hill's own power plays Ausrutscher and Bremsklotz.

## Non-goals

- **The 20-step pyramid of cubes** as a 3D set: "The game first, the cube pyramid after." Until it exists, the TV
  shows the 20 steps on today's 10-slab hill, two steps per slab.
- Places below the winner: "the game is over when the first player reachs the top." Only the winner is decided.
- New bumper films, host lines and sounds.

## Anti-goals

- Multiple choice for the Sag's doch einfach puzzles: they are clue puzzles (his decision of 22 November).
- The Sag's doch einfach puzzles anywhere but Gipfelsturm: "only in gipfelstrum we quiz from sags doch einfach".
- A hill that can run out of questions or end on a clock.

## The hill

- 20 steps; the pyramid of cubes stacked over its corner ("B is better") is the look to come.
- Start: "players points decides on which step the player starts", the leader on step 10 ("A, leader starts on step
  10"): your share of the leader's points × 10. *My call:* rounded, at least step 1. Leader 14,000 → 10;
  7,000 → 5; 500 → 1.
- End: "it ends when to first palyer reach the top." No question limit, no clock. *My calls:* a player reaches the
  top through any climb, also as second place, and wins at once; two reaching step 20 in the same round → the
  round's first place wins; nobody slips below step 1.
- "2. hide scores": Kopfnuss's ending shows places, never points. The ceremony and the phones' final screen show the
  winner and the order below without points, so a winner who started low never stands above a bigger number. The
  hill changes nobody's points, and today's bonus that made the winner lead on points (`Climb::award`) goes.
  *My call:* below the winner the order is by step, then by points from the show.

## A round

"each round are 2 round of a random quiz. we need a first place and a second place after these 2 round. when we have
a tie it starts a guessing and who is closer the the answer wins. the first place can jump 2 steps to the top and the
second place 1 step". This replaces 6 December's "every round … quiz with all players" and "the fastest right answer
climbs two steps, every other right answer one."

1. The TV names the quiz drawn by lot: Folge or Vokale (" A quiz game drawn by lot").
2. The power-play window (below).
3. Two puzzles of that quiz.
4. The round's points rank the players who scored: the most is first and climbs 2, the next second and climbs 1,
   nobody else climbs. A puzzle has one scorer, because the first right answer ends it (the buzzer's rule), so a
   round has at most two. Only a player with points places ("1. a"): a lone scorer climbs 2 and nobody is second.
   "the guessing game is only between first the second player": two level at the top guess, the closer is first.
   Level in second: "Both climb 1" (it needs three scorers, so with one scorer per puzzle it cannot happen).

| Two puzzles | Climbs |
|---|---|
| Ana solves both | Ana 2, nobody else |
| Ana solves one, the other goes unsolved | Ana 2, nobody else |
| Ana solves one on hint 1 (3), Ben the other on hint 3 (1) | Ana 2, Ben 1 |
| Ana solves one for 3, Ben the other for 3 | Ana and Ben guess: the closer 2, the other 1 |
| nobody solves either | nobody moves |

## Folge

"the player has a buzzer on the phone. on tv we show the first hint with a 15 sec countdown timer, until the next
hint shows up."

- The puzzle's three items appear one at a time, each with a 15 s countdown (Merkur … Venus … Erde → Mars).
- A buzz ("yes is correct"): the countdown stops, the buzzer says the answer out loud, the solution shows on their
  phone only, they tap Richtig or Falsch. Wrong is out for this puzzle; the countdown runs on for the others.
- Points ("yes the first one"): right on hint 1 alone 3, with hints 1–2 2, with all three 1. After the third countdown
  with nobody right, the TV shows the solution and nobody scores.

## Vokale

"at vokale on tv we show all and the player has the buzzer. if the player doenst know all he failed and other player
can still answer everything."

- The category and all four items without vowels at once (Deutsche Bundesländer: BYRN, HSSN, SCHSN, THRNGN).
- A buzz as in Folge, but the buzzer names all four; Richtig only if all four were right. Wrong is out for this
  puzzle; the others can still buzz.
- " one 45-second countdown on the TV in three 15-second stages": a solve pays 3 in the first 15 s, 2 in 15–30 s,
  1 in 30–45 s; nobody → the TV shows the solution, nobody scores.

## The guessing

("yes") One of the 32 estimation questions (`kind: "schaetzung"`) in `questions/outquizzed.json`. Only the two level
at the top type a number on Preisfrage's keypad within 20 s; the others' phones say who is guessing. The TV shows the
question, then both guesses beside the answer. The closer is first, the other second; equal distance → the one who
typed first; typing nothing loses.

*My call:* three of the 32 don't fit the keypad (−89.2, 500,810 and 213,400,000) and are left out, so 29 remain;
the keypad shows no € sign here.

*My calls on clocks:* every countdown (the hints' 15 s, Vokale's 45 s, the 10 s window, the guessing's 20 s)
stretches with the lobby's tempo like every clock in the game; two Bremsklötze on one player add up (2 → 0).

## Power plays on the hill

- Collected at the votes: "they collect them during the rounds"; a vote's power play is thrown at once or kept,
  "every player get one power player item per round and can carry up to 3 items".
- "You pick on the hill": a kept power play is one charge; when used in Gipfelsturm its owner picks **Ausrutscher**
  or **Bremsklotz** ("gipfelsturm power plays are different … either it slips onto a step below or reduce the steps
  forward on a charcter").
- ("yes looks good") Before each round, once the TV shows Folge or Vokale, a 10 s window: each player holding a
  charge may throw one: pick Ausrutscher or Bremsklotz, then a target.
  - Ausrutscher works at once: the target slips 1 step. Ausrutscher from every other player on the leader in the
    same window drops the leader to step 1 ("when all player use ice on the leader its a critical hit").
    *My calls:* "every other player" means every other player at the hill, charge or not, and there must be at
    least two of them (with two players a single Ausrutscher stays one step); "the leader" is any player on the
    highest step when the window opens, so with two up there, all the others on one of them is a critical hit on
    that one; Ausrutscher from only some of the others costs one step each.
  - Bremsklotz works on that round's climb: 2 → 1, 1 → 0.
- *My call:* a full bag cannot keep a fourth: the vote's "Behalten" reads "Beutel voll". (On 6 December he chose "the
  phone shows the new one and the three held, tap one to throw away"; since today's "You pick on the hill" every
  charge is alike, so a swap would change nothing.)

## The vote's "Behalten"

The power-play vote (built on branch `feat/kopfnuss-power-plays`, Spieltisch 0.218.0, not yet merged) gains a
"Behalten" key beside the players: the power play drawn by lot goes into the bag as a charge instead of being thrown.
The bag's count shows on the phone at each vote.

## Material

- `questions/sags-doch-einfach.json`: 20 `vokale` (`category`, `items[{shown, answer}]`) and 29 `folge`
  (`shown[3]`, `answer`, `rule`). A Gipfelsturm needs at least 10 puzzles, usually more, so the pack lasts two or
  three evenings before repeating; puzzles join the night's question history like every other pack.
- The other kinds in that pack (`verbindung`, `mauer`) stay unused.

## Approaches (he picked the first)

- **The game first, the cube pyramid after (chosen):** all rules, both quizzes, the guessing, the bag and the hill's
  power plays; the TV shows 20 steps on today's 10-slab hill until the cube pyramid exists.
- All at once with the cube pyramid: nothing temporary, but the 3D set and its looks would gate the whole piece.

## Constraints

- Builds on `feat/kopfnuss-power-plays` (the vote, power-play loads, practice round): merge that first.
- Folge and Vokale reuse Eulenspiegel's buzzer (`buzz_round*.rs`: buzz, the solution on the answerer's phone,
  Richtig/Falsch, out for this puzzle); the guessing reuses Preisfrage's keypad (`PriceKeypad`).
- Source files under 200 lines; never `cargo fmt` the game crates; Spieltisch's version line bumps in all five
  manifests.

## Left to the builder

- The TV's look for the puzzles and the hill between them (a card over the hill, as the questions play over the
  arena, is the natural fit), and how 20 steps sit on 10 slabs.
- The phone's screens for the window, the bag and the guessing.
- What the hill does with a player who leaves mid-game (stays where they stand) and one who joins (starts on step 1).
