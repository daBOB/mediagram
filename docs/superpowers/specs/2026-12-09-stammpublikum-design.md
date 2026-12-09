# Stammpublikum: the insider round of Kopfnuss

Written 2026-12-09. Waiting for the user's approval; nothing of it is built. A second reader went through it as
a builder the same night; what that read raised is settled under "My calls".

## What it is and why

Stammpublikum is the harder sibling of Qual der Wahl, Kopfnuss's round of a category vote and questions. Its
questions are insider questions: they are about the films and series in the household's own library, so the
regulars at the table have an edge. It is step 6 of the show's order, questions 9 and 10, between Der Reihe nach and
Spruchreif. It gives the evening one round where knowing the family's shows pays more than general
knowledge.

## What the user decided, in his words

| When | His words | What follows |
|---|---|---|
| 2026-12-06 | "1. Three category questions NON Insider Questions 4. Non Insider Questions, 6 INsider Questions with more points" | The open question rounds ask no insider questions. The insider block pays more |
| 2026-12-07 | ". One vote, two shows" | Replaced on 2026-12-09, see below |
| 2026-12-07 | "Only before category questions" | The vote hands every player a power play, as in Qual der Wahl |
| 2026-12-09 | "lets build Stammpublikum." | The name stands. It is built next |
| 2026-12-09 | "stammpublikum is just a harder variant of qual der wahl with insider questions. so lets reuse qual der wahl 3d stage and UI style but with upgrades and different lightning." | Same round, same stages, same UI style; upgrades and another lighting. "Qual der Wahl" stands as the name of the open rounds |
| 2026-12-09 | "we updated the quiz repo about more categories with insider questions. so we can in stammpublikum also choose categories" and "categories instead of shows" | The doors show categories, not series or films |
| 2026-12-09 | "show always 4 categories." | Four doors every time, never three |
| 2026-12-09 | "no only one category. new vote after this question" | Each vote picks one category for one question; the next question gets a new vote. Nothing comes from second place |

## Goals

- Stammpublikum stands at its place in the show: after Der Reihe nach, before Spruchreif.
- The table sees at once that this round is different: the name, the evening stages, "Doppelte Punkte".
- Everything a player has learned in Qual der Wahl works the same: vote on the phone, throw a power play,
  answer with the four keys.

## Not part of this

- The show's order itself: its own design, `2026-12-09-kopfnuss-order-of-events-design.md`, of which this
  round is step 6.
- A bumper film, host lines and new sounds. The round is announced by its name on the card the game shows
  when a film is missing.
- The bag for power plays and the new Gipfelsturm rules.
- The other games that ask from the same pack (Buzzer-Quiz, Dreifelder). They ask insider questions as before.

## Must not happen

- An insider question in a Qual der Wahl round or in Gipfelsturm, or any other question in
  Stammpublikum.
- A question asked twice in one night.
- The game stopping or skipping to Gipfelsturm without a word when the insider questions run short.
- A TV that could not load the evening stages showing an empty or black stage.

## How the round runs

Insider questions are the questions in `questions/allgemein.json` whose `origin` starts with "Insider:". On
2026-12-09 there are 1,206 of them in six categories: Film & Fernsehen 903, Geschichte 78, Sternenstaub 76,
Promis 54, Gesellschaft 49, Sport 46. The game does not read `origin` today.

1. **Announce.** The card shows "Stammpublikum".
2. **Vote.** Always four categories stand on the doors, drawn by lot from the categories that still have an
   insider question nobody was asked tonight. Phones vote and throw a power play exactly as in Qual der Wahl,
   on the same clock.
3. **Result.** The winner is found as today: most votes; a tie goes to the vote of the player in last place,
   else to the lot.
4. **One question.** An insider question of the winning category, drawn by lot from its unasked ones, asked
   like every Kopfnuss question with the power plays of this vote on the phones. Under the question the TV
   names the film or series it comes from, read from its `origin` ("aus „Gilmore Girls“"): 148 of the 1,206
   do not name it in their own text (all of Geschichte and Gesellschaft among them), and the line tells the
   table why a question is an insider one. The longest title has 63 characters.
