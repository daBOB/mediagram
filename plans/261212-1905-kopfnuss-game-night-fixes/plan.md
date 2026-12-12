# Game night fixes, 2026-12-12

The user's list after playing Kopfnuss on 2026-12-11, and their answers on 2026-12-12 19:05:
"wait for the leader, then dive in on all of it". Branch `feat/kopfnuss-night-fixes`.

| # | Ask (user's words, shortened) | Status |
|---|---|---|
| 1 | Player drops out of Wi-Fi → pause the game, show the "technical difficulties" picture, host reacts | done |
| 2 | Lobby where every player taps ready before a game can start | done |
| 3 | Prevent button smashing in buzzer quizzes | done |
| 4 | Better, detailed tutorial for each game and the power plays | done |
| 5 | "Are all controllers synced?" — a question, answered from the code | answered |
| 6 | Not rushed: bumper, then intro sound and the host introducing the round | done |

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
- Mine: smashing = a press before the buzzers open locks that player for 1 s past the press, and
  every refused press starts the second again; a new picture's buzzers open 1 s after it shows.
- Mine: tutorials = a "So geht's" text per game, show part and power play (client/src/ui/how-to.ts) on
  every phone's ready screen and in each show step's announcement (TV and phones); an announcement waits for
  every phone's "Verstanden", at least the host's line, at most 45 s. The power plays get one before the
  practice round. Not on the TV lobby: it did not fit above the game row (seen at 1600×900).
- Mine: every show step gets the announcement after its film (not only guest rounds), with a sting and a
  "Before <round>" line; 22 new lines recorded on ElevenLabs (not yet heard by the user).

## Review

Committed on the branch as Spieltisch 0.244.0. `cargo test -p mediagram-game` (1191 unit tests and the
integration tests), clippy with `-D warnings`, and `bun run typecheck` pass. Looked at on the dev host in
headless Chromium: phone lobby with "Bereit", TV lobby with "Noch nicht bereit", and the pause.

Answer to 5: every screen is pushed by the box, phones only send taps. Each phone syncs its clock with the
box (best of several pings, again on reconnect and when the page is shown again); the controller apps are
the box's own page in a WebView. Deadlines therefore end at the same moment on every phone, and the pause
now stops everyone's clock together.

An independent review then found that a phone walking off the Wi-Fi never closes its socket, so the pause
would not have fired in the case the user saw: the host now pings every 2 s and drops a socket silent for
6 s. Also from it: the leader can start without a player who is not looking ("Ohne Anna starten", the same
call as the pause's "Ohne Anna weiter"); the host forgives the same 150 ms at the end of a buzzer lock as at
its opening, so a phone never shows a press taken that the host refused; a tap on its way when a pause
begins counts at the moment the game stopped. Left as is: an announcement cannot be skipped by the leader
(at most 45 s, my number), and pauses after a player left lengthen their lobby grace by as much.

Owed: the 22 new host lines (176–197) are unheard by the user (179 and 185 shortened, 187 to listen to);
a real game night with phones on Wi-Fi; release to the channel and funstation.
