# Gleich und Gleich and Der Reihe nach: two rounds played on the phones

Written 2026-12-08. Approved by the user the same day ("write the build plan") and built that night; what the build and its review changed is under "Changed while it was built". A second reader went through it as
a builder the same night and found nothing important left; the small calls that read produced are under "My
calls".

## What these are and why

Two rounds of the Kopfnuss show (steps 3 and 5 of its running order). Every player solves a small touch task on
their own phone at the same time, the TV waits, and at the end the TV reveals how everyone did. They give the
show two rounds that are not a question with four answers.

## What the user decided, in his words

| When | His words | What follows |
|---|---|---|
| 2026-11-24 | "we 2 topics and each topic must moved to the related topic like DC and Marvel and we show Batman, Iron Man, superman" | Gleich und Gleich: each shown name goes to one of two topics |
| 2026-11-24 | "we show historical events and needs to connect chronoligical or a sentence and connect in the right order" | Der Reihe nach: events in order of time, or the parts of a sentence in order |
| 2026-12-07 | "Only before category questions" | No power plays in these rounds |
| 2026-12-08 | "yes the name stands, yes this game is mainly on the players controller while we show on TV a wating screen. in the end we reveal to scores on the tv" | The name "Gleich und Gleich"; the phones play, the TV waits and reveals the scores at the end |
| 2026-12-08 | "One try per item" | No second try, no refused tap, no points for speed. The phone does not say whether a tap was right. Each right item pays its share of 1,000 |
| 2026-12-08 | "I write a first pool and you proof it" (the label of the option in which Claude writes) | Claude writes about 30 sets; the question editor gets a view for sets |
| 2026-12-08 | "the right one and remove the history." and "yes, minimal UI" | Two topics only, pairing words is out. One name at a time, one key per topic, no list of placed names, every tap final, no "Fertig" key |
| 2026-12-08 | "at wonder woman the player press DC and the next character is shown" | The flow of one tap |
| 2026-12-08 | "Tap them in order" | Der Reihe nach: all items are on the phone, the player taps the earliest first; a tapped item takes its number and cannot be changed |
| 2026-12-08 | "keep the name" | Sorting is called "Der Reihe nach" on the screen |

## Goals

- Both rounds start from the lobby and play to their end on the TV with phones, like the other rounds.
- While a set is played, a phone shows nothing that tells right from wrong, and the TV shows nothing of what a
  player tapped.
- The reveal on the TV is the moment of the round: first the solution, then each player's result.
- He can read and correct every set in the question editor.

## Not part of this

- Running the rounds inside Kopfnuss. Kopfnuss cannot host another round yet: every round is its own entry in
  `catalogue.rs`. Hosting comes with the work on the show's order, for all guest rounds at once. There each of
  these two is one set and pays like one question: the points of the set, up to 1,000, and no prize by place
  (my call of 2026-12-07, told to him and not objected to).
- Poster art for the two new tiles in the lobby. The shelf shows the name on felt until art exists.
- The chamber stage (all characters in a glass chamber on pipes). Its second mockup has no verdict, and it is a
  baked 3D set. Until it exists the TV screens are drawn in the 2D look of the other rounds' TV screens.
- Pairing two related words, dragging, a "Fertig" key, taking a tap back.
- A bumper film, host lines, new sounds.

## Must not happen

- The solution reaches a phone before the reveal, in what is sent and not only in what is drawn.
- A set with an item one can argue about: a name that fits both topics, two events of the same year, a
  sentence that reads right in two orders.
- A player whose phone dropped out for a moment loses the taps they had made.

## How a set runs, in both rounds

1. **Announce**, a few seconds. TV: the round's name, the task line, and for Gleich und Gleich the two topics.
   Phones: "Gleich geht's los".
2. **Play**, 45 seconds. Every phone plays the same set. TV: name, task, the clock, and each player with a mark
   once they are done, never a count. It ends when the time is up or every connected player is done.
3. **Solution** on the TV. Gleich und Gleich: the two topics with their names under them. Der Reihe nach: the
   items in the right order, each with its note (for events the year).
4. **Scores** on the TV: the players one after another, from the fewest right to the most, each with
   "x von 8" or "x von 5" and the points. A phone shows its player's own result once the TV has shown it.
5. The next set, or the final ranking after the last one.

**Gleich und Gleich on the phone** (mockup `gleich-und-gleich-phone-mockup-2.png`): round name, the task
"Wohin gehört das?", a time bar, "6 von 8", the current name on one card, one large key per topic. A tap places
the name for good and the next name appears. After the eighth: "Fertig. Schau zum Fernseher."

**Der Reihe nach on the phone** (mockup `sorting-phone-mockup.png`): round name, the task line, a time bar,
"2 von 5", the five items as slabs. A tap gives an item the next number, presses it in and locks it. After the
fifth the same closing line.