5. **A new vote** with four categories drawn afresh, and its one question: steps 2 to 4 once more. Each vote
   hands every player a power play, so Stammpublikum hands out two.
6. Spruchreif follows, the next step of the show.

When fewer than four categories have an unasked insider question left, the insider questions of the categories
that have run out start over for this night, as the whole pack does today when it runs out. So four doors can
always stand: six categories hold insider questions, the smallest 46.

## Points

Each of the two questions pays 1,000 to 2,000 by speed, double a Qual der Wahl question. A wrong answer
pays nothing, as today.

## What changes in Qual der Wahl

Inside Kopfnuss the open rounds and Gipfelsturm no longer draw insider questions. "Film & Fernsehen" keeps 244
questions for them, "Sternenstaub" 81, "Geschichte" 194, "Promis" 99, "Sport" 115. "Gesellschaft" holds only
insider questions today, so it shows up on the doors in Stammpublikum only.

"Eure Filme", the door whose questions are made from the household's own library (stills, year, director,
cast), stays in Qual der Wahl and does not stand in Stammpublikum: those questions carry no insider mark. I
proposed this on 2026-12-07 together with the double points, and he did not object.

## The look (my proposal, his verdict open)

He asked for the same 3D stages and UI style "with upgrades and different lightning" and has not named either.
The proposal was shown to him on 2026-12-09 as a picture and has no verdict yet:
`~/.cache/kopfnuss-arena/stammpublikum-mockup-2026-12-09/stammpublikum-hall-evening-mockup.png`.

- **The hall (vote and result):** the same four doors and camera in an evening light. The house lights are
  down, each door stands in its own warm light, the wall glows violet only behind the doors.
- **Upgrades in the hall:** a lit board with a row of bulbs over each door carries the category's name (in
  Qual der Wahl the name is written on the wall), and a red runner leads from each door to the players.
- **The studio (the two questions):** the same studio with the house lights down and its rings in gold. No
  picture of it exists yet. He sees one before the studio is baked for good.
- **UI:** the game's type, cards and keys as they are. New: "Stammpublikum" where the game's name stands,
  a gold tag "Doppelte Punkte".

The players are lit on the TV by its own lamps, not by the baked picture; the evening stages get a warmer
key and a cooler rim for them.

## Approaches

1. **The same round as Qual der Wahl with switches, and baked evening stages (chosen).** One code path for
   both rounds: where the questions come from, how many doors, how many questions, what they pay. The hall and
   the studio get a second, evening version from the same stage kit (`tools/kopfnuss-arena`), baked like the
   four stages of today. The TV loads the evening stages as a second file after the first, so the game starts
   as fast as today; if that file is not there, Stammpublikum plays on today's stages.
2. **The same round, the look tinted on the TV.** No new stage files and no bake, but no real pools of light
   either, and boards and runners without the baked shading every other piece of the stage has.
3. **A round of its own.** Its own stage, views and phone screens. More code for a round he calls "just a
   harder variant", and two rounds that drift apart.

He talks about what players see and has left the how to me, so the choice of 1 is mine. He gets the three
approaches with this document and may pick another.

## My calls, his to correct

- Double points, 1,000 to 2,000. He said "more points".
- Two votes of one question each, as questions 9 and 10 of the show's planned order; the second vote may
  show a category of the first again.
- Only the categories that have run out start over.
- Gipfelsturm's questions are not insider questions either.
- The whole look above, and the German on the screen: "Stammpublikum", "Doppelte Punkte". The vote keeps today's line "Welche Kategorie? Und wen ärgert ihr?".
- The source line under each Stammpublikum question, in the TV's question card, in the game's type.
- The build comes in two parts. The first is the rules and the UI on today's stages. The second is the evening
  stages, after his word on the hall picture and on a picture of the studio, which does not exist yet.

## Left to the builder

Names of types and fields, how the game tells the TV and the phones which round it is, how the question
supply keeps the two pools apart, the lamp values of the evening stages within the look above, how the second
stage file is loaded and swapped in, and the remaining wording.
