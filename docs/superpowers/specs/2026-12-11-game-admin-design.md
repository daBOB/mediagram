# Game admin: correcting points after a question

Decided with the user 2026-11-28/29 (spieltisch memory `game-admin-score-corrections`), built 2026-12-11 on their
"build it and then merge it back". Their words: "we need to assign in the beginning of each game an admin who can
nullify scores or reassign scores to another person in case of close enough answers or misunderstandings".

## Decided by the user
- **Where:** games whose answers people judge (Kopfnuss, Letztes Wort, Kritzelei) and the tap quizzes, for a
  mis-tap (Buzzer-Quiz, Grenzfall, Spruchreif, Poster-Raten, Preisfrage). Not card or board games, not Dreifelder.
- **Who:** the leader picks the admin in the lobby, the leader by default. The admin plays along.
- **What:** the admin's phone has an extra key that opens the latest points. Each can be cancelled or given to
  someone else, and every fix shows on the TV, so a fix to the admin's own points is in plain view.
- **How much:** one fix per finished question. The admin sets who gets its points: nobody, the winner or anyone
  else. That also covers points nobody got. A mis-tap in a tap quiz earns what a right answer at that speed would
  have earned. Fixes change points only: out stays out, nothing is replayed.
- **Kopfnuss:** fixes count before Gipfelsturm's head start (and the Hot Seat bets, not built).
- **Build (A):** one shared points book that every game in scope hands its questions to; the admin key, the list
  and the TV note are built once in the room. Preisfrage adds each round's points instead of rewriting totals.

## How it works (my calls where the decisions left it open)
- A game hands the room each finished question as an entry: a label, who got what, what each player would have
  got with a right answer, what a player who did not answer would get, and points that come with a given win
  (Kritzelei's drawer point). `Game::take_booked`; Kopfnuss forwards its inner quiz's and guest round's entries.
- The admin's fixes: *Streichen* takes one player's points of that entry away; *an … geben* moves them to another
  player; on an entry with no winner, or for a player who answered wrong, *Punkte geben an …* grants that player's
  would-be points. After one fix the entry is closed.
- Kopfnuss closes all open entries when a guest round is paid out (its prize is settled from its points) and when
  Gipfelsturm starts (its head start is read from the totals). Later fixes to them are not possible.
- The admin key sits on the controller frame's grip, under the bag, and shows only while there is something to fix.
  The list shows the five newest entries, newest first.
- The TV shows each fix for six seconds as a banner: "Korrektur: 1000 Punkte von Kip an Eliza · Frage 3".
- On screen the admin is the **Schiedsrichter**: "Spielleitung" already names the leader. The leader picks them in
  the lobby with a "Schiedsrichter" chooser (shown once two players are at the table); their grip shows
  "Punkte prüfen".
- If the chosen admin leaves, the leader is the admin.

## Not done
- Hot Seat (not built), the out-of-scope games, undoing a fix, fixing more than one award per question.
