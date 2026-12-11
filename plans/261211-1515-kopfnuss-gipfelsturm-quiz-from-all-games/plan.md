# Kopfnuss: the Gipfelsturm draws its quiz from all the show's games

## The decision (user, 2026-12-11 14:58, verbatim)

"the 2 round quiz in gipfelsturm can contain qual der wahl, stammpublikum, preisfrage, grenzfall, eulenspiegel,
im bilder, der reihe nach, letztes wort, kritzelei with random drawer, spruchreif, gleich und gleich, grenzfall,
poster raten + VOKALE and VERBINDUNG from sags doch einfach"

It replaces "only in gipfelstrum we quiz from sags doch einfach - vokale, folge" (2026-12-09). Unchanged: a round
draws one quiz by lot and plays two rounds of it; first climbs 2, second 1; level at the top guess; the first on
step 20 wins.

## Read back to the user 15:00, calls that are Claude's

- Folge leaves the lot (named neither time). Its code and puzzles stay.
- Two rounds = two questions, pictures, articles, posters, proverbs, countries or sets; Kritzelei: two drawings by
  two drawers drawn by lot; Letztes Wort: two questions.
- The game's own points over the two rounds place the players. Only a player with points places.
- The game plays on its own stage with its own cards, then the TV returns to the pyramid. No round film.
- Qual der Wahl and Stammpublikum on the hill: two questions, category by lot, no vote.
- Out of the lot: a game that cannot be played now (no posters, no articles, no drawing board, too few players, no
  insider questions, no questions left), and the game of the round before.

## How

A drawn game runs as a guest round of the show does (`Guest`), marked as the hill's. Scores are set aside, the game
counts from 0, and its end hands its points to the hill, which places with the rule it already has.

| Piece | Where |
|---|---|
| The lot's 14 kinds on the wire, their names | `protocol_hill.rs` (`HillQuiz`) |
| Exactly two rounds for games sized by length | `protocol_settings.rs` (`GameLength::Exactly`, never on the wire) |
| The hill waits for a game and places from its points | `kopfnuss_hill.rs`, `kopfnuss_hill_tick.rs`, `kopfnuss_hill_rules.rs` |
| Tonight's lot, starting a game on the hill, taking its result | new `kopfnuss_hill_games.rs` |
| Two drawers by lot, two questions | `kritzelei.rs`, `letztes_wort.rs` |
| TV: the game's own stage while it runs; own quizzes as questions on the studio floor | `kopfnuss_views.rs`, `kopfnuss_show_views.rs` |
| TV: the names on the hill's card | client `HillMoment.tsx` |

## Steps

- [x] `GameLength::Exactly`, `HillQuiz` kinds and names
- [x] Hill: lot, no game twice in a row, `Moment::Game`, `game_done`, placing from points of any size
- [x] Show: `hill_lot`, `open_hill_game`, the result back to the hill; scores restored; points stay hidden
- [x] Kritzelei with two drawers by lot; Letztes Wort with two questions
- [x] Qual der Wahl and Stammpublikum as a two-question quiz on the studio floor
- [x] TV names, stage by the running game
- [x] Tests: lot by night, a game on the hill places and restores, own quiz, nothing playable, no repeat
- [x] Whole-show simulation and a bot-played show watched on the TV page
- [x] Version 0.235.0, changelog, review, merge

## Review

Built 2026-12-11 as planned; one change on the way: the show's step name on the wire stays "Gipfelsturm" and a
new field `KopfnussScene.drawn` names the running game, because the whole-show simulation reads its steps from
that name.

- 1,164 game tests, 456 page tests, linter and the file-length check pass.
- 4,500 simulated shows (2 to 8 players, three mixes) all reached the ceremony. Median Gipfelsturm with four
  players 13 min (9 before), six 17 (10), eight 22 (12). Report: ~/.cache/kopfnuss-arena/sim/hill-games-2026-12-11.txt
- A bot-played hill watched on the TV page drew Qual der Wahl, Eulenspiegel, Gleich und Gleich, Der Reihe nach and
  Letztes Wort (with a guessing after a tie); each played two rounds on its own stage and the picture returned to
  the pyramid. Pictures: ~/.cache/kopfnuss-arena/test-game-2026-12-11-hill-games/shots/
- Not seen: Kritzelei on the hill (needs the iPad), Poster-Raten, Preisfrage, Grenzfall, Spruchreif, Im Bilde and
  Stammpublikum in that one watched run (they are in the lot and the tests start them); sound by ear; a real TV.

Independent review (read-only, 2026-12-11): no stuck path, scores restore exactly once on every path. Fixed from
it: three or more level at the top (the first two guess, the rest climb one; the rule is Claude's until the user
says otherwise), a joiner during the round does not place, Letztes Wort draws only the questions it asks, a beat
on the pyramid before the climb, question sounds in later rounds, fewer worlds held during a drawn game. Its
note to keep: the picture rounds, Letztes Wort and two-player Kritzelei end level whenever two different players
win the two rounds, so the guessing decides often.

2026-12-11 16:08, the user: "3. include Folge to Gipfelsturm". Folge is in the lot again (Spieltisch 0.236.0); the
call "Folge leaves the lot" above was wrong.