Both mockups are in `~/.cache/kopfnuss-arena/gleich-und-gleich-mockup-2026-12-08/` with their HTML, built on the
phone page's own `styles.css`. The two keys of Gleich und Gleich differ by their label, never by colour alone.

## Points

- **Gleich und Gleich:** 125 for each name in the right topic (1,000 / 8). A name not placed when the time is
  up pays nothing.
- **Der Reihe nach:** 200 for each item of the longest run of tapped items that stand in the right order
  compared with each other (the longest increasing subsequence of the tapped order). Right order A B C D E,
  tapped B C D E A: four stand in order, 800. Items not tapped do not count.
- No points for speed and no power plays.
- Known and accepted for now: blind guessing gives about half the points in Gleich und Gleich on average. In
  Der Reihe nach it gives about 560 of 1,000 (counted over all 120 orders), and a player who taps anything gets
  at least 200, because one item alone already stands in order.

## The sets

- `questions/gleich-und-gleich.json`: a set has two topics and eight names, three to five per topic, so nobody
  can count to four. About 30 sets.
- `questions/der-reihe-nach.json`: a set has a task line, five items in the right order and a note per item
  for the reveal. Two kinds: events ("Was war zuerst?", the note is the year) and sentences ("Wie geht der
  Satz?", a well-known saying, quote or song line cut into five parts, no notes). About 30 sets, about 20 of
  them events.
- A set carries a mark when children can solve it. In kids mode only marked sets are drawn.
- Each pack has rule tests in Rust like the other packs, and the editor's "Prüfen" runs them: the counts
  above, text lengths that fit the mockups, no name twice in a set, no two events with the same year, and at
  least 16 marked sets per pack, so a long game in kids mode does not replay the same eight every time.
- Both packs take part in the shared question history with a key prefix of their own, so a night repeats no
  set before its pack has run out.
- Each player gets the names in an order of their own, and the five items lie in an order of their own that is
  never the right one. A look at the neighbour's phone does not help.

## The editor

In `tools/question-editor/` both packs are listed (`packs.mjs`), and a set is shown and edited as one unit: the
two topics with their names, or the five items in order with their notes. Saving writes the pack file back in
its own layout, as for the other packs.

## Approaches

1. **Two games in the lobby, like every round today (chosen).** Each gets its entry in the catalogue and shares
   one small family of modules for what the two have in common (the steps of a set, the clock, the reveal).
   Both can be played on the TV as soon as they are built, and the show later takes them in like the other
   six guest rounds.
2. **Stages inside Kopfnuss only.** Nothing new in the lobby, but nobody could play or try the rounds before
   the show's new order is built, and Kopfnuss would get a special case that the hosting work then removes.
3. **A new kind of question in the quiz.** The least new code, but the quiz tells each phone right or wrong
   after every question, pays for speed and hands out power plays. He ruled out all three for these rounds.

He talks about what players see and has left the how to me, so the choice of 1 is mine; he was told it on
2026-12-08 before this was written.

## My calls, his to correct

- Eight names and 45 seconds for Gleich und Gleich; five items and 45 seconds for Der Reihe nach. The clocks
  follow the lobby's tempo like the other rounds' clocks.
- Three to five names per topic instead of always four.
- How Der Reihe nach is paid (he saw the 800 example and did not object).
- Solution first, then the players from the fewest right to the most.
- A game from the lobby is 3, 5 or 8 sets by the lobby's length setting, for 1 to 8 players. The final
  ranking is by the points of all sets.
- I write the pool of Der Reihe nach too. He decided that for Gleich und Gleich.
- The mark for kids mode, and an order of names and items per player. About half of each pool is marked,
  written for readers of primary-school age.
- In Der Reihe nach "x von 5" is the length of the run that pays (points / 200), and one game mixes event sets
  and sentence sets.
- Sentence sets are German. A few English song lines at most, none of them marked for kids.
- A phone's own result is the count and the points, not which items were wrong.
- The German lines quoted above.

## Changed while it was built

- A phone that dropped out less than 1.5 seconds ago still holds a set open (the wait every table of the game
  uses). "Every connected player is done" alone ended a set under the last player when their phone blipped.
- Whoever is connected at any moment of the announcement plays the set, not only at its first instant: phones
  fall asleep during a reveal and wake a second late.
- The packs hold 35 and 37 sets, 19 and 18 of them marked for kids.
- The TV shows one line under the task while the phones play ("Gleich geht's los", then "Tippt auf euren
  Handys."), and the years in the sets were written from memory. Both wait for his word and his proofing.

## Left to the builder

Names of modules and types, how the two games share code, how long the announce, solution and score steps
take, the layout of the TV screens in the game's 2D look, the form of the editor's set view, and the remaining
German wording.
