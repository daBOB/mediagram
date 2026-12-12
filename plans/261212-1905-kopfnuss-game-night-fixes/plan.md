# Game night fixes, 2026-12-12

The user's list after playing Kopfnuss on 2026-12-11, and their answers on 2026-12-12 19:05:
"wait for the leader, then dive in on all of it". Branch `feat/kopfnuss-night-fixes`.

| # | Ask (user's words, shortened) | Status |
|---|---|---|
| 1 | Player drops out of Wi-Fi → pause the game, show the "technical difficulties" picture, host reacts | in progress |
| 2 | Lobby where every player taps ready before a game can start | todo |
| 3 | Prevent button smashing in buzzer quizzes | todo |
| 4 | Better, detailed tutorial for each game and the power plays | todo |
| 5 | "Are all controllers synced?" — a question, answered from the code | todo |
| 6 | Not rushed: bumper, then intro sound and the host introducing the round | todo |

## Decisions

- **User:** a player who does not come back is let go by the leader (or the TV): "Ohne Anna weiter". No timer.
- Mine: the game pauses after 3 s offline (a Wi-Fi blink does not stop the show); it goes on by itself after
  a 3 s countdown once everyone is back.
- Mine: the pause is the room's, for every game: the room runs the game on its own clock (server time minus
  the pauses so far) and stops that clock while paused. Every deadline the games already send stays right;
  clients take the clock shift from each view. During a game `Player::left_at` is on the game's clock.
- Mine: the stand-by picture is the user's own file, kept out of git (public repo) and staged into the app
  like the host lines; without it the TV draws a plain card.
- Mine: ready = every connected player taps "Bereit"; the leader's Start counts as their own; the leader
  still starts, so a half-chosen game never starts by itself. Readiness clears when a game starts.
- Mine: smashing = a press before the buzzers open locks that player for 1 s past the press.
- Mine: tutorials = a "So geht's" text per game (client/src/ui/how-to.ts) on the ready screen and in a
  guest round's announcement; guest announcements wait for every phone's "Verstanden" or their clock.
- Mine: every show step gets the announcement after its film (not only guest rounds), with a sting and a
  "Before <round>" line; 22 new lines recorded on ElevenLabs (not yet heard by the user).

## Review

(filled in at the end)
