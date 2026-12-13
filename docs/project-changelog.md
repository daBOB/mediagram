# Project changelog

Dated entries summarizing what shipped, grouped by day. Commit hashes refer
to `main`. Full phase-by-phase detail lives in
`plans/260914-1954-telegram-linux-uploader-mlib-spec-v2/plan.md`'s
"Implementation log" sections.

## 0.213.0 — download audiobooks and course lessons on the tablet and TV

### Added
- A course's lesson rows carry the Preload control a show's episode rows have, on the tablet and the TV; a handout, which never plays, does not. A lesson is queued as "Course · Lesson" (`CoursePage.kt`, `TvCollection.kt`, `preloadName`).
- Every book in "All audiobooks" has its Preload control under its cover, since a book has no page of its own and a tap on the cover still plays it; on the TV it is one Down below the plate. Each surface's library root provides it (`LocalCardPreload`), so the department pages stay free of Hilt. The tablet's wall now also shows the downloaded mark on a book held in full.
- A screen reader hears "this lesson" or "this audiobook" rather than "this episode" (`preloadNoun`).

## 0.212.3 — audiobooks in the sidebar's tally

### Fixed
- The library tally under the sidebar — the web rail, the tablet's library rail and Settings index, and the TV — counted films, shows and courses but not audiobooks; it now ends with them ("345 audiobooks"), and a household that hides Audiobooks does not see the line on the web (`app.js`, `LibraryTally.kt`).

## 0.212.2 — cache budgets a video library can use

### Changed
- The cache budget offers the most this device can spare, as "All (183 GB)", and up to four halvings below it: 16, 32, 64 and 128 GB on the tablet, which was offered 512 MB to 128 GB — six sizes too small to hold a season, and nothing near the 183 GB it has. The TV's stepper steps through the same sizes (`CacheBudgetViewModel.kt`, `CacheBudgetBlock.kt`).

### Fixed
- A saved budget above what the device can spare is cut to what it can spare, not to the power of two below it: a 128 GB budget with 127.9 GB of room became 64 GB at the next start and lost half the cache (`CacheOpen.kt`).

## 0.212.1 — Settings after a design pass: a home cache that says when it is off, and pages that start sooner

### Fixed
- Settings › Storage said "Connected to …" in the good-news green, and the index said "home cache connected", while the "Use the home cache server" switch was off and nothing was read from the server. The status now reads "Off · found at …" (or "Off") until the switch is on, and the index adds "home cache" and its dot only then — on the tablet and the TV, which share the sentences (`LanCacheStatusLine.kt`).

### Changed
- Beside the settings index on a tablet, a page's head steps down from 112sp to 56sp, with less room above and below it: the first setting starts about a seventh of the screen higher, and Storage fits on one screen. Phones keep the full head, where it is the page's only name (`SettingsPage.kt`).
- The cache budget choices read "1 GB … 8 GB" beside "16 GB" instead of "1.0 GB", and a line under them says a smaller budget removes what no longer fits right away (`CacheBudgetBlock.kt`).
- "Takes effect the next time the app starts…" shows only when there is more than one place to keep the cache, not under the lone internal storage row (`CacheVolumeBlock.kt`).

## 0.212.0 — a downloaded mark on the poster instead of "offline", audiobooks on the tablet's Latest, and less heading above the tablet's pages

### Changed
- A title held in full on this device wears a downloaded mark, an arrow down onto a line, on its poster's top-left corner (the watched tick keeps the right), on the tablet, the TV and the web. It replaces the word "offline", which read as "can't play now". Rows with no poster (search, lists, a season's episodes, a film's versions) carry the same mark inline. A screen reader hears "Downloaded" (`CardMarks.kt`, `TvPlateMarks.kt`, `set-badge.js`, `catalog.css`).
- The tablet's Latest, Genres, genre, person, list and course pages no longer repeat their name in display type under the bar that already names them. The count line sits where it stood, and Latest's jump pills share that line, so the first posters start about a tenth of the screen higher (218 of the tablet's 2136 px). The bar's title is now the page's heading for a screen reader. The web keeps its title, since it has no such bar (`ShelfHead.kt`, `AppChrome.kt`).

### Added
- The tablet's and the TV's Latest page end with the newest audiobooks, as the web's does, with an Audiobooks jump pill; a book plays from its cover (`HomeShelves.kt`, `LatestScreen.kt`, `TvLatestPage.kt`).

## 0.211.3 — the web player after a design review: a synopsis that opens, a picker that holds the keyboard, and counts that add up

### Fixed
- "Who's watching?" makes the page under it inert while it is open, so Tab and a screen reader stay on the picker instead of walking the hidden library chrome first (`profile-picker.js`).
- A title page's synopsis, cut to four lines, gets a Read more button when the cut hides some of it; until now the rest could not be read anywhere (`title-spread.js`).
- The footer counts audiobooks and documentaries on their own, and films as the Movies shelf does, a film held in several versions once. It said "2007 films" while every shelf said 1482; it now says 1558 films, the 76 anime films included (`colophon.js`).
- A feature title with a word too long for its card is set smaller instead of broken mid-word ("WEIHNACHT/EN", "INTERSTELLA/R").
- A documentary in parts shows "Part N" in its caption: Home's row lists every documentary, and four parts with one poster and a cut-off title could not be told apart.
- On a phone the rail's icons wrap under the name instead of scrolling out of sight; at 375 px System sat off screen with nothing showing there was more.
- The counts beside departments and rail items are at 62% ink instead of 40%, 4.5:1 rather than 3.5:1.
- A greyed Play on TV says why under the pills ("Play on TV: Telegram isn't reachable"); the reason was only a tooltip, which a disabled button and a touch screen never show.
- "Could not load the catalog" has a Try again button.
- The total beside a Home row moved into its link ("See all 1482"): beside "Recently Added" it read as 1482 new arrivals.
- Poster rows leave room for the focus ring, which they clipped at the top and bottom; the cover's Details link and the pull-quote's credit are at least 24 px tall.
- The shelf badge for a title the server converts says "converted to play here" instead of "needs transcode".
- On the tablet, Continue's grid lines up its "Mark finished" links: each line of plates is as tall as its tallest, and the link sits at the foot of every plate instead of right under captions of two or three lines (`KeptWall.kt`).

## 0.244.0 (Spieltisch) — after a game night: a pause for a lost phone, a ready check, a buzzer lock, and rounds that are explained

### Added
- A phone gone for 3 s pauses whatever game runs. The TV shows the stand-by picture (the household's own file, staged like the host lines and kept out of git) and the walnut speaks to it; every phone shows who is missing. The game goes on 3 s after everyone is back, or when the leader or the TV taps "Ohne … weiter". The room runs games on its own clock and stops it while paused, so no answer time is lost.
- Before any game every player taps "Bereit" beside the game's steps on their phone; the TV names who is not ready yet and marks the ready ones with ✓. The leader's start counts as their own, and the leader can start without someone who is not looking ("Ohne Anna starten").
- Every part of the Kopfnuss show is announced after its film: a short sting, the host's line, and its steps on the TV and every phone. It goes on once everyone has tapped "Verstanden" (at least the host's line, at most 45 s). The power plays get the same before the practice round, and the practice round says what each one does and how to get free of it.
- 22 new host lines: before each round, a second time for Qual der Wahl, during a pause and when everyone is back.

### Changed
- The host pings every phone every 2 s and lets a socket go after 6 s of silence. A phone that walks off the Wi-Fi never closes its socket, so before this its player stayed seated for about a quarter of an hour and the pause could not happen.
- A buzzer pressed before it opens locks that player for a second, and every further press starts the second again: the picture rounds, Letztes Wort and the Gipfelsturm puzzles. A new picture's buzzers open a second after it shows.
- Scripts and bots that start a game must send `set_ready` from every phone but the leader's first.

## Funstation — iPhones under the paid Apple Developer membership

### Changed
- The household's Apple ID joined the paid Apple Developer Program on 2026-12-11; Apple added it to the team the signing tool already used, so the session, the certificate and the apps' identities stay. The limit of three iPhones a week is gone (a hundred a year), and an install lasts a year instead of a week.
- Funstation's iPhone service records with each install how long it lasts, asking Apple at that moment whether the team is in the paid programme (`Known.days`, `Phone.paid_team`), and counts every device's days from that. A list written before reads as seven days, which is what those installs are. The TV no longer asks to plug a year-long install in after a week.
- The message for a team whose places are taken no longer names three iPhones a week: "Apple lässt gerade kein weiteres iPhone zu – im Browser mitspielen".

## 0.243.0 (Spieltisch) — the TV's home screen shows which build runs

### Added
- The home screen of the game night prints "Spieltisch" and its version small in the top right corner, so anyone at the TV can tell which build is installed. The packer writes the number of `client/package.json` into the page (`vite.config.ts`, `src/version.ts`).

### Changed
- Im Bilde's line on the home screen says "bunt gemischt" instead of "Bilder einer Kategorie", which it no longer plays.

## 0.242.0 (Spieltisch) — every mini game has sound effects

### Added
- The quiz, Grenzfall, Spruchreif, Poster-Raten, Eulenspiegel, Im Bilde, Gleich und Gleich, Der Reihe nach, Dreifelder, Kritzelei and Letztes Wort now sound on the TV, in the game-show voices Kopfnuss and Preisfrage already had, the same moment sounding the same in every game: a chime for something new, a beep as the phones open, a click for each player who is done, the last three seconds ticking, a bell for a solution, a ta-da for a winner, a falling zap for someone who is out, the buzzer for a buzz (`client/src/tv/minigame-sound-cues.ts`). They follow the TV's effects volume. Until now only Zündstoff, Preisfrage and Letztes Wort's buzzer were heard outside the show.
- A game played as a round of the Kopfnuss show, or on the Gipfelsturm, brings these sounds along. The show's own questions sound as before.

## 0.241.0 (Spieltisch) — Letztes Wort: the round's host is announced, and sees how the round goes

### Added
- Before each round the TV shows who hosts it for four seconds ("Diese Runde moderiert", the avatar, the name), and only then the question. The others' phones say "… moderiert"; the host's phone shakes and already shows the question with its answers to read ahead. Also in the first round, and when a host who left is replaced.
- The host's phone shows how the round is going, which the host cannot follow on the TV while judging: the round of how many, who holds the stick, and who is out.

### Changed
- A round's hidden time still runs from when the buzzers open, now after the host's beat (`LetztesWortConfig.host_ms`, 0 in most tests).

## 0.240.0 (Spieltisch) — mixed categories, and a countdown before every game

### Changed
- Im Bilde mixes its pictures from the whole pack: every picture of a game comes from another category while there are that many, each with its own category's question. It used to show one category per game (seen at a game night: three flags, then eight dragons in a row). In Kopfnuss this holds for the Im Bilde round and for Im Bilde on the Gipfelsturm.
- The Gipfelsturm's own two questions (Qual der Wahl without a vote) come from two categories drawn by lot, not both from one.

### Added
- A started game begins after a countdown of three seconds on every screen: the TV lays "Macht euch bereit", the game's name and 3-2-1 over its lobby with a tone per number, every phone shows the same in its frame and shakes once. The start can be called off with "back to the lobby", nothing can be changed while it counts, and a table that can no longer play when it ends stays in the lobby. The room counts (`room_start.rs`, `RoomConfig.start_countdown_ms`; tests and the simulation start at once).

## 0.239.0 (Spieltisch) — a player can change their name

### Added
- The lobby's "Avatar wählen" is now "Name und Avatar": its page starts with a field for the player's name. A phone that joined before never sees the join screen again, and the controller apps keep the name for good, so until now a name could not be changed at all. The new name goes to the box with a hello on the seat's token, which the box has always taken over; the TV and the other phones show it at once.

## 0.238.0 (Spieltisch) — Zeichenbrett for Android tablets

### Added
- Zeichenbrett, Kritzelei's drawing board, as an Android app (`com.mediagram.zeichenbrett`), behaving as the iPad's does: the handover, the paper with colours, widths, eraser, undo and clear, and who got it. It is a second flavour of `android/controller`; the board is drawn natively in Kotlin (`Board*.kt`, `PaperView.kt`), its logic carried over from the iPad app with its tests. It is the board and never a player; the Spieltisch app on Android is never the board.
- The box hands it out like the controller app: the Spieltisch app carries `zeichenbrett.apk`, the game server serves `/zeichenbrett.apk`, and the join page shows "Zeichenbrett-App installieren" to an Android tablet in the browser.

### Changed
- The game's texts call the drawing board a tablet, not an iPad: "Du zeichnest – hol dir das Zeichenbrett", "Dieses Tablet ist das Zeichenbrett. …", "Kritzelei braucht ein Tablet als Zeichenbrett.".
- `scripts/stage-controller-apk.sh` stages both Android apps; the controller's own file is now `controller-spieltisch-release.apk`.

## Funstation — iPhones and Apple's limit of three

### Fixed
- A free Apple ID takes three iPhones (and, counted apart, three iPads) within 7 days. From the third on, no iPhone could be installed on or re-signed, not even one already on Apple's list: xtool asks Apple to register the phone on every install, and a full team answers 403 before it looks whether the phone is registered. Funstation now runs our own make of xtool 1.24.0 (`scripts/funstation/make-patched-xtool.sh`, `scripts/funstation/iphone/xtool-full-team.patch`) that looks the phone up on a 403 and carries on when it is listed; `setup-funstation.sh` accepts its sum beside upstream's.
- The TV guide named the wrong cause ("Installieren hat nicht geklappt – Kabel neu einstecken") for a fourth iPhone. It now reads "Apple erlaubt nur 3 iPhones pro Woche – im Browser mitspielen".

### Added
- `xtool ds devices set-status <id> ENABLED|DISABLED` in that make: Apple offers a free Apple ID no page to manage its devices.

## 0.237.0 (Spieltisch) — Kopfnuss: a free stake on the Hot Seat

### Changed
- A Hot Seat bet's stake is typed on the phone's number pad now: any whole amount from 1 to the points the player has when the betting opens. The four stake buttons (100, 250, 500, everything) are gone. The range is still tapped first; the pad then reads "Dein Tipp: 3 bis 4 – wie viel setzt du?" with the player's points under it and the key "Einsatz setzen". A player without points sits the bet out, as before.

## 0.236.0 (Spieltisch) — Kopfnuss: Folge is back on the Gipfelsturm

### Changed
- Folge is in the Gipfelsturm's lot again, beside Vokale, Verbindung and the twelve games of the show: fifteen kinds a round can draw. 0.235.0 had taken it out on a wrong reading of which puzzles were meant to stay.

## 0.235.0 (Spieltisch) — Kopfnuss: the Gipfelsturm draws its quiz from all the show's games

### Changed
- A Gipfelsturm round draws its quiz from fourteen kinds now: Qual der Wahl, Stammpublikum, Preisfrage, Grenzfall, Eulenspiegel, Im Bilde, Der Reihe nach, Letztes Wort, Kritzelei, Spruchreif, Gleich und Gleich and Poster-Raten, and the puzzles Vokale and Verbindung. Folge has left the lot; its puzzles stay in the pack. Before, the hill quizzed only from the puzzles.
- Two rounds of the drawn game are played: two questions, pictures, articles, posters, proverbs, countries or sets; in Kritzelei two drawings by two drawers drawn by lot; in Letztes Wort two questions. The game's own points place the players: the most points climbs two steps, the next most one, and two level at the top guess, as before. Who scored nothing does not place.
- The drawn game plays on its own stage, with its own cards on the TV and its own screens on the phones, and the picture returns to the pyramid for the climb. Qual der Wahl and Stammpublikum are asked on the studio floor without a vote: two questions straight, the category by lot.
- A game that cannot be played at that moment is not in the lot: no posters, no articles, no drawing board, fewer than three players for Letztes Wort, no insider questions. No game is drawn twice in a row while there is another. The show's totals are set aside while the game counts its own points and come back after it; they stay hidden on the hill.
- In a game many can score alike in, more than two can be level at the top. Then the first two in the game's order guess, as two level always did, and everyone else level with them climbs one step with the second. Before this rule a third player level at the top would have climbed nothing.
- After a drawn game the pyramid stands for two seconds as it was before the climbers move, so the climb is seen, its step sounds and the walnut has his line. The question sounds of Qual der Wahl and Stammpublikum play in every round that draws them, not only in the first.
- The Gipfelsturm takes longer for it. In 300 simulated shows for each table size its median is 13 minutes with four players (9 before), 17 with six (10) and 22 with eight (12). With the Hot Seat an evening comes to about 41 minutes for four and 62 for eight. The leader at the hill's start wins less often: 61 in 100 shows of four (65 before), 32 in 100 shows of eight (47 before). All 4,500 simulated shows reached the ceremony.
- Hot Seat: a bettor's phone keeps their own bet in sight while the seat answers ("Dein Tipp: 3 bis 4 · 500 Punkte"). Before, it only said to look at the TV.

## 0.234.1 (Spieltisch) — Kopfnuss: the Hot Seat after its review

### Fixed
- A player whose phone was asleep at the moment their turn on the Hot Seat came lost the turn for good. They now wait behind the players who are there and sit as soon as they are back; only a player who is still away when everyone else has sat is passed over.
- The wait before the next question told the seat whether the answer had been right: 0.4 seconds after a right one, 1.5 after a wrong one. It is half a second after every answer now, so the seat learns its result with the room when the time is up. A wrong answer no longer costs extra time.
- A seat whose category has no question left is passed over and no bet on it counts. Before, it ended at once with "0 richtig" and every bet on 0 to 2 won.
- The betting stands for at least four seconds, also when nobody can bet (a table of two where the other has no points). The seat's first question came 1.5 seconds after the round's name before.
- A phone that lost its connection while an answer was on its way kept its answer keys locked until the clock ran out, which on the Hot Seat is the rest of the run. After a reconnect a question is shown afresh with its keys open.

## 0.234.0 (Spieltisch) — Kopfnuss: the Hot Seat, and Verbindung on the Gipfelsturm

### Added
- The Hot Seat, a round of its own between Letztes Wort and Preisfrage. Every player sits once, the last place first and the leader last. The seat gets a category drawn by lot; the others bet on how many questions it will answer right (0 to 2, 3 to 4, 5 to 6, 7 or more) and stake 100, 250, 500 or everything they have; then the seat has 30 seconds for as many questions as it can answer. Only when the time is up does the TV show which answers were right, and after that who had bet what. A hit pays the stake on top, a miss loses it; the seat earns 200 points for each right answer, and a wrong answer costs a second and a half. No power plays in this round.
- The round has its own stage: a red club chair on the riser, and the seat's figure in front of it in the spot. The figure stands; the sitting animations exist for one figure only so far. Its film is not rendered yet, so the round is named on a card.
- The host has a word after a poor run (two right answers or fewer) and keeps quiet through the betting and the seat's half minute.
- Gipfelsturm draws its quiz from three kinds now: Verbindung joins Folge and Vokale, with the 30 puzzles of the Sag's doch einfach pack. Two of the four things show at first and one more every 15 seconds; naming what connects them pays 3, 2 or 1 like the others.

## 0.233.0 (Spieltisch) — Kopfnuss: every guest round is announced, and the walnut stands with the players

### Added
- After a guest round's film the show holds for 6.5 seconds on the round's own stage: the TV shows the round's name and one line on how it is played (the shelf's first sentence about that game), and the host says his line for the round. Before, a round's first clock started about 3.5 seconds after its film and almost none of those lines found room. Ten rounds, so a show is about a minute longer. A round that falls out is not announced, the quiz rounds and the Gipfelsturm have no such beat, and a show without films has none either.
- In a guest round the host stands in the row with the players, on the free place right of the last one, small as they are. He used to be off the stage there and talked unseen.

## 0.211.2 (media) — the code-standards check reads the checkout it runs in

### Fixed
- The pre-push check refused a push from `main` over a game source file it counted at 201 lines; the file had 195. The test's program had been built from another checkout into this one's cargo output, cargo still took it for fresh, and it kept that checkout's path. The code-standards tests now ask at run time which checkout they are in, so a program built elsewhere checks the files in front of it, and can no longer pass a tree it never read.

## 0.232.1 (Spieltisch) — Kopfnuss: four more cases the walnut's lines can wait for

### Fixed
- Seven of the host's lines are bound to a case their group does not say, and were left unsaid once the lines' list labelled them. The TV now names those cases: two or more wrong answers ("Ihr seid sehr menschlich"), any question after the show's first ("Das hier war aber kein Anfang mehr"), a climber alone in front by one step ("Eine Nasenlänge voraus"), and a Kritzelei drawing that someone guessed ("Erkannt!").

## 0.232.0 (Spieltisch) — Kopfnuss: the walnut has a word when the Schiedsrichter moves points

### Added
- When the TV shows a correction by the Schiedsrichter in Kopfnuss, the host says one of his lines for it ("Die Regie greift ein …", "Punkte verschoben …"). He keeps quiet about it while an answer clock runs, and a correction that comes while he is still talking goes by without a word.

## 0.231.0 (Spieltisch) — Kopfnuss: the walnut speaks, and the phone's small faults

### Added
- The host says his recorded lines on the TV. At a moment of the show the TV picks one that fits: after a question's answer (by how many were right), one per vote (a joke about the door's category when nothing was thrown, otherwise a word on the throw), on about every other standings card, after Eulenspiegel and Im Bilde, before a guest round, at the Gipfelsturm's start, throws, climbs and summit, and at the show's start and end. A question about football gets the football joke.
- He keeps quiet while the room is asked something on a clock, and a line has to be over before the next clock or round film starts, so a line that is too long for its moment stays unsaid. A line he has said rests for three game nights; a moment with no line left is silent. The TV remembers what he has said.
- His jaw moves only while a line plays; it used to flap all the time.
- He is in the picture where he talks in the show's own quiz rounds: at the doors he stands in the row with the players, and while the answers lie on the studio floor he floats beside the podiums. Before, he hovered outside the doors' picture and behind the question card.
- A line that only fits a narrower case than its group ("Alle richtig", "Zweimal dasselbe", "Zwei Stufen") is said only when that case is true, once the lines' list labels it so.
- The recordings are not in git. The app serves `/kopfnuss-host/` from its assets, and `scripts/stage-kopfnuss-host-lines.sh` (run by `release-spieltisch.sh`) copies the list and every recording it names there. A release made without them has a silent host and says so while it is made.

### Changed
- In Kopfnuss's own quiz rounds the answer stays up 5 s, as in every other quiz, instead of 4: the host's word on it needs that long.

### Fixed
- A round film that was given up because it started too late no longer plays on unseen and muted under the round's start.
- A long answer under the ice wraps and keeps its mark, and its pictures are thrown away when the screen closes.
- A touch the phone cancels is no longer a tap on an iced answer or a rope.
- A price or estimate sent while the connection was gone is sent again instead of leaving the keypad locked.
- On a phone held upright the turned frame keeps clear of the camera cutout.
- Dreifelder, Letztes Wort and Zündstoff keep the points off the grip, like the other games without a running score.
- A quiz round that falls out for lack of questions deals no power play.

## 0.230.0 (Spieltisch) — the Schiedsrichter: a player who can correct points

### Added
- The leader picks a Schiedsrichter in the lobby, by default themselves. In a game that player's phone has "Punkte prüfen" under the bag: the five newest questions or turns with who got how many points. A question's points can be cancelled ("Streichen"), moved to another player, or given to a player whose answer was right after all, with the points a correct answer would have earned at their time. Each question can be corrected once.
- The TV shows every correction for six seconds ("Korrektur: …"), so the room sees what changed.
- Quiz, Plakat, Preisfrage, Kritzelei, Letztes Wort and Kopfnuss (its own questions and its guest rounds) report what they scored; a round that is over closes its questions for corrections. Games that keep no running score have nothing to correct.

### Fixed
- Preisfrage's totals follow the round's points from the reveal on, so a corrected point shows in the total.

## 0.229.4 (Spieltisch) — the lobby keeps the game's settings, the avatars get a view of their own

### Changed
- In the landscape frame the lobby is one column of the game's settings and the start button. "Avatar wählen" opens the avatars in their own view, together with the screen-lock tip and the Android app link; the lobby had been crowded with 22 avatars beside the settings.

## 0.229.3 (Spieltisch) — shelf art for the five newest minigames

### Added
- Letztes Wort, Gleich und Gleich, Der Reihe nach, Eulenspiegel and Im Bilde have a poster and a backdrop on the shelf; they were the only games without. Made like the rest of the set: each picture starts from a rule of its game, and the title sits in the scene (a departure board, a T-shirt, wall tiles, a sack, a framed embroidery).

## 0.224.0 – 0.229.2 (Spieltisch) — Zeichenbrett on the iPad, the Spieltisch app for Android phones, and the merge

### Added
- Zeichenbrett, the iPad's own drawing board app (0.225.0): an iPad on funstation's cable gets it instead of the Spieltisch player app. The TV asks "Neues iPad erkannt – Zeichenbrett installieren?". The app is always the drawing board and never falls back to playing.
- Android phones that joined in the browser see "Spieltisch-App installieren", on the join screen (0.226.0) and in the lobby (0.227.0), and download the controller app from the box at `/spieltisch.apk`. iPhones and the apps never see the link.

### Changed
- The TV's Kritzelei paper takes about 70% of the screen width instead of 55% (0.229.1).
- 0.229.0 merges the Kopfnuss show branches, the funstation avatars, the iPad and Android apps, and the unmerged 0.217.1 work into main. 0.224.0 only renumbers past the funstation avatars build.

### Fixed
- Android 17 no longer puts a "choose a device" picker between the controller app and the TV: the app targets API 36 (0.228.0).
- A phone that kept its page open while the box was updated reloads the new page when it reconnects, instead of going on with the old controller (0.229.2).

## 0.223.0 (Spieltisch) — Avatars and 3D stages made for the funstation

### Changed
- The 3D stages draw at the screen's own resolution: on the funstation 3840x2160, where the Kopfnuss arena drew at 960x540 and the podium and table games at 1920x1080. Each drops once to a lower scale if it runs under ~32 fps; a pause or a run of avatar loads does not count as running slow. Measured on the funstation with four avatars, neither the arena (45–67 fps) nor the podium (86) had to. Zündstoff ran 50 fps, but still with flat figures (see below).
- Avatar colour maps are 4096 instead of 2048, normal maps 2048 instead of 1024 (the app grows from 242 to 387 MB).
- On a GPU with BC7 the avatars' textures load as BC7. The funstation's driver offers ASTC too, which three.js took first, but only unpacks it in software at four times the memory.

### Fixed
- Releases shipped the avatars from November (five clips, WebP textures): the release script built them only when the avatars folder existed, and the tool did nothing once the Meshy files had moved to the home server. It now always rebuilds them, swapping the old ones out only for a finished set, and the tool stops when it finds no avatars.
- Zündstoff loads the avatars' KTX2 textures. It could read only the old WebP copies, so with copies made since 0.192.8 every seat showed a flat figure.
- The Kopfnuss arena's confetti keeps its size at a higher drawing scale, where it would have shrunk to a quarter.

## 0.222.0 (Spieltisch) — the controller: a toy handheld in landscape, power plays you can touch, and precious

### Added
- Every phone screen sits in one frame held sideways: a grip on the left in the player's colour with their avatar, name and points, the power plays working on this phone and the three slots of their bag, and the screen on dark glass beside it. The apps hold the phone in landscape; a browser page held upright lays itself out sideways, and a touch lands where the finger is. Before anyone has joined the grip is empty; where the show hides the points the grip hides them too, and through a guest round, which counts its own points from zero, it keeps showing the show's total.
- Kopfnuss's question screen: the question and the clock in the middle, the answers as moulded keys on the right with their text in the centre, laid out for two to eight answers. A buzz round shows one round buzzer with "Passe" under it.
- The five power plays are drawn over the real keys and are handled by touch: Lauffeuer burns across the keys, Verschnürt lays ropes from top to bottom (three, five when it landed twice, six at most) that are cut one swipe at a time, Glibber covers every key from the first moment and is rubbed off, Eiszeit puts a layer of ice on every key for each hit and a layer breaks after eight taps, Lichtkegel leaves a cone of light in the dark.
- Two power plays on one phone: ice with slime under it turns green and is harder to read through; fire in the dark shows its flames and lights next to nothing around them.
- Power plays are precious: one is dealt at the start of each quiz round (Qual der Wahl twice, Stammpublikum once), so three a show. Everyone at the table is dealt to, also a phone that is asleep at that moment; who joins later waits for the next round. The bag keeps kinds in three slots. At a vote a player may throw one, picks which, and may answer "Nicht werfen"; what is left is thrown at Gipfelsturm as before.
- The host tells each phone its bag, whether the points are hidden, and the question's text (`PhoneView.bag`, `PhoneView.hide_points`, `PhoneScreen::Choice.question`).
- On the TV a question's four answers lie on the quiz studio's floor as fields in the answer colours, in front of the players' rings, and when the question is resolved every character steps onto the field of its answer; who gave none stays on the ring. The right field lights up and breathes, the others dim. The answer cards that covered the players are gone there, and the question's card keeps to the top.
- On the TV every power play of a vote flies in a bow from the player who threw it to the player it hits, in step with its sound, and the hit character shows it from the moment it lands and while the answers are open: a block of ice (Eiszeit), ropes (Verschnürt), flames (Lauffeuer), slime (Glibber), a cone of light in the dark (Lichtkegel).

### Changed
- The show's stage and its films fill the TV screen; only what is written keeps the page's margin. Before, the stage sat inside that margin with the page's green around it.
- Every vote of Qual der Wahl offers four categories, one for each of the hall's four doors (three before), each on a cream sign over its door; the chosen one's sign turns gold. The prompt and the vote's result hang over the doors, clear of the players.
- Eiszeit is tapped off instead of wiped; its line in the vote reads "Eis auf jedem Knopf", and the practice round says how to get through each power play under its new rule. Its line on the TV about the dealing reads "Jede Quizrunde bringt dir ein Power-Play. Wirf es vor einer Frage auf jemanden oder heb es dir auf."
- The other screens are arranged for a wide glass, their parts unchanged: the lobby (settings on the left, avatars on the right), Gleich und Gleich and Der Reihe nach (what is asked on the left, what is tapped on the right), the number keypads of Preisfrage and the estimate (the keys on the right, all on screen), Letztes Wort (buzzer on the right; the host's answers scroll while the verdicts stay), and the card desk (the hand along the bottom).
- The aim and throw pads, which are played upright, keep the phone upright and get no frame.
- The simulation's bots throw at one vote in three and its report counts the votes without a throw.
- A tap on ice and a cut rope are felt in the hand: the apps vibrate through the kinds they already know, so neither needs a new build for it.

### Removed
- The four fixed bows in front of the doors when a vote was resolved: they showed no throw. They are hidden at load and gone from the stage kit's source, so the next bake drops them.
- The WebGL layer that drew the power plays (`gl-layer.ts`, `power-frame.ts`, the shaders): they are drawn on a 2D canvas over the keys, which every phone the household owns can do.

### Not done
- Seen only as pages in a desktop browser: not yet on a real phone, in the Android or the iOS app, or by the players. The five looks on the TV, the answer fields and the throws were built in one night and have no verdict yet.

## 0.221.0 (Spieltisch) — Kopfnuss: every step on its own stage, and a film for each

### Added
- Ten new stages in the stage kit, fourteen in all, each baked into its own file (`client/public/kopfnuss/world-<set>.glb`, 0.3–2.8 MB): the door hall, the quiz studio, the evening hall (Stammpublikum's vote), the glass chamber (Gleich und Gleich, Der Reihe nach), eight studio stages with one giant prop on a riser (Kritzelei's pencil, Spruchreif's pear tree, Poster-Raten's billboard, Grenzfall's barrier, Letztes Wort's chair and clock, Preisfrage's parcel, Eulenspiegel's mirror, Im Bilde's developing tray), the hill of cubes with twenty steps, and the winner's stage. Every guest stage has eight places.
- The TV plays each step of the show on its stage. It holds only the running step's stages (door hall and quiz studio together, evening hall and quiz studio, hill and winner's stage), a bumper already brings in the coming one underneath, and a stage that has not arrived leaves the last one standing. `canvas.dataset.fps` reports the frames drawn per second, for measuring on a real TV.
- One move per question: each stage's prop plays its move when the round on it reaches a new question or turn (the barrier lifts, a pear drops, the chair turns), and the hill's star turns with each round. A TV that joins mid-round plays no old moves; nothing moves under reduced motion.
- In the show, a guest round's screen plays as cards over its stage once the 3D arena is up: the felt goes, every card ends above the row where the players stand, and loose text gets a dark card of its own. The standings after a round sit above the players too, and so do the practice round's card and the card for a step that falls out. From five players on, the heads on a round's screen (who is done, who buzzed, whose tip is in) form one row under the players' feet. Games played on their own, and the show without 3D, look as before.
- Bumper films: all thirteen steps have a place for their film, built from the game's own stages, and the stage's prop makes its move once the name stands. The name is called in the host's voice, and the walnut's mouth moves for as long as the take needs (`said_s` in `sound/manifest.json`).
- A release ships the bumper films that exist: `scripts/stage-kopfnuss-bumpers.sh` looks for all thirteen, names the missing ones and skips them (their rounds show the name on a card), and still refuses a film that fails its check.

### Changed
- Players stand on their stage's own places. A group smaller than the row stands in its middle; more players than a stage has places (seven or eight in the door hall and the quiz studio) share the row from end to end.
- The host leaves the stage while a guest round plays: its cards fill the upper part of the picture and the players the lower. During Gipfelsturm he hovers on the right of the hill, clear of the puzzle card.
- Stammpublikum's vote in the evening hall: the header and the seats are cream on the dark wall, and the category names stand on the four lit boards.
- Gipfelsturm's climbers stand on the hill's own twenty steps; two on one step stand on neighbouring cubes.
- Preisfrage's price reveal in the show: a smaller price, and who won what in a row under the players' feet.
- The question rounds' film is called "Qual der Wahl" (was the stand-in "Fragerunde"). A letter with a tail under the line stands on its tail: QUAL read OUAL.

### Removed
- The single stage file `kopfnuss-arena.glb`, and the bumper kit's own cube hill (`cube_hill.py`): the films use the stage kit's.

### Not done
- No film is final: drafts in half resolution exist, the 1080p renders are still to be made, so a release from this state shows every round's name on a card.
- The frame rate has not been measured on the funstation; everything was checked in a browser on the development machine.
- Stammpublikum's evening hall comes out nearly as bright in its film as the hall by day.
- With eight players the cards were checked on test pages with the real styles, not in a game with eight phones.

## 0.220.0 (Spieltisch) — Kopfnuss simulation

### Added
- `kopfnuss-sim` plays whole Kopfnuss shows with bots through the real room, lobby to ceremony, on its own clock: `cargo run --release -p mediagram-game --bin kopfnuss-sim -- [--shows 200] [--players 2,4,6,8] [--mix normal|messy|chaos|all] [--titles <file>] [--articles <dir> | --sample] [--tempo normal|relaxed|speedrun] [--replay <seed> --players <n> --mix <mix>]`. Nine bot kinds (Sharp, Average, Weak, Sleepy, Leaver, Latecomer, Fumbler, Chaos, Silent) read their own phone like a person, right at their own rate, and use power plays like people. The report gives per player count and mix how many shows finished, the evening's and each step's minutes, the points by part of the show, Gipfelsturm's rounds, guessings, critical hits and where the winner started, and every stuck show, crash and broken rule with its seed; `--replay` prints one show's every tap.
- A night can carry one seed that reaches every random draw of a show, so a simulated show plays again exactly; real nights have none.
- Every show game can tell the simulation its right answer; the room and the phones never ask for it.
- A seeded run of shows in each mix is part of the test suite.

### Changed
- Letztes Wort: the host has 20 seconds to judge a buzzed answer; after that the round goes to the next player present and starts afresh, as when the host's phone drops. A host who stayed but never judged held the show forever.

### First results (4,500 shows, made-up films and articles)
- Every show reached its ceremony at 2–8 players in every mix and tempo: nothing stuck, crashed or broke a rule.
- With bots that answer within seconds, an evening takes about 25 minutes at 2 players, 32 at 4 and 42 at 8; Gipfelsturm about 7, 10 and 14 rounds.
- Guest rounds bring 65–77 % of the points, questions 13–21 %, Stammpublikum 9–14 %.
- About half of Gipfelsturm's rounds end level at the top at 4 players (three in four at 8) and go to the guessing; critical hits almost never happen; the player leading when Gipfelsturm starts wins about 9 times in 10 at 2 players, 7 in 10 at 4 and 5 in 10 at 8.

## 0.219.0 (Spieltisch) — Kopfnuss: the new Gipfelsturm

### Added
- Gipfelsturm is a hill of 20 steps. Everyone starts on their share of the leader's points (the leader on step 10, nobody below 1), and the first to the top wins: no question limit and no clock.
- Each round draws Folge or Vokale by lot and plays two of its puzzles on the buzzer. These Sag's doch einfach puzzles are asked only here. Folge shows its three hints one at a time, 15 s each; Vokale shows the category and all four items without vowels, on one 45 s clock. A buzz stops the clock, the buzzer says the answer out loud, the solution reaches their phone and they judge themself; wrong is out for that puzzle. A right answer pays 3, 2 or 1 by the hint or stage showing at the buzz.
- The round's points place the players who scored: first climbs two steps, second one. Two level at the top type an estimate on a keypad (29 of Outquizzed's estimate questions); the closer climbs two.
- *Behalten*: at a vote, the power play drawn can go into the bag instead of at someone, three at most ("Beutel voll"). Before each round on the hill, a 10 s window lets each holder throw a charge: *Ausrutscher* slips the target a step at once, *Bremsklotz* takes a step off the target's climb this round. Ausrutscher from every other player at the hill (at least two) sends the leader to step 1.

### Changed
- Kopfnuss's ending shows places, never points, on the TV ceremony and the phones: the hill decides the order. The summit bonus that lifted the winner's points is gone.
- Until the hill of cubes exists, the 20 steps stand two to a tier on today's ten-tier pyramid, 3D and 2D.

### Removed
- The old 90-second climb with its own question stream and head start by rank.

## 0.218.0 (Spieltisch) — Kopfnuss power plays: Eiszeit, Glibber, Verschnürt, Lauffeuer, Lichtkegel

### Added
- Five power plays replace the four tricks. Each gets in the way of the target's finger on their answer buttons: *Eiszeit* frosts all four over, rubbing wipes the frost and it stays off; *Glibber* slimes them, rubbing clears it but it flows back; *Verschnürt* ties ropes around each button, a swipe cuts them; *Lauffeuer* is one fire that grows until the buttons are burnt down and can no longer be tapped; *Lichtkegel* turns the screen black and moves the buttons, the finger is a flashlight. On a phone carrying a power play an answer counts only on a double tap on a freed button.
- Two on one phone play at once. Lauffeuer cancels Eiszeit and Verschnürt (only the hit phone learns of it); with Lichtkegel the fire lights every button. The same one again is stronger: Lauffeuer burns down after 6, 4 or 3 s; Verschnürt has 2, 3 or 4 ropes per button; Eiszeit needs 1, 1.5 or 2 times the rubbing; Glibber flows back after 1.5, 1 or 0.75 s; Lichtkegel's light shrinks to two thirds or half.
- A practice round before question 1 lets every phone try all five on easy questions for no points, while the TV names each and says how to get through it. Once a night.
- The looks are drawn with WebGL shaders of our own; a phone without WebGL gets flat covers that the same moves clear.

### Changed
- At each vote every player gets one power play by lot and throws it at someone; there is no choice of two any more. Nothing bounces off, and there is no limit per phone.
- The TV shows who threw what at whom, as thrown; "prallt ab" is gone.

## 0.216.0 (Spieltisch) — Kopfnuss becomes the show, with Stammpublikum, Eulenspiegel and Im Bilde

### Added
- Kopfnuss plays as one show in a fixed order of 14 steps: Qual der Wahl (questions 1–3, a vote before each), Kritzelei, Gleich und Gleich (one set), Qual der Wahl (5–7), Der Reihe nach (one set), Stammpublikum (9–10), Spruchreif, Poster-Raten, Grenzfall, Letztes Wort, Preisfrage, Eulenspiegel, Im Bilde, Gipfelsturm. Each step opens with its bumper film, or its name on the TV where it has none yet.
- The other games play inside the show as guest rounds, on their own phone and TV screens. During a round the scores are its own; afterwards a standings card shows what it paid. The question games pay by place (3000, 2000, 1000, everyone else 500; a player with no points 500), Eulenspiegel and Im Bilde keep their own points. A player who joins during a guest round plays from the next step on.
- A step that cannot be played tonight falls out with its reason on the TV: no drawing board for Kritzelei, too few players, no posters or no articles. A board away for a minute ends Kritzelei. The lobby says „Ohne Zeichenbrett fällt die Kritzelei aus.“ when Kopfnuss is picked without one.
- Stammpublikum: questions 9 and 10 come from the insider questions, four categories on the doors, one vote per question, double points (2000 down to 1000). The TV names the film or series a question is about and shows „Doppelte Punkte“.
- Eulenspiegel: a picture puzzle as a buzzer round, also in the lobby. Buzz and say the answer out loud; the solution appears on the answerer's phone, who taps Richtig or Falsch. Wrong is out for that picture, „Passe“ passes. Five pictures, 1000 per right answer. Its pictures stay out of git.
- Im Bilde: the same buzzer round with the image questions of the Outquizzed pack, five from one category, also in the lobby.

### Changed
- The TV counts the show's questions „Frage x von 10“ and names the step in the header. Kopfnuss no longer follows the lobby's length.
- Insider questions are asked only in Stammpublikum, never in the other question rounds or Gipfelsturm.

## 0.215.0 (Spieltisch) — Kritzelei: five seconds with the word, five to say who got it

### Changed
- After „Ich bin dran“ the tablet shows the drawer's word alone for five seconds with a countdown. Drawing and the turn's clock open when they are over; before, the 90 seconds started with the tap. The TV says who is up and counts along without the word. The lobby's tempo does not stretch these five seconds.
- When the time is up, the who-got-it list still opens by itself, but closes after five seconds as „Niemand“; before, it waited without limit. The TV's clock and the tablet count those seconds. A list the drawer opened with „Erraten!“ while time was left waits as long as they need, as before.
- A tablet that is away loses the drawer nothing: the 90 seconds do not start without it, and the five seconds after time is up start again when it is back.
- The five-second screen is drawn by the game page inside the iPad app, so an installed app shows it without a new build. Only the seconds in the who-got-it list need the app built from this version.
## 0.214.0 (Spieltisch) — Gleich und Gleich and Der Reihe nach

### Added
- Two games in the lobby that are played on the phones while the TV waits. *Gleich und Gleich*: the TV names two topics, each phone gets eight names one at a time and puts each under one of them. *Der Reihe nach*: each phone gets five events, or the five parts of a sentence, and taps them in order. Every tap is final and the phone never says whether it was right; then the TV shows the solution and each player's result, the fewest right first. A name under its topic pays 125, each item of the longest run in the right order pays 200. A game is 3, 5 or 8 sets by the lobby's length, a set 45 s at normal tempo, for one to eight players. Neither is part of Kopfnuss yet.
- 35 sets for Gleich und Gleich and 37 for Der Reihe nach (`questions/gleich-und-gleich.json`, `questions/der-reihe-nach.json`). Kids mode draws only the sets marked for children. Both packs take part in the question history (`gug:`, `drn:`), so a night repeats no set until its pack has run out.
- The question editor lists both packs and edits a set as one form: two topics with their names, or five items in order with their years. *Prüfen* runs their rule tests and names the set that breaks one.

### Changed
- The phone views moved from `protocol.rs` to `protocol_phone.rs`; nothing on the wire changed.
## 0.211.1 (media) and 0.212.1 (Spieltisch) — security update

### Fixed
- serde_json 1.0.157 closes RUSTSEC-2026-0649 (deserializing a `RawValue` from a map skipped JSON validation) and RUSTSEC-2026-0650 (parsing a `Value` from untrusted input could overflow the stack).

## 0.212.0 (Spieltisch) — iPhone controller set up at funstation

### Added
- Spieltisch's TV settings have a row *iPhone-Controller* on funstation. It opens a four-step guide for a household iPhone or iPad plugged into funstation's USB cable: trust the computer, the controller app installs, switch on Developer Mode, trust the developer. The first two steps tick off by themselves, the third when funstation can read it; under the steps every device funstation knows is listed with its days left and "einstecken" when it runs short.
- A service on the funstation host (`scripts/funstation/iphone`, installed by `install-funstation-iphone.sh` and `setup-funstation.sh`) installs on a phone it has never seen only while the guide is open, so a phone plugged in to charge is left alone. It re-signs a known device on every plug-in, which restarts its 7 days, but never while a game night runs. A locked phone is reported as locked; "Apple-ID abgemeldet" comes only from the Apple ID check itself. It talks to Spieltisch through a broadcast only root may send and a heartbeat file in Spieltisch's data folder; no port opens.
- Step 4 ticks by itself: funstation sees Spieltisch running on the phone, which iOS allows only once the developer is trusted. Step 1 names the funstation's USB-A port (its USB-C port gives no data); a new phone's first install, which Apple refuses once while it registers the phone, tries again after 10 s; setup installs `zip`, which xtool needs.
- A phone funstation has never installed on, plugged into its cable, makes the lobby ask „Neues iPhone erkannt – Spieltisch installieren?“. OK opens the guide; Zurück leaves the phone alone until it is unplugged. A phone that is only charging is never touched without that OK. Lobby only, never over a running game.
- The lobby shows one line when a device has a day or less left, is expired, keeps failing, or the Apple ID on funstation is signed out.
- `scripts/release-spieltisch.sh` copies the iOS controller app to both funstations (`scripts/funstation/push-ios-controller.sh`); `setup-funstation.sh` installs usbmuxd, libimobiledevice and xtool 1.24.0 (checksum-pinned). The Apple ID session is copied from the dev box to each machine rather than signed in afresh, so every machine signs with the same certificate.

## 0.211.0 (media) — clear voices

### Added
- The player's Audio menu has three sound choices, *Original*, *Clear voices* and *Night*, on TVs, phones and tablets, remembered per device. TVs start on *Clear voices*, phones and tablets on *Original*. The cast remote does not offer them: the device that plays the sound decides. The menu stays open after a sound choice, so the difference can be heard.
- *Clear voices* folds 5.1 and 7.1 into stereo voice first (the centre channel at full level, 3 dB above Android's standard mix; the surrounds 3 dB under it; the LFE left out) and evens out loud and quiet with a compressor (−24 dBFS, 2:1) and a limiter at −1 dBFS. *Night* compresses harder (−32 dBFS, 4:1). Mono and stereo films get the compressor only; tracks with 3, 4, 5 or 7 channels pass through unchanged. *Original* is today's sound, untouched by the new processing.
- Switching between *Clear voices* and *Night* ramps over 50 ms with no gap. On TVs the mix goes out in the front pair of the film's own six or eight channels, the rest silent, so switching from or to *Original* has no gap either (measured with 5.1 on funstation 1: Android passes the front pair unchanged). Phones restart the audio track for a moment.
- While *Clear voices* or *Night* is on, Dolby (AC-3, E-AC-3) with 1, 2, 5.1 or 7.1 channels is decoded by the app's FFmpeg decoder: the Skyworth box sends the voice-lifted mix instead of passing Dolby to a soundbar, and a TV chip that would hand over Dolby already mixed to stereo is bypassed. *Original* keeps Dolby passthrough. Not yet checked on the Skyworth box.

## 0.208.2 (Spieltisch) — game-night assets on the home server

### Changed
- The game-night avatars and posters (about 5 GB of `.glb` and images) live on the home server instead of only in one checkout's git index. `scripts/sync-game-assets.sh pull` fills a checkout or release worktree, `push` sends new or changed assets back; neither side ever deletes. The binaries are git-ignored; the avatar tools beside them are not.

## 0.207.1 (media) and 0.208.1 (Spieltisch) — security updates

### Fixed
- Ten RustSec advisories closed by updating rustls (to 0.23.47; 0.23.48 deprecates the `ring` provider the core chooses), rustls-webpki, webpki-roots, webpki-root-certs, tokio, url, rustix, ctutils, and rusqlite 0.41 for its patched SQLite. The workspace now declares Rust 1.89, which rusqlite 0.41 needs.

### Changed
- `scripts/check.sh` runs `cargo audit` first, so the push gate fails on a new advisory (skipped when cargo-audit is not installed).
- The one-off upload scripts for single shows (`scripts/upload_*.py`) are gone; git history keeps them.

## 0.208.0 — Nachtwache and Spielwiese on the shelf

### Added
- Nachtwache (2–6 players, not for kids): a gatekeeper on the TV hurries the players round a haunted board to gather all six keys before his clock runs out. Two editions, Spuknacht (12+) and Blutnacht (18+), each with its own Blender-made board, 17 character and host portraits and 200 card pictures; the TV shows the board, the host and the dice, each phone holds its key rack and Time cards. Lobby tempo and length scale its clocks and rounds. Not yet play-tested live.
- Spielwiese: four minigames with the phone as a motion controller — Wiesenlauf (run), Krähenschreck (aim), Hufeisen (throw) and Seifenkiste (steer a cart) — with points per place. It waits until every seated phone is an app phone with a gyroscope; the Android and iOS controller apps send motion, lock the screen and rumble on hits.

### Not on the shelf yet
- Feldzug's rules engine, its map on the original's network and a bot balance simulator; Grundstück's board and card asset tools; Lebensweg's rules follow the 2021 edition, with the Lebensberg board made in Blender and a card picture generator.

## 0.207.0 — the funstation looks after itself

### Added
- `funstation-doctor`, a helper on each funstation (a user service, installed by `scripts/setup-funstation.sh`), checks every 30 seconds whether Android's sound is stuck (WayDroid's audio deadlock) and restarts Android's session when all three signs show on two checks in a row (the mixer blocked in a write, its last write over 30 seconds old, no Waydroid stream in PipeWire), at most once per 10 minutes, and stops after 3 restarts that did not help and says the box needs you.
- It nurses Wi-Fi back by reconnecting, switching the radio off and on, and reloading the driver (at most every 30 minutes), backing off 1, 2, 5 and 10 minutes and then every 30 minutes without ever giving up; it skips a box on a cable and says when the router is not answering.
- A sound test plays a tone while the helper measures each step (Android's mixer, the PipeWire stream, the HDMI output level), names the failing step, fixes what it can (a fresh HDMI audio signal for the TV, a restart only when the stuck signature shows) and asks whether the tone was heard, retrying once with a fresh signal.
- TV Settings has a Troubleshooting section with the three checks and their fix buttons, what the box fixed on its own, and the sound test; it appears only on boxes whose helper reports, and says when a box has stopped reporting.

## 0.206.0 — insider questions about the series and films in the library

### Added
- 979 questions about what happens inside 153 series and films the library holds, the household's most-watched first: the Arconia in „Only Murders in the Building“, the Dragonfly Inn in „Gilmore Girls“, Al Bundy's four touchdowns for Polk High, Worf's warrior's drink (Pflaumensaft), Moe's, Central Perk, Pumuckl, the Feuersteins, Harry Potter, Herr der Ringe, Zurück in die Zukunft and more. Names follow the German dub where it differs (Galaxius vom Saxilus, Nikki-Graus, Specki, „Tee, Earl Grey, heiß“). No question gives away a death, a killer, a secret identity or an ending. Each has a source whose page names the answer (Wikipedia or the show's fan wiki, read through the wiki's API) and the origin „Insider: <Titel>“, so the editor's search lists one show's questions. Star Trek and Star Wars ones go to *Sternenstaub*, the rest to *Film & Fernsehen*. The general pack now holds 2,470 questions.

## 0.205.0 — pictures for general questions

### Added
- A general question can show a picture on the TV, as film stills already do: `image` names a file in `client/public/fragen/`, which the app embeds, and `image_source` records where it comes from (the pack test checks both). 29 questions have one, all from the lead image of their Wikipedia article (freely licensed, about 90 KB each as WebP): paintings (Mona Lisa, Das Abendmahl, Der Schrei, Sternennacht, Das Mädchen mit dem Perlenohrring, Monet's water lilies), buildings and places (Taj Mahal, Kolosseum, Neuschwanstein, Machu Picchu, Fallingwater, the Sydney opera house), animals and planets. A picture shows what the question names, never the answer, so the Zugspitze, the Chinese Wall or a wombat get none; works still under copyright (Dalí, Picasso, Warhol) are left out.
- The question editor shows a question's picture with its file name and source, can set one, and filters *Mit Bild*.

### Changed
- The translated questions' origin (the list they came from) moved from the editorial note into its own field `origin` (*Herkunft* in the editor), so notes stay for real remarks; the editor's search finds a list by its name, e.g. „today.com“.

## 0.204.0 — 917 more general questions from six trivia lists

### Added
- 917 general questions translated from six English trivia lists (opinionstage 304, today.com 272, thoughtcatalog 170, pastquestionsandanswers 76, kraftylab 74, english-culture 21), each fact-checked, with a source whose page was fetched and found to back the answer, and a note naming its list (the editor's *Mit Notiz* filter finds them). The general pack now holds 1,491 questions.
- Corrected on the way, among others: Beethoven was born in Bonn, not Berlin; the smallest unit of memory is the bit, not the kilobyte; the Air Jordan went on sale in 1985; Churchill Downs is in Louisville; Coca-Cola never owned 7 Up; the first landing on the Moon's far side was China's Chang'e 4 in 2019; Connery made six official Bond films; Venus is not the only planet that turns backwards; Old Faithful erupts every 44 to 120 minutes, not every 90. Claims true only with a qualifier carry it (hot desert, above sea level, first powered, by the RIAA, US short ton), and what would go stale is asked as a fixed fact (the 828 m Burj Khalifa, Hamilton breaking Schumacher's record in 2020).
- Left out: what the pack already asked (about 420, most of them the first list again, which three of the six pages copy) and 56 facts asked by two of the new lists, English-only wordplay and animal-group words, myths (giraffes without vocal cords, babies without kneecaps, rain of diamonds), disputed or unsourced claims, figures that go stale, and anything not for a family night.

## 0.203.0 — guess the film from its cast

### Added
- A film question that names three billed actors and asks for the title: *In welchem Film spielen A, B und C mit?* (or *welcher Serie*), with three other titles of the same kind as wrong options. A title sharing any of the three actors is never offered, so a sequel or spin-off cannot be a second right answer. Titles with fewer than three actors get none. It joins still, year, director and cast in the Buzzer-Quiz, Kopfnuss and Dreifelder; its history key is `ensemble:` + the title key.

## 0.202.0 — 136 Trivial Pursuit questions, translated and fact-checked

### Added
- 136 general questions translated from a Trivial Pursuit list (teambuilding.com), each with three wrong answers, a source whose page was fetched and found to name the answer, and the note „Trivial Pursuit (teambuilding.com), übersetzt und geprüft“ (the editor's *Mit Notiz* filter finds them).
- Corrected on the way: the first presidential residence was in New York, not Philadelphia; 1903 was the first *powered* flight, not the first flight; ohms measure resistance, not current; Elisabeth II. is no longer „the current queen“; Charlemagne as „first Holy Roman Emperor“ is disputed (Otto I.), so the question asks who was crowned in 800; the panda left the endangered list only at the IUCN; Kariba is the largest reservoir by volume, not by area; Roger Moore leads in *official* Bond films; misspelled names (Leonardo, Frida Kahlo, Michelangelo, Frank Lloyd Wright, Dorothea Lange, Frasier).
- Left out: duplicates of questions the pack already asked (Lautmalerei, Monet's water lilies, Karl der Große, Fe, Newton, Russia's time zones, Australia, the marathon, boiling water, van Gogh, same-sex marriage in Matratzensport), and what could not be verified or is disputed: Brazil/Colombia's independence, checkers before chess, the basketball's 35,000 dots, Copernicus versus Tycho Brahe, competitive tickling, Cuba as „sugar bowl of the world“, the first MCU film without Stan Lee, and „the only country beginning with O“ (only true in English).

## 0.201.0 — the Kopfnuss facts become quiz questions, and „Klappe zu, Affe tot“

### Added
- 54 general questions made from the fun facts Kopfnuss used to show on the summit, each with three wrong answers and a source checked to exist: Russia's eleven time zones, the octopus's blue blood, Kleopatra nearer the Moon landing than the pyramids, the first SMS, the first „Tatort“, Chewbacca's voice and more. They are asked like any general question (Buzzer-Quiz, Kopfnuss, Dreifelder). Left out: seven facts the pack already asked, the marathon's length (asked too), Berlin's bridges (no answer set is safely wrong), the ball's net time in football (no source found) and the longest word in the Duden (the fact was wrong: the Duden's own page puts it at 44 letters).
- Spruchreif: „Klappe zu, Affe tot“ (German, tier 1).

## 0.200.0 — Kopfnuss ends on the summit without a fun fact

### Removed
- The fun fact under „Wusstest du schon?“ when someone reaches the summit in Kopfnuss, and its pack `questions/fakten.json` with it (also gone from the question editor). The TV and the phones still show who reached the summit, now for 6 seconds instead of 12, then the ceremony. The protocol's `fact` stage keeps its name (the TV arena's camera for the moment carries it) and loses its `text`.

## 0.199.1 — the question editor says what a Kopfnuss fact is

### Fixed
- The question editor called each Kopfnuss fact a *Frage*, though it is a statement with no answer. The Fakten pack now names the field *Fakt* and says above the list where the sentence appears: under „Wusstest du schon?“ when someone reaches the summit in Kopfnuss. A pack in `packs.mjs` can rename fields (`labels`) and explain itself (`about`).

## 0.199.0 — a new night does not repeat what earlier nights asked

### Changed
- The host replays `question-history.jsonl` when it starts, so every pack picks up its cycle where the last night left it: Buzzer-Quiz, Kopfnuss, Letztes Wort, Spruchreif, Grenzfall, Poster-Raten and Dreifelder ask nothing an earlier night asked until that pack has run out, then start over as before. A pack starting over now appends the keys it forgets as `cleared` lines; the question editor ignores them. Preisfrage's articles still start fresh each run.

## 0.198.0 — a question editor, and the host remembers what it asked

Spieltisch 0.198.0; the media app stays at 0.197.2.

**Added**

- **Question editor** (`crates/mediagram-game/tools/question-editor`, `bun …/serve.mjs`, localhost only). Browse the six text packs (Allgemein, Matratzensport, Letztes Wort, Spruchreif, Fakten, Sag's doch einfach), search, filter by category, edit, add and delete entries, tick *geprüft* or leave a *Notiz*, then save; each file keeps its own layout, so a save changes only the edited lines. A save refuses when the file changed on disk since the page loaded it, and is written to a temporary file and renamed over the pack. The server answers only requests addressed to localhost, so another web page cannot write the packs. A pack whose file is missing is left out. *Prüfen* runs the packs' tests (`general`, `letztes_wort_config`, `spruchreif`). Country outlines stay out (geodata).
- **The host keeps a question history across nights.** Every question a game draws is appended to `question-history.jsonl` beside the game log and served at `GET /question-history`; the editor shows per question how often and when it was last used, and filters *Nie verwendet* / *Schon verwendet*. It counts draws, not questions shown (a Kopfnuss finale deck counts whole), and a question drawn twice in one night after its pack started over counts once. The history starts with this release; nothing earlier was recorded. Which questions a night picks is unchanged.

**Changed**

- `fakten.json` has the blank line before *Sternenstaub* its other groups have, so the editor writes it back unchanged.

## 0.197.2 — Audiobooks on the web player's Latest page

Media app 0.197.2; Spieltisch stays at 0.197.0.

**Fixed**

- **The web player's Latest page lists audiobooks.** It showed films, series, documentaries and courses but no books, so a new audiobook only turned up on the Audiobooks page. Latest now ends with an Audiobooks part, newest first, with its own entry in the jump line; a book plays from its cover, as on its department page. The tablet's and the TV's Latest pages still have no books.

## 0.197.1 — Dolby Digital Plus films have sound on the funstation

Media app 0.197.1; Spieltisch stays at 0.197.0.

**Fixed**

- **E-AC-3 (Dolby Digital Plus) films played silently on the funstation.** WayDroid's Android has an AC-3 decoder but none for E-AC-3, and the app's FFmpeg decoders covered only DTS and TrueHD, so the player left the audio track unselected. `scripts/build-android-ffmpeg.sh` now also enables `ac3` and `eac3`; FFmpeg still comes after the device's own decoders, so it only takes formats the device can't decode.
- **A new funstation no longer shows "Home button helper is off".** `scripts/setup-funstation.sh` switches on saTV's Home button accessibility service and grants it `WRITE_SECURE_SETTINGS`.

## 0.197.0 — the funstation's Android TV Home shows mediagram and Spieltisch

Media app and Spieltisch both 0.197.0.

**Added**

- **Home rows for the funstation's saTV launcher.** Our saTV build (private repo `daBOB/satv-funstation`, from saTV 1.0.5, GPL-3) shows mediagram's Continue (a card resumes the title) and My List (a card opens it) for whoever is watching, and Spieltisch's games (a card opens the lobby with that game picked). The media app serves the rows through a read-only provider (`com.mediagram.android.home`), Spieltisch its games and posters (`com.mediagram.spieltisch.games`); both are guarded by a signature permission, so only an app signed with the mediagram key can read them. A kid's rows come from the same filter as their library.
- **Who's watching on Home is mediagram's person.** saTV's profile button opens mediagram's picker and returns to Home after the choice; other apps' watch history is kept per mediagram person.
- **The lobby takes a game from its address** (`?game=`), picked once when the page loads.
- **Power-on lands in Android TV.** The setup script brings Android to the front once it has booted, so Bigscreen shows only while Android starts.

**Changed**

- **The setup script installs our saTV from a copy the dev machine puts on the funstation** (`~/.local/share/funstation/satv.apk`) whenever it differs from the one installed last, carries over the official saTV's settings, and removes the official one only once ours has started. Trakt and saTV's other trackers and its self-update are off in our build.

## 0.196.0 — the funstation says when it is ready

**Added**

- **A chime and a calm voice announce the funstation once Bigscreen is up.** "All systems online. The Fun-Station is ready." plays when the session's autostart runs, as the splash picture gives way to the home screen. The clip (`scripts/funstation/fun-station-ready.ogg`, 4.7 s) is a holographic chime that ducks under ElevenLabs' Daniel voice; the setup script installs it with a Plasma autostart entry that plays it through `pw-play`.

## 0.195.4 — funstation's Bigscreen fixes on Plasma 6.8.3

**Fixed**

- **funstation keeps its Wi-Fi details and Back in dialogs on Plasma Bigscreen 6.8.3.** CachyOS moved to 6.8.3 while the patched build was pinned to 6.8.2, so the setup script kept the stock shell without the two fixes. The build now follows 6.8.3 with Arch's checksum; the patch applies unchanged.

## 0.195.3 — the funstation setup on a fresh machine

**Fixed**

- **The setup script installs ImageMagick itself.** It draws the Android TV tile's logo with it, and a fresh CachyOS has none, so the script stopped there on the second funstation.
- **The setup script installs SmartTube and S0undTV again.** It asked Android whether each was there through `waydroid shell`, which reports success whatever the command found, so it took both as installed and skipped them; the second funstation got neither. It now reads Android's answer instead.
- **A funstation without a Bluetooth stick keeps its Bluetooth.** The script switched off the built-in radio so pairings land on the USB stick; on a machine without one that left no Bluetooth at all, and the remote could not pair. It now does so only when another Bluetooth controller is present.
- **The patched Plasma Bigscreen is no longer rebuilt on every run on a German system.** The script recognised its own build by pacman's "Description" line, which a German pacman calls "Beschreibung"; it now asks pacman in English.

## 0.195.2 — SSH reaches a new funstation

**Fixed**

- **A freshly set-up funstation can be maintained over SSH.** CachyOS ships its firewall dropping every port, SSH's too, so the setup script switched SSH on but the dev machine still timed out on a new install. The script now opens port 22; logins stay key-only, since the account has no password.

## 0.195.1 — HDR films in their own colours on the web

**Fixed**

- **HDR films no longer play in the wrong colours in the web player.** A browser cannot show these films' pictures as they are, so the player converts them as you watch, and that conversion never mapped HDR to the ordinary range a browser shows. HDR10 films came out grey and washed out (432 in the library), and Dolby Vision films without an HDR10 base came out purple and green (37, Captain Marvel among them). The conversion now tone-maps both on the GPU with libplacebo, the chain scene clips already used for Dolby Vision, decoding on the CPU so the Dolby Vision metadata reaches it. A 4K Dolby Vision film converts at about three times real time on the player's machine. Pictures carried across untouched, which the browser shows itself, are unchanged.

## 0.195.0 — the Marvel films in story order

**Added**

- **Collections has a Marvel Cinematic Universe card** on the web, the phone and the TV. It holds every MCU film in the library in story order, after Marvel's own Disney+ timeline (Captain America: The First Avenger, Captain Marvel, Iron Man, …, Thunderbolts*, The Fantastic Four: First Steps, Spider-Man: Brand New Day), not in release order, and its page says so: "In story order". TMDB has no collection for the MCU, only one per hero, so the order is kept by TMDB id in `web/public/lib/catalog/mcu.js`; the Android port's copy is held to it by a test. A film added to the library joins the card on its own when its id is on the list; Avengers: Doomsday is not on it yet.
- A film held in more than one version is on the card once. Avengers: Endgame is its Encore cut, so playing through the collection plays the Encore.
- On the web, every franchise page has "Play all", as a list page does: the films play on in the page's order.

## Spieltisch 0.196.0 — Tiến Lên, the seventeenth game

**Added**

- **Tiến Lên** (Thirteen) is playable on the card table, for two to four players. Everyone is dealt 13 cards; whoever holds the lowest card leads, and that card must be in the first play. A play is a single card, a pair, a triple, four of a kind, a run of three or more ranks, or a run of three or more pairs. The next player lays a higher play of the same kind and length or passes, and a pass locks them out until the table is cleared. Twos are the highest cards and fall only to bombs: four of a kind or three pairs in a row beat one two, four pairs a pair of twos, five pairs three twos. A two on the table calls back everyone who passed and still holds cards enough for a bomb, to bomb it or pass again. Players go out as their hands empty, and the last one holding cards loses. Rules as on pagat.com, with the calls made listed in `plans/261124-0009-tien-len/plan.md`.
- On the TV the play to beat lies side by side across the middle, lowest card on the left, and each of its cards flies in on its own. A play laid when nobody is left to answer it stays on show for two seconds before the table is cleared. The phone sorts the hand lowest first, so pairs and runs sit together, and several cards are picked before "Legen".

**Changed**

- On the phone, where several cards can be picked, a picked card stays in its place in the stack. It used to rise above its right neighbour and hide it.
- The card table keeps its last thirteen card movements for the TV, up from six, so the longest play of Tiến Lên, a run of all thirteen ranks, is animated whole.

**Fixed**

- The TV no longer draws the deck's shadow when no deck lies on the card table, as in Durak once the deck is drawn out.

## 0.194.0 — funstation's Android opens on saTV

**Added**

- **saTV is Android's home screen on funstation.** The setup script installs the newest release of [saTV](https://github.com/kcmaker10/satv), checked against the checksums the release carries, and makes it Android's home, so the Android TV tile opens it. saTV only announces its own updates, so running the script again is what installs a newer one. The LineageOS launcher stays installed underneath.
- **What plays in mediagram on funstation lands on saTV's Continue Watching row.** saTV fills that row from what each player reports through its media session, which mediagram already does for the lock screen; the script gives saTV the notification access Android demands for reading it. A title shows up once it has played for two minutes and leaves at 95 %.

**Fixed**

- **Android on funstation keeps the machine's time zone.** It ran in GMT, so every clock in it was an hour behind in winter.

**Known limits**

- This is funstation only, and on purpose: the row belongs to a launcher, and the TV box and the web player have none of ours to fill.
- saTV 1.0.0 offers an app no way to hand it a list or a link. So the row holds only what played on funstation since saTV arrived, not the Continue list the other devices share, and OK on a card opens mediagram rather than the title.
- saTV looks its artwork up on TMDB by the English or original title, so a title the library holds under its German name keeps the poster mediagram reported.

## 0.193.3 — A damaged list of libraries no longer needs a sign-out

**Fixed**

- **The Android app's stored list of libraries survives a power cut.** The file was replaced without being flushed to storage first, and it is rewritten every time Settings is opened, so a device switched off at the wall soon after could be left with an empty file under that name. Every channel request reads it: nothing played, the catalog stopped refreshing and the app could not update itself ("last update failed: the stored list of libraries is corrupt; starting over clears it"). It is now on storage before it takes the name.
- **A list that is damaged anyway is replaced instead of refused.** Listing the libraries (opening Settings does it) rebuilds the file from Telegram, and the message now says to choose the library again in Settings. Starting over, which signs the device out, is no longer the only way back.

**Known limit**

- A device already in this state cannot fetch this release from the channel: its update check fails on the same file. It needs this build installed by hand, or a start over on the build it has.

## 0.193.2 — The search box keeps its spaces

**Fixed**

- **The web player's search box no longer eats a space.** Pausing for a moment after a word and its space, then typing the next word, ran the two together ("star", a pause, "trek" gave "startrek"): each pause puts the query in the address trimmed, and the page then wrote that trimmed text back over the box. The box is now left as typed while it already says the query, which also keeps the caret in place when a query is edited in the middle.

## 0.193.1 — No wallet dialog on funstation

**Fixed**

- **funstation no longer shows a KDE Wallet password dialog.** The account has no login password, so the wallet could never unlock itself, and a program asking it for a secret left a dialog on the TV that a remote cannot answer. The setup script now switches the wallet off; Wi-Fi keeps working because its key is stored by the system.

## 0.193.0 — Audiobook inbox

**Added**

- **`add-audiobook` takes several files or folders and `--delete-source`**: each MP3 is deleted once every part of it is in the channel. A file whose title is already an uploaded book is kept, since a title alone never proves it is the same recording.

**Fixed**

- **Long audiobook titles show their cover on the web.** The poster route capped a key at 80 characters, so 40 of the 118 books got a 404 for a cover the library held.

## 0.192.0 — Audiobooks

**Added**

- **An Audiobooks department** on the web player and on Android phone, tablet and TV, filled by the new `mediagram add-audiobook <file|folder> [--dry-run] [--no-push]`. The title comes from the MP3's tag, the genre becomes the category (a row per genre; no genre sits under "Other") and the embedded cover becomes the poster, shown whole and never cropped. Re-running reports books already held or still pending; a single file that is not an MP3 is refused.
- **MP3 plays as it is** on every surface: no transcode, no remux. The web shows the cover on the stage and puts title, cover and seek on the lock screen; the Android player draws the plain cover with no framing or deinterlace controls, and cast and together start an audio-only title. Speed, sleep timer and skip buttons are not part of it.
- **New `book` kind** in the spec (`mlib-spec`): standalone, container `mp3`, keyed by its own title. Older readers keep a kind they do not know.
- **Kinderbücher is for kids.** A book whose category is exactly `Kinderbücher` is visible to every kids profile and carries no FSK badge.

**Changed**

- **Books are outside the daily limit.** A book never adds to a profile's day total, always opens at or past the limit, and never shows the "time left" warning. The title total still grows, so Continue and resume work. Day hours and streaks therefore leave listening out.

## 0.191.1 — One S0undTV in funstation's app list

**Fixed** (funstation)

- **Android TV's app list showed S0undTV twice.** The app carries a second entry for Fire TV's launcher beside its Android TV one; the setup script switches that entry off (`pm disable`), which survives the app's updates. The Bigscreen tile was never doubled.

## 0.191.0 — Symfonium on funstation

**Added** (funstation)

- **Symfonium (music from Navidrome)** comes from its Android TV beta repository, which the user chose, with its own Bigscreen tile. It is an F-Droid repository and nothing in the app updates it, so every run of `setup-funstation.sh` installs the repository's newest build when funstation's is older, after checking the APK against the SHA-256 in the repository's index. It runs as the x86_64 build.

## 0.190.2 — Play/pause on funstation's remote reaches Android

**Fixed** (funstation)

- **The remote's ⏯, ⏪ and ⏩ work in Android.** The remote sent the right keys, but Plasma's media controls held Play/Pause, Pause, Stop, Next, Previous, Rewind and Fast Forward as global shortcuts, so KWin swallowed them before Android saw them, and nothing on the host plays for Plasma to send them to. The setup script releases those seven shortcuts over D-Bus (the running shortcut service would write its own copy back over an edited file), so the keys go to the window in front.

## 0.190.1 — S0undTV's newest build on funstation

**Changed** (funstation)

- **funstation installs S0undTV's newest beta** (beta_148 tonight), not the stable 1.5.10 from 2024, at the user's request. The beta targets the current Android, so Play Protect lets it through without the "Install anyway" step. The script picks the highest-numbered `beta_N.apk` of the repository's "beta" release, which keeps only its newest few builds.

## 0.190.0 — S0undTV and funstation's own remote

**Added** (funstation)

- **S0undTV (Twitch for the TV)** comes with its own Bigscreen tile, like SmartTube. The script installs its newest standalone release (a `v` tag: the repository's "latest" is a beta), and it updates itself from then on. Play Protect blocks it as built for an older Android and holds the install until someone picks "More details, Install anyway" on the TV; the script says so and waits.

**Fixed** (funstation)

- **OK and Mute on funstation's remote**, a Fire TV-style one that calls itself "AR". Its OK sends Keypad Enter and its Mute sends F7, so neither did anything; a hwdb rule turns them into Enter and Mute, matched by the remote's name because it reports no vendor or product number. Its other keys (ring, Back, Home, Menu, ⏪ ⏯ ⏩, volume) already arrive as what they are.
- **The rail shows this remote's battery.** The battery service only took a UPower device whose model said "remote"; it now takes "AR" too.

## 0.189.0 — SmartTube on funstation

**Added** (funstation)

- **SmartTube (YouTube for the TV) is part of funstation**, with its own Bigscreen tile that opens it in the full Android window. `setup-funstation.sh` installs the newest stable release from GitHub once, after which it updates itself. It installs as the x86 build: the universal APK has no x86_64 libraries, so Android chose arm64 and ran it under translation. WayDroid's own SmartTube tile is hidden, because it would open the app in one-app-window mode.

## Spieltisch 0.195.2 — Lebensweg's rules play themselves with bots

**Added**

- Lebensweg's board, rules and turn engine live in the game crate (`src/lebensweg/`), and `lebensweg-sim` plays them with bots to compare our board with the original's. Nothing changes for players: Lebensweg has no views and is not on the shelf. The rules still follow the 2000 edition and are to be redone on the 2013 German one, and the fields, cards and event animations are designed before any view (`plans/261114-0030-lebensweg-browser-game/`).

## Spieltisch 0.195.1 — Every 3D avatar in KTX2 UASTC

**Changed**

- The awards ceremony's 22 avatars carry KTX2 UASTC textures instead of WebP (colour 2048, normal 1024), the format every 3D avatar copy now uses: the ceremony, the Kopfnuss arena, Zündstoff 3D and later games. UASTC stays compressed in GPU memory on any GPU, so the same memory holds a sharper map. The ceremony reads them with a KTX2Loader (`/basis/`, as Grand Allee); `make-ceremony-avatars.mjs` writes only UASTC and defaults to Spieltisch's assets folder. The 22 files grow from 40 MB to 82 MB, and the APK with them. Side by side they look the same (`plans/261115-2330-avatars-uastc/reports/avatars-webp-vs-uastc.jpg`).

## Spieltisch 0.195.0 — Kopfnuss plays on 3D stages

**Added**

- Kopfnuss's TV stages are 3D sets behind the game's text, with the players' avatars standing in them and the walnut showmaster floating beside: a hall of four glitter-gold doors for the category vote and the tricks, a quiz studio with a gloss floor, light rings and a marquee arch for question and reveal, a candy pyramid on an island above the clouds for the Gipfelsturm (climbers stand on its ten treads), and a velvet-curtain stage with a gold podium for the fact. The final keeps the shared awards ceremony. Without WebGL the earlier HTML screens show.
- The sets are built and lit in Blender Cycles from Poly Haven scans (marble, walnut veneer, velvet, a studio HDRI, all CC0) and procedural gold, glitter, lacquer and candy, then baked into one picture per set that the TV draws unlit: soft shadows, bounce light, glow and floor reflections at the cost of one texture lookup (`tools/kopfnuss-arena`, `public/kopfnuss/kopfnuss-arena.glb`, 4.5 MB). Small shaders add the moving light on top: chasing ring and marquee lights, spot beams, sparkle on the doors, a halo round the summit star, confetti for the winner (`tv/kopfnuss/arena-fx.ts`). They stand still under reduced motion.
- Not measured on the funstation yet. Plan: `plans/261118-0108-kopfnuss-stage-overhaul/`.

**Changed**

- Kopfnuss sits in the shelf's **Spiele** half, not under **Minispiele**: it is the quiz played as a TV show, seven rounds and the Gipfelsturm (`ui/shelf-games.ts`).

## Spieltisch 0.194.1 — Zündstoff's TV is told the timing instead of guessing it

**Changed**

- The host sends Zündstoff's TV when the bomb leaves the hand, when and how a holder came by it (caught, dropped, or the round's start) and when it went off. The TV no longer keeps copies of the host's throw and pick-up times or works out from them whether a bomb was caught, so retuning those times on the host cannot silently break the animation. A TV joining just after a catch now shows the catcher's leap.
- Zündstoff's TV frees its avatars' decoded textures when the game ends, with the scene clean-up Grand Allee already used, and uploads the avatars' normal maps before play like their colours, so the first frame no longer stalls on them.
- The HUD label helpers moved from Grand Allee to the shared table code, since Zündstoff draws with them too.

## 0.188.1 — Even gaps between Home's rows

**Fixed** (web)

- **A title in a Home poster row takes two lines at most**, as on the tablet. One long title ("The Pendragon Cycle: Rise of the Merlin") stretched Latest series by a line, so the gap above Latest documentaries read twice the one above Latest series.

## 0.188.0 — Documentaries on Latest and Home, and a jump line on Latest

**Added** (web, tablet and phone, TV)

- **Latest has a Documentaries part**, after Series: the newest documentaries, on their own or in a folder, as plates that play, as the Documentaries page's "Recently added" does (a documentary has no page of its own).
- **Latest opens with a line of its parts** — Movies · Series · Documentaries · Tutorials, those it holds — each a pill that jumps to its part: on the web and the tablet the page scrolls to the heading; on the TV the remote lands on the part's first plate.
- **Home has a Latest documentaries row**, between Latest series and Latest courses, with its count and See all.
- The shared library-pages fixture holds the row, so the web and Android are checked against the same newest-first order.

## 0.187.1 — New titles get their posters on a device that slept through them

**Fixed** (Android)

- **A device catches up on the artwork of an index it installed bare.** Funstation showed no posters for the 125 titles added on 2026-11-18: the three indexes published that day arrived while its app was not listening, and opening it installed the newest one without fetching. Funstation also ran 0.180.4, a hand-installed build from before the fix that fetches when an opening installs a newer index, and that fix alone would not have caught up an index already installed. The app now remembers which index it last finished fetching artwork for; a start that reaches the channel and finds the installed index not yet fetched for fetches it once, quietly. A start that cannot reach the channel does not try, and a fetch that could not run leaves the index for the next start.

## 0.187.0 — Season posters on every show page

**Changed** (web, tablet and phone)

- **A show's seasons are a row of season posters**, as the television has had since the user chose season cards: the web's season select and the tablet's season drop-down are gone. Each card is the season's own cover where the library holds one (22,660 of 22,931 episodes do), else the show's poster with the season's number over it; the watched share is the poster's rule, and under it the season, its episode count and how many are watched. The season showing has a rule under it, as the showing tab does; a press shows that season's episodes below, through the URL on the web as before. On the tablet the row opens on the season showing.

## 0.186.0 — Continue and My List as a list on the tablet

**Added** (tablet and phone)

- **Continue and My List offer List · Grid**, as the web's did in 0.185.0 and the tablet's Movies page already did: one choice per device, the same one Movies reads. List draws a row per title with its show, episode, year and runtime, the resume time under them, and *Mark finished* on Continue's rows. Grid is still the tablet's default.

## 0.185.0 — Continue and My List as posters

**Added** (web)

- **Continue and My List offer List · Grid**, beside their count, as Movies does. One choice per device, shared by all three pages. Grid draws the posters six to a row, as the tablet draws these two pages, with the progress bar, the resume time and *Mark finished* under each poster on Continue. List stays the default.

## 0.184.0 — Ambient on the web

**Added** (web)

- **Ambient in Settings → Appearance → Artwork**, as on the tablet: rounded cards, and four soft blobs drifting slowly behind the page like a lava lamp's, merging as they pass, faint. The glow takes a poster's strongest colour (its most vivid family of hue, from a few dozen pixels, lifted so dark posters still glow; a black-and-white poster glows grey), by the same pick the Android app makes. A title's or a show's page glows in its own picture's colour; Home and the shelves glow in the colour of the row scrolled to (its first poster on screen, about a third of the way down the window), easing to the next as you scroll. The glow never shows over a page's backdrop art and fades back in over 96px around it. With reduced motion the glow stays still. Drawn as one fixed layer of CSS, so it never redraws the page.

## 0.183.2 — A tidy Profiles page and a centred countdown

**Changed** (web)

- **Settings → Profiles reads as one list.** You is now a row like the people under Manage profiles — the initial, the name, who they are (Owner · Admin, or Kid · FSK 6), Switch profile at its end — with Subtitles on a row of the same columns. A household's name sits over its *Admin X · N profiles* line, its ⋯ at the end of both. *As X* under Manage profiles shows only when the one managing is not the one watching. The System and playback status link is gone from the page: the rail's System link goes to the same place.
- **The loading countdown stands in the middle of the screen**, its words under it, instead of low on the left of an empty page.

## 0.183.1 — Settings opens before the profiles are read

**Fixed**

- The web Profiles tab no longer breaks Settings when no owner has been read yet and the chosen profile has no id: the two missing ids no longer count as "the owner is managing". 0.183.0's Android release (channel message 51879) is unchanged.

## 0.183.0 — Who's managing? and the calm Profiles page on the tablet and the TV

**Added**

- The Android tablet/phone and TV Profiles pages match the web's: picker → Manage profiles asks *Who's managing?* with the picker's own avatar tiles (the owner first, labelled Owner, asking the owner's PIN; an Owner tile at the end on a device showing another household). The owner's view lists every household with its actions (⋯ on the tablet, the household line's OK on the TV), one row per person that opens that person's controls, one *Add someone* per household (Grown-up or Kid, *Belongs to* only with more than one grown-up), *Create a household*, and *This device* as one line. Anyone else managing gets the same rows for what they may manage.
- On the TV, Back from the owner view returns to the tiles with the chosen tile focused; after an add or a PIN the remote returns to the row it came from. A refused add keeps what was typed on every surface.
- Which rows a manager sees and what each opens is decided once, in the shared Android state, for both the tablet and the TV.

**Removed**

- The households-only Owner button and its panel, the *Everyone here* list and the *Who are you?* pills on Android, as on the web.

Not released to devices yet: Android reaches the tablet and the TV with the next release.

## 0.182.1 — The calm Profiles page closes its forms and menus the way keys expect

**Fixed**

- The Grown-up / Kid choice in *Add someone* shows one selection: keyboard focus rings the whole choice and follows the option picked.
- Rename, Change admin and Move a grown-up here, opened from a household's ⋯, have a Cancel and close on Escape, back to that ⋯. The ⋯ list closes when Tab leaves it.
- Each *Add someone* is announced with its household ("Add someone to Home"). After Reset PIN or Change your PIN focus returns to that person's row; after a household is deleted, to the next household or *Create a household*.

## 0.182.0 — The owner manages every household from one calm page

**Added**

- The owner can add a grown-up straight into any household and a kid for any grown-up. `POST /api/profiles` takes an optional `household` (grown-up) or `parentId` (kid); a household with no admin makes the new grown-up its admin. The rule is the same in the web server, the Rust core and Android, held to `profile-rules.json`; clients that send neither field behave as before.
- Watching as the owner, Settings → Profiles shows every household on one page: its name, *Admin X · N profiles* and a ⋯ menu with the actions the rule allows (Rename, Change admin, Move a grown-up here, Use on this device, Delete); one row per person (name, role line) that opens that person's controls on a tap; one *Add someone* per household (Grown-up or Kid, *Belongs to* only with more than one grown-up, defaulting to the admin); *Create a household*; *This device* as one line. The owner's PIN is asked once, at the first change, and dropped when the page is left or on a wrong PIN.
- Picker → Manage profiles asks *Who's managing?* with the same avatar tiles as *Who's watching?*: the owner first and labelled Owner, an Owner tile at the end on a device showing another household. The Everyone here list, the Who are you? pills and the separate Owner button are gone. A grown-up who is not the owner sees the same tiles in Settings, with This device below them, and then the same calm rows for what they may manage.
- Android (tablet/phone and TV) has the owner view and add-anywhere in its first, denser form; Who's managing? and the calm rows follow there. Not released to devices.

Spec `docs/superpowers/specs/2026-11-16-owner-profiles-view-design.md` and `2026-11-17-who-is-managing-and-calm-owner-view-design.md`, plan `plans/261116-2016-owner-profiles-view/`.

## Spieltisch 0.194.0 — Zündstoff is a bomb thrown round a circle in 3D

**Changed**

- Zündstoff asks no questions any more. The TV shows the players' avatars standing in a circle round a felt table, seen from high above; whoever holds the bomb taps a name on the phone to throw it, and it flies about a second. The target's phone shows one key, "Fangen!": a tap as the bomb lands catches it, a tap too early fumbles it, no tap misses. A caught bomb can be thrown on a moment later, so a second tap on Fangen! throws nothing; a missed one drops at the target's feet and can be thrown on two seconds later, once it is picked up. Throwing straight back is allowed.
- The fuse is hidden (18–40 s, stretched by Tempo); nothing on the TV or the phones hints at it. Whoever holds the bomb when it goes off loses one of three lives (Dauer: 2, 3 or 5); a bomb still in the throwing hand hits the thrower, one in the air its target; the last one with lives left wins, and the victim starts the next round. The house throws for an away holder; an away target never catches.
- With no questions left, kids play Zündstoff like everyone else.
- The TV's avatar copies carry five more clips (throw, leaping catch, catch and fall, bend-over pick-up, the fall at the blast), rigged and animated on Meshy for all 22 avatars; the copies grow from 41 to 43 MB. Zündstoff's TV is built for the funstation. Spec `docs/superpowers/specs/2026-11-15-zuendstoff-3d-design.md`, plan `plans/261115-2340-zuendstoff-3d/`.

## 0.181.0 — A film held more than once is one entry

**Added**

- A film uploaded twice, at another quality or in another cut, is one card with a "2 versions" badge, on the web player, the phone and tablet, and the TV. Its page lists each copy (`Standard · 4K HDR · 3h 5m · 13 GB`, with codecs and audio languages) with its own Play, in place of the one Play button. Copies are grouped by their TMDB id when the catalogue is read; the index, the watch state and the sync record are unchanged.
- A card that plays straight away (Continue, My List, a list, search) asks which copy to play: a dialog on the web, a bottom sheet on the phone. Escape, Back or Cancel plays nothing. A Join, a scene and the hand-over to the next title on a list play their copy without asking.
- A position carries between copies of one cut (stop the 1080p copy, resume in 4K) but never into another cut. A film counts as watched when any copy is; Continue lists it once.
- The uploader guesses a film's cut from its file name (Director's Cut, Extended, Uncut, Final Cut, Remastered; only the tags after the year) and asks to confirm it at a terminal. When the film is already held it says which copies are, and it refuses an exact duplicate (same quality, HDR, cut and audio languages) unless someone at the terminal says yes.

## Spieltisch 0.193.7 — The final screen counts the players who played

**Changed**

- "Platz 2 von 4" on the phone's final screen counts the players who were in the game when it ended, a player whose phone had gone away included. Someone who joined only to wait for the next game is no longer counted: in Dreifelder and Zündstoff a player who joined during the game no longer raises the number, and in every game someone who joins after the end no longer raises it for everyone else.
- Whoever joins after a game has ended sees "… läuft – Du spielst in der nächsten Runde mit." instead of a last place of their own, and the award ceremony on the TV no longer lists them. Flüchtig's ceremony lists the fugitive and the hunters only, not players who joined during the chase.
- Joining a running Dreifelder or Zündstoff now says what every other game says, "Du spielst in der nächsten Runde mit.": Dreifelder said "Beim nächsten Spiel bist du dabei.", and Zündstoff showed the newcomer as already out of the game.

## Spieltisch 0.193.0 — Letztes Wort, the last right answer keeps the stick

**Added**

- Letztes Wort, a minigame for three to eight. Each round is one question with five to ten right answers ("Nenne einen Planeten unseres Sonnensystems") and a hidden clock of 15–35 s. Players buzz on the phone (a buzzer sound on the phone and the TV) and say their answer out loud; the round's host, a different player each round in seat order, judges it on a desk that lists the answers: a right one takes the winning stick, a wrong one (or one already given) is out for the round, "Auch richtig" accepts an answer the list lacks. Whoever holds the stick when the time runs out wins the round; it ends early when nobody else could take the stick. The TV never shows an answer or a clock. 68 bundled questions; Tempo stretches the hidden clock, Dauer gives one, two or three laps round the table; a host who leaves hands the round to the next player with a new question. Spec `docs/superpowers/specs/2026-11-15-letztes-wort-design.md`, plan `plans/261115-1559-letztes-wort/`.
## Spieltisch 0.192.6 — Kids mode asks no general questions

**Fixed**

- Kids mode no longer asks questions from the general pack, which nobody has checked for children. Zündstoff and the Buzzer-Quiz with general questions now say "… gibt es nicht im Kindermodus." in the lobby, as Kopfnuss and Dreifelder already did. A mixed or film quiz in kids mode asks only about kid-safe films and series, instead of filling half the night (or a small library's shortfall) with general questions; when the library has too few for the chosen length (Kurz 4, Normal 8, Lang 12), the lobby says "Nicht genug Kinderfilme für ein Quiz dieser Dauer." instead of starting. Grown-ups' evenings are unchanged.

## Spieltisch 0.192.5 — Shelf art for the games still to come

**Changed**

- New posters and backdrops for 13 of the 18 "Coming soon" games, made the same way as 0.192.4's: each starts from its blurb, the title in the scene. Neunmalklug a late-night radio host smirking at a caller's answer (the studio's lit sign), Wissensreise a balloon over six landscapes with five of six stones (the balloon), Grundstück the piglet parachuting onto the bear's roof while he holds out a paw for rent (a plot sign), Spielwiese a meadow of minigames from above (mown into the grass), Wortwerk a letterpress shop (printed), Neuland the first landing on an empty island (written in the sand), Feldzug chestnut armies on a chalk map (chalk), Gassenwechsel a row of houses slid aside on rails (a street-name sign), Pleitier the piglet dancing with empty pockets at a wishing fountain (coins under water), Radau a Sunday-noon racket out of one window and a neighbour's broom (comic sound letters), Sprechstunde a school corridor of embarrassed life-stage photos (a brass door plate), Nachtwache keys collected under the eye of a guardian in the TV (a grandfather clock), Herz the raccoon holding every heart up to the moon (a paper lantern). Tiến Lên, Euchre, Pikett, Schafkopf and Klabberjass keep their art until the next credits (user's choice).

## Spieltisch 0.192.4 — Each game's shelf art starts from its own rules

**Changed**

- New posters and backdrops for the 14 playable games and Lebensweg (BudgetPixel gpt-image-2.6). The old set was one picture repeated, the cast crowded into a warm living room under the same cream banner title; each new one starts from something its game does, and its title sits in the scene: Buzzer-Quiz a home cinema where the fox's phone buzzes first (the film's title card), Poster-Raten the dark knight locked out on the kerb beside a blocky poster (an advertising column), Grenzfall country-shaped cookies with Chile too long for the tray (icing), Zündstoff a bomb nobody can escape at the top of a Ferris wheel (bulbs), Kopfnuss a dawn rope team with pranked phones (the summit banner), Dreifelder three ice floes and one tipping (ice letters), Preisfrage a doorstep buried in odd parcels (packing tape), Kritzelei a giraffe drawn in light (light), Heimlauf a frog flung back to his front door (road paint), Grand Allee a guest choosing an entrance on a rainy boulevard (a canopy), Flüchtig the fugitive seen in one ferry lamp (the hull), Mau-Mau a train compartment pointing at the ghost who forgot "Mau" (the reservation sign), Schwimmen the knock in a beer garden, coins as lives and a swim ring for the last (carved in the table), Durak a defender behind a wall of cards (the card box), Lebensweg a tilt-shift Lebensberg (a town sign). The 18 planned games keep their art for now. Plan: `plans/261115-1448-shelf-art-renewal/`.

## 0.180.7 — A new Fun-Station picture from power-on

**Changed**

- The Fun-Station picture (boot screen, login splash, Android's boot animation) is the cast backstage getting a film night and a game night ready, the name painted on the brick wall with "by KipOlsenXyphon" under it; before, a glowing gamepad over a planet. 2880×1620, so the 4K boot animation no longer scales up a 2048 picture.
- The TV tile's logo is its own file, `scripts/funstation/fun-station-logo.png`, the picture's lettering on transparency, instead of a crop of the picture keyed on its dark sky, which the new picture does not have.

**Fixed**

- `setup-funstation.sh` rebuilds the initramfs when the picture changes, not only when the theme's name does; a new picture would otherwise never reach the boot screen.

## Spieltisch 0.192.2 — The cast at the table is the app's icon

**Changed**

- Spieltisch's icon and TV launcher tile are three of the cast, the cat, the panda and the piglet, at the green felt table with their phones, in the shelf posters' 3D look (BudgetPixel gpt-image-2.6; the user's pick from three options, the others the die and phones round a table). The tile carries the name on the table felt in the TV page's Bricolage Grotesque; before, it was the die alone, and on the launcher the two apps told apart only by colour.
- The phone controller apps (Android and iOS) carry the same picture, as they carried the same die. Android's adaptive icon has no monochrome layer any more: a themed icon would flatten the picture into one blot.
- Both are PNG now (`drawable-xxxhdpi`, the banner `drawable-xhdpi`, iOS `Resources/AppIcon.png`); the die's vectors are gone.

## 0.180.4 — The film leader is the app's icon

**Changed**

- The media app's icon and TV launcher tile are the film leader the web player shows while a film loads, rings, crosshair, coral sweep and the 3, on the player's dark paper; the tile adds the player's wordmark, *mediagram* in Fraunces 600 (as outlines). Before, a white ring with no name. The user's pick from three options, the others a film strip cut into the parts a film is stored in, and the letter m.

## Spieltisch 0.192.1 — Spruchreif's shelf art shows a round of the game

**Changed**

- New poster and backdrop for *Spruchreif* (BudgetPixel gpt-image-2.6). The first pair could have belonged to any proverb game; this one stages a question from the game's own file. "Wer im Glashaus sitzt" / "People who live in glass houses" is in both languages with the same wrong ending, so an allotment greenhouse at dusk shows both answers at once: inside, the bodybuilder pulls a much too small curtain (the wrong ending, "Vorhänge" / "close the curtains"), outside the raccoon holds a pebble (the real one). The title is wiped into the fogged glass. The backdrop is the same garden wide, the greenhouse top right above the poster row.

## Spieltisch 0.192.0 — Spruchreif, finish the proverb

**Added**

- A new minigame, *Spruchreif*: the TV shows the start of a proverb ("Wer anderen eine Grube gräbt, …", "Don't put all your eggs …"), the phones four endings, the real one and three that sound right and are not. It is the Buzzer-Quiz with bundled questions, like Grenzfall: faster right answers score more, the reveal and podium are the quiz's.
- German and English proverbs by turns in every game, either language may open; the label shows 🇩🇪 Sprichwort or 🇬🇧 Proverb (user's decision: mixed, no lobby language setting).
- 246 proverbs in `questions/sprichwoerter.json`, 139 German and 107 English, each with three handwritten wrong endings, in three tiers: well-known first, rare or old ones last (10 rounds; Kurz 5, Lang 15). A night repeats none until a language's tier runs out.
- Shelf entry, poster and backdrop (BudgetPixel gpt-image-2.6: the granny telling a saying that trails off, the fox, panda and piglet finishing it on their phones, proverb sight gags and German and British bunting).

## Spieltisch 0.191.0 — Dauer: how much of a game is played

**Added**

- A lobby setting *Dauer* with Kurz, Normal and Lang, beside Tempo: Kurz halves how much of a game is played, Lang adds half again, both rounded up. Buzzer-Quiz 4 / 8 / 12 questions, Poster-Raten 5 / 10 / 15 posters, Grenzfall 5 / 10 / 15 outlines (still easy first, hard last), Kopfnuss 4 / 7 / 11 rounds before the climb (each still three questions), Dreifelder a cap of 6 / 12 / 18 questions, Preisfrage 3 / 6 / 9 articles, Zündstoff 2 / 3 / 5 lives, Kritzelei once / as now / once more round the table (a small table draws three times on Lang), Grand Allee's round limit and its bounds.
- The leader's phone shows it under Tempo for these games, and the TV's line names it ("1–8 Spieler · Fragen: Gemischt · Tempo: Normal · Dauer: Lang"). Like Tempo it belongs to the room, starts each night on Normal and is left alone by the TV's game pick.
- The catalogue marks which games have a length (`GameEntry.sized`). Heimlauf, Flüchtig, Mau-Mau, Schwimmen and Durak are played to their end and show none.

**Changed**

- Each setting row on the leader's phone is named above its buttons (Fragen, Tempo, Dauer), since Tempo and Dauer both have a Normal.
- The Buzzer-Quiz's description on the shelf no longer says "Acht Runden", which a Kurz or Lang game would contradict.

## Spieltisch 0.190.0 — Kids mode is the one content switch

**Changed**

- The Matratzensport switch is gone from the phone, and the setting from the box (user's decision): "Nur für Kinder" is the one content switch now. Without it, Quiz, Kopfnuss and Dreifelder also ask the adult questions about sexuality; with it, never. A grown-ups' evening no longer has to switch them on, and the TV lobby drops its "Matratzensport · ab 18" badge. A page still sending the old switch is accepted and the switch ignored. Breaking for the wire (`LobbySettings.adult` and `configure`'s `adult` are gone), so minor.

## Spieltisch 0.189.0 — The TV picks the game, Kritzelei on the iPad

**Changed**

- The host's phone no longer lists the games: the game is picked on the TV with the remote, and the phone shows the pick as its title ("Gewählt wird am Fernseher."). The Buzzer-Quiz's question mix (Filme, Allgemein, Gemischt) and the tempo of a game with a clock stay on the phone, since the TV has no place for them. The other phones say "… startet das Spiel" instead of "… wählt das Spiel".
- With "Nur für Kinder" on, the phone no longer shows the Matratzensport switch at all (the box already switched the adult questions off in kids mode).
- The iOS controller's build number follows the Spieltisch version again (`CFBundleVersion` 189000); it had been left at 153003 while the version moved on.
- An iPad that played before becomes the drawing board on its next launch; "Doch mitspielen" turns it back into a player and is remembered.

**Fixed**

- The iOS controller launches on iOS 16 and 17 again. xtool's linker kept a link to `SwiftUICore`, a framework that exists only from iOS 18, so the app quit at once on older iPads; the app target now drops that auto-link.

**Removed**

- The finger-to-TV latency test merged in 0.184.0 (its "Latenztest" button, the TV's stats overlay, the iPad's test view and the box's relay). It was a throwaway measurement. Its merge had also brought a dev-only search filter into the iOS app, which then found only a server announced as "Spieltisch dev" and never the TV box.

## Spieltisch 0.188.0 — Tempo for every game with a clock

**Added**

- The lobby's *Tempo* (Entspannt, Normal, Speedrun) now sets the clocks of every game where players race one: Buzzer-Quiz and Grenzfall (time to answer), Poster-Raten (how fast the poster sharpens), Kopfnuss (the pick, every question and the summit climb), Dreifelder (time to pick a field), Kritzelei (time to draw), Zündstoff (the fuse), Preisfrage (time to guess) and Grand Allee (a decision's and an auction's clock). Entspannt doubles these times and Speedrun halves them; reveals, animations and the fair-tap margins stay as they are.
- The leader's phone shows the tempo under each of these games, and the TV's line names it ("1–8 Spieler · Fragen: Gemischt · Tempo: Speedrun"). The setting belongs to the room, so it carries from one game to the next.
- The catalogue marks which games have a clock (`GameEntry.timed`). Heimlauf, Flüchtig, Mau-Mau, Schwimmen and Durak are played turn by turn without one, so they show no tempo.

**Changed**

- Preisfrage's Speedrun gives 30 seconds to guess instead of 20, now that Speedrun means half the time in every game.

## Spieltisch 0.187.0 — Zündstoff, the bomb passed until one is left

**Added**

- Zündstoff (`plans/261114-1220-zuendstoff-bomb-game/plan.md`), the second minigame from the user's first list that had been left unbuilt: a bomb with a hidden fuse goes from phone to phone. Whoever holds it answers a quick question from the general pack on their phone; a right answer lets them throw the bomb to a player of their choice, a wrong one brings the next question after a 2-second pause. When the fuse runs out (18 to 40 seconds a round) the holder loses one of three lives and starts the next round; out at zero, the last one left wins, ranked by when the others went out. The house throws for a holder who is away. The holder's phone buzzes on the catch and at the bang.
- The TV shows the bomb with its holder, the question and its answers big, who threw to whom, a "BUMM!" with the life it cost, and everyone's lives along the bottom; the fuse is never shown.
- Zündstoff's shelf poster and backdrop.
## Spieltisch 0.186.0 — A tempo for Preisfrage

**Added**

- A lobby setting *Tempo* with Entspannt, Normal and Speedrun. The leader picks it on the phone under Preisfrage, and the TV shows it beside the game ("1–8 Spieler · Tempo: Entspannt"). It sets how long the keypads stay open for each article: 2 minutes, 1 minute or 20 seconds. Each night starts on Normal, and the TV's own game pick leaves it alone, as it does the other settings. Only Preisfrage reads it so far; the setting is named for the whole lobby so other games with a clock can follow.

**Changed**

- Preisfrage gives 1 minute to guess by default (Normal), instead of the 2 minutes of 0.184.1. The 2 minutes are now Entspannt.

## Spieltisch 0.185.0 — Grenzfall, the country by its outline

**Added**

- Grenzfall (`plans/261114-1114-grenzfall-country-shapes/plan.md`), a minigame from the user's first list of minigames that had been left unbuilt: a country's outline on the TV, four country names on the phones, scored like the Buzzer-Quiz (the faster a right answer, the more points). Ten rounds: three well-known shapes, four middle ones, three hard ones. The wrong answers are other famous shapes in an easy round, countries of the same continent in a middle one and the neighbours in a hard one. A country shown tonight comes back only once its tier is used up. It runs the quiz engine with questions made from `questions/laender.json`.
- 166 country outlines, built by `scripts/build_country_shapes.py` from Natural Earth's 1:50m countries (public domain): the UN members, each in its own Mercator view, overseas territory dropped (Alaska and Hawaii, French Guiana, the Canaries, Svalbard …), Somaliland and Northern Cyprus joined to Somalia and Cyprus. Left out: states whose statehood is disputed, and 28 states that are a blob or a few dots of atoll at that scale (Malta, Singapore, the small Caribbean and Pacific island states …).
- Grenzfall's shelf poster and backdrop.

**Changed**

- A long answer on a phone's answer key breaks at a syllable ("Deutsch-land") instead of at any letter ("Deutschlan-d").

## Spieltisch 0.184.2 — The latency test stays out of a game night

**Fixed**

- The latency test's stats box ("n=0") sat over the top left of every TV page since the spike was merged in 0.184.0, covering the lobby's and each game's heading. It shows only while test points arrive now.
- The phone lobby's "Latenztest" button showed in every controller app; only the iOS controller has the test, so on Android a tap would have thrown. It shows only where the app offers the test.

## Spieltisch 0.184.1 — Preisfrage gives two minutes to guess

**Changed**

- Preisfrage's keypads stay open for 2 minutes per article instead of 20 seconds. The reveal still comes as soon as everyone at the table has guessed, so the clock only matters for whoever is still thinking.

## Spieltisch 0.184.0 — Kritzelei, the drawing game, as far as it is built

**Added**

- Kritzelei (`plans/261113-2115-kritzelei-drawing-game/plan.md`), merged mid-build at the user's request: one player draws on an iPad with a finger, the TV shows the line live, the room guesses out loud and the drawer taps who got it. A drawing board joins the room beside the phones and the TV; the iPad's page becomes the board by itself and drives a native drawing view (iOS controller), and the game waits in the lobby until a board is there. Its word list, turns, clock and scoring are in; the plan's device walk is not done yet.
- On the shelf Kritzelei is a playable minigame now instead of WIP.
- The Lebensberg board prototype for Lebensweg (`plans/261112-0055-lebensweg/`), a realistic miniature look; prototype only, no game code.

## Spieltisch 0.183.0 — The native core without its game list

**Removed**

- `game_catalogue()` and its `GameEntry` record from `spieltisch-core`'s native interface, with `wire_name()`, their tests and `mediagram-game`'s `CATALOGUE` re-export. Nothing called them since 0.179.0, when the app began listing the games from the web page; the Kotlin bindings are regenerated. Minor, not patch, because a public API goes.

## Spieltisch 0.182.0 — Preisfrage with sound

**Added**

- Preisfrage sounds, in Kopfnuss's game-show voices: a chime as each article appears, a beep as the keypads open, a click for each guess that comes in, a tick in each of the last three seconds, a bell with the price; the final ranking has the ceremony's jingle. It follows the TV's effects level and mute, and stays silent where the box has no Web Audio (`tv/preisfrage/preisfrage-sound-cues.ts`).

**Changed**

- Kopfnuss's sound hook and its once-per-cue bookkeeping (`useKopfnussSound`, `cuesDue`) take the game's cue list, so both games share them; Kopfnuss sounds as before.

## Spieltisch 0.181.1 — Preisfrage without near-twins

**Fixed**

- A Preisfrage game no longer prices two near-identical articles, such as the same product from another seller, in another size or colour (three copper hot pots in one game). The draw skips an article whose title shares at least two telling words, and at least a third of the shorter title's words, with one already drawn; words that more than 12 titles use don't count, and words compare by their first six letters (`preisfrage_twins.rs`). It works on the article list already on the box, nothing is deleted from it. In 10,000 simulated games on a real list, games with a twin pair went from 546 to 0; an English "Hot Pot" and a German "Hotpot" still meet about 3 times.

**Changed**

- Flüchtig's phone question (its buttons and what a tap does) moved from `fluechtig.rs` to `fluechtig_picks.rs`, bringing `fluechtig.rs` back under the 200-line limit that `code_standards` enforces; no change in play.

## Spieltisch 0.181.0 — Flüchtig, made clear

**Added**

- Three rules cards on the TV before round 1 ("Wer ist wer?", "Die Linien", "Unsichtbar – fast immer"), 10 s each, drawn from the scene: the players' figures, the city's own line rings, the sighting rounds and the fugitive's tickets. The room's leader can skip them from the phone; nobody moves and the house plays for nobody while they run (`FluechtigConfig.intro_ms`, `FluechtigScene.intro`).
- A role card on every phone during the cards ("Du bist flüchtig" with the hideout, or "Du bist Jäger" with your figure and who hunts with you), and a role bar on top of every Flüchtig phone screen all game.
- Role colours on the phones: dark night for the fugitive, police blue for the hunters; the final screen is the house green again.
- A line legend at the TV's bottom right: Taxi, U-Bahn, Bus, Fähre and the hideout mark.
- `tools/fluechtig-city/add_bridges.py`: the step after `generate_city.py` that puts streets and buses over the river on chosen bridges only, lays streets where a bus would cut through a block and splits rides at the stops they pass. Idempotent.

**Changed**

- One figure per player: every hunter moves exactly one figure, a lone hunter (two players) moves two. The rules follow the figure count (`Rules::big_for`): 5 figures play 3/8/13/18/24 sightings with 5 shadow rides and 2 double moves; 4 figures every third round with 5/2; 3 figures every third round with 2/1; 2 figures every third round with 1/0. Bots win as the fugitive 43.0 / 45.6 / 48.7 / 49.5 % (`balance_sim.py` `game5`…`game2`, 1,500 games each).
- Texts name players instead of piece numbers ("Ben ist dran", "Cem fährt mit dem Bus nach 166.", "Deine Figur · Feld 106" with the avatar's head); figure numbers and badges on the plan appear only for a lone hunter's two figures.
- The city has six bridges (55–73, 58–76, 68–105, 83–101, 89–108, 117–135), drawn as stone decks; no street or bus crosses open water any more. Buses are drawn along the streets between their stops as a stripe. Totals: taxi 342, bus 89 on 63 stops, U-Bahn 20 on 14, ferry 3 on 4 piers.

## Spieltisch 0.180.0 — Every game on the shelf, in two halves

**Added**

- The shelf shows every game we have, are building or plan: 11 playable, Kritzelei and Lebensweg as **WIP**, 18 more as **Coming soon** (`ui/shelf-games.ts`). A game not playable yet shows its seats, badge and description and "noch nicht spielbar"; OK does nothing and the room's pick stays. Denkzettel (same original as Kopfnuss) and Kings (no own name yet) are left off.
- A short description of each game under its name.
- Posters and backdrops for those 20 games and Grand Allee's missing pair, made with BudgetPixel gpt-image-2.6 from the cast sheet (`plans/261113-2325-shelf-all-games/`); the ten games that had art keep it.

**Changed**

- The row shows one half at a time, Minispiele or Spiele, switched by tabs above it: Up from the row, Left/Right, Up again for Einstellungen. A phone's pick in the other half brings its half along.
- Posters are 20 % smaller, five whole on screen with the next peeking in and fading out, and move one at a time; they rise in one after another when a half opens.
- The table panel moved to the bottom right, the QR code is about a third smaller, and a soft shade on the left of the backdrop keeps the name and description readable.

## Spieltisch 0.179.0 — The games shelf and the lobby in one screen

**Changed**

- Spieltisch opens straight on one screen for the whole night, the user's layout A from three mockups (`plans/261113-1520-games-lobby/visuals/`): the focused game's backdrop, its name, seats and a line saying what OK does or why the game cannot start; the posters along the bottom; and a panel top right with the join code (large until someone joins, smaller after), who sits at the table and Einstellungen. Before, each game went shelf → its own lobby with the code → game, and back.
- OK on a poster starts that game (the user's choice). Moving along the row picks the game for the room once the row rests (180 ms), so the phones see it; the leader's phone picking another game moves the row; OK before the room has heard the pick sends the pick and the start together, and the host judges it. Up reaches Einstellungen.
- The native poster shelf is gone (`TvGamesShelf.kt`, `ShelfGames.kt`); the shelf is the TV page (`TvLobby.tsx`, `tv/lobby/`). Back: the page first, then a running game back to the shelf; on the shelf the first Back only says "Press Back again to end the game night" (3 s), since leaving drops every phone at the table. A night that failed to start offers Try again.
- The host takes only the game from the TV's `configure`, never quiz mode, kids mode or adult questions: a pick from the poster row crossing the leader's kids-mode tap could otherwise switch it back.
- The art moved from `res/drawable-nodpi/game_{poster,backdrop}_<kind>.webp` to `assets/game-art/{poster,backdrop}-<kind>.webp` (kind with dashes), served to the page at `/game-art/` by `GamePageClient` like the ceremony avatars, so it is not embedded once per ABI with the web client. A game without art shows its name on the felt; so does every game on the dev host.
- "The library's films aren't available right now" is now on the page (`?films=0`): "Die Filme der Mediathek sind gerade nicht erreichbar."

## 0.180.1 — The web player converts on the GPU end to end

**Fixed**

- A conversion for a browser that cannot play the original now decodes on the GPU too, not only encodes there (`web/src/transcode/vaapi-decode.ts`). On funstation, 4K HEVC 10-bit converted at barely real time with the CPU decoding (10 s of film in 9.9 s, 29 s of CPU), so the warm-up's 60 s buffer never filled and every start sat out the whole 45 s; decoded, fitted and encoded on the GPU it takes 4.7 s and under 1 s of CPU, with the same picture. AV1 keeps the CPU path: with `-hwaccel` ffmpeg picks an AV1 decoder with no software fallback, and funstation's GPU has no AV1. Sources the GPU cannot decode (H.264 High 10, pictures over 4096 wide) fall back to software within the same command.

## 0.180.0 — The remote's battery on funstation

**Added**

- On funstation, the foot of the TV rail shows the Bluetooth remote's battery: a remote icon over its percentage. Android under WayDroid cannot see the remote, which is paired to the Linux host, so the host's `funstation-remote-battery` user service (from `scripts/setup-funstation.sh`) reads it from UPower and hands it to the app with a broadcast that only root and the shell may send: on a change, and every ten minutes. The app keeps the last number across launches. Funstation only, deliberately: the TV box, phones and the web player are never told a number and show nothing.

**Fixed**

- A scene clip no longer carries the film's chapter at the cut as a text track of its own (`-map_chapters -1`).
- funstation answers as `funstation.local` and on port 80 (avahi, and an nftables redirect to the web player's 8770).

## 0.179.0 — Clip a scene

**Added**

- Scene marks: a viewer marks a moment of a title and the mark syncs between devices like a position (web and `mediagram-core`); Android (phone, tablet, TV) has a "Mark scene" button.
- The web player lists marks as "Marked scenes" on Home and exports a marked range as an MP4 (H.264 / AAC stereo, at most 1920 px wide, HDR tone-mapped to bt709) cut by the server's ffmpeg. Android only marks, deliberately; see `docs/web-player.md` § Differences from Android.

## Spieltisch 0.178.1 — Preisfrage's poster and backdrop

**Added**

- Preisfrage has its poster and backdrop on the shelf (`game_{poster,backdrop}_preisfrage.webp`, 480×720 and 1920×1080), made by the user with GPT Image from the prompts in `plans/261112-0130-preisfrage/shelf-art-prompts.md`; the originals are in the main checkout's untracked `game_poster/`.

## Spieltisch 0.178.0 — Preisfrage

**Added**

- Preisfrage, for one to eight players: an odd article from Amazon shows on the TV, everyone types its price on their phone, and the closer a guess either way, the more it scores: `round(1000 × (1 − distance ÷ price))`, nothing from twice the price on, 500 more for a guess to the cent (the user's choice from the rules prototype). Six articles a game, each 3 s alone, 20 s to guess (closing early once everyone here has guessed) and 7 s of reveal with the date the price was read; the final ranks by total, equal totals sharing a place. Running totals show as the players' scores.
- The draw: one article from each price band (5-20, 20-50, 50-150, 150-500 €) and two from bands at random, articles with under 20 reviews first, none twice in a night until the list runs out, an empty band filled from the nearest.
- The lobby blocks Preisfrage in kids mode ("Preisfrage gibt es nicht im Kindermodus.") and without at least three articles ("Preisfrage braucht Artikel: am PC „bun run fetch“ starten.").
- Wire types: `GameKind::Preisfrage`, `TvScene::Preisfrage` (`PreisfrageScene`), `PhoneScreen::Price` (`PriceKeypad`), `Action::GuessPrice { cents }`.
- The TV page in the shop-window look the user picked from three renders: the photo large on the left, the name and who has guessed on the right, a clock ring; at the reveal the price, the date it was read, and a line from 0 to twice the price with every guess as an avatar pin (close ones stacked) and the price as a flag. The phone has a calculator keypad (digits, comma, delete) that shows the price as typed, sends once and then shows the guess. No sound yet.
- `tools/smoke.mjs --game preisfrage --articles DIR`: three scripted phones play a whole game against the dev host and check the scores against the rules prototype's formula.

**Changed**

- `game_factory` takes the night's `ArticleList` last.
- The TV view's types moved to `protocol_tv.rs`.
- `tools/preisfrage-articles`: the top price band (150-500 €) reads page 1 by relevance; newest-first and deeper pages there came back empty.

## Spieltisch 0.177.1 — posters for Kopfnuss, Dreifelder, Heimlauf and Flüchtig

**Added**

- Kopfnuss, Dreifelder, Heimlauf and Flüchtig have their posters and backdrops on the shelf (`game_{poster,backdrop}_{kopfnuss,dreifelder,race,fluechtig}.webp`), made by the user with GPT Image from `plans/261107-1509-games-poster-overview/image-prompts.md`; they no longer show a name tile. Still owed: Grand Allee.

## Spieltisch 0.177.0 — Preisfrage's articles reach the night

**Added**

- Spieltisch reads Preisfrage's article list as a night starts, from the home cache server the media app names in its `/night` row (`cache_server`), and hands it to the core (`SpieltischConfig.articles`). No server, no list or a slow one (2.5 s to connect, 2.5 s to read, after the media app's answer) means no list; the night and its films start as before. A media app without the column reads as no server.
- `/img/article/{asin}`: an article's photo, for tonight's articles only and, unlike film artwork, for phones too. Spieltisch fetches it once from the cache server into `cache/articles/` (`MediaImageKind::Article`); the host logs how many articles a night holds.
- `game-night-dev --articles DIR` hosts a night over a folder that `bun run fetch --dry-run DIR` wrote.

**Changed**

- Spieltisch allows plain http to the whole home network, as the media app does: the cache server's address is whatever the router hands out.
- `start_game_night` takes an `ArticleList` after the titles.

## 0.178.0 — The home cache server keeps a game's own data

**Added**

- `GameNightProvider`'s `/night` row names the home cache server this app follows, `cache_server` (`""` for none or with the LAN cache switched off), so Spieltisch can read Preisfrage's articles there without a token. `HomeCacheServer` keeps that address beside `connected`.

- `GET|HEAD|PUT /v1/game/{game}/{name}` on the home cache server: a third blob kind beside TMDB answers and artwork, for data a game needs that no player fetches, starting with Preisfrage's article list and photos. Reads are open, a PUT is signed like the other blobs, a newer write replaces the older one; `.json` up to 2 MiB, `.jpg`/`.png` up to 16 MiB, under the blob budget. See `docs/running-the-player.md` § Game data.
- `tools/preisfrage-articles`: `bun run fetch` on a PC reads 16 amazon.de search pages with Playwright (one every 4-8 s, stopping at a robot check), keeps odd articles across four price bands (sponsored results, books and films, adult titles, slogan shirts and second copies skipped) and stores the list and 800 px photos on the home cache server; `--dry-run DIR` writes them to a folder. Not part of any app. See `docs/running-the-player.md` § Preisfrage articles.

## Spieltisch 0.176.0 — Flüchtig's big city, as a city map

**Added**

- Flüchtig is played in a big city of our own: 199 fields, 346 taxi links, 99 bus links on 62 stations, 20 U-Bahn links on 14 stations and a ferry of 3 links on 4 piers, the totals of the genre's classic board. The city is a data file (`crates/mediagram-game/cities/fluechtig-big-city.json`) made by `tools/fluechtig-city/generate_city.py`.
- The chase takes the classic's numbers with it: 24 rounds, the fugitive seen after rounds 3, 8, 13, 18 and 24, five hunter pieces with 10 taxi, 8 bus and 4 U-Bahn tickets each, the fugitive with 4, 3 and 3 plus five Schattenfahrten and two double moves.
- The city was chosen by measurement (`tools/fluechtig-city/balance_sim.py`): with the same two kinds of bots, the fugitive wins 45 % (43 %) of the chases here against 42 % (38 %) on the classic board with its own rules. Equal totals alone gave 26 %; a compact street grid and sixteen bridges made the difference.
- A ferry runs down the river, in both cities. Only a Schattenfahrt boards it, so only the fugitive rides it, and the travel log shows a shadow ride like any other.

**Changed**

- The TV draws the city as a daylight city map: blocks between the streets, courtyards, parks with trees, the river with its banks, landmark signs and district names, all worked out from the city itself.
- Hunters stand on the plan as their players' avatar figures on a base in their colour, each with its piece's number, beside their field. The fugitive's last sighting is their own figure, faded, with the round. The hunters' panel in the corner is gone.
- The 48-field city and its 18-round rules stay in the code as the short chase; the lobby does not offer it yet.
## Spieltisch 0.175.0 — the games' own app

**Added**

- Spieltisch, a second Android TV app (`com.mediagram.spieltisch`, launcher label "Spieltisch") that runs a game night on its own. It opens on the poster shelf; a poster opens that game's lobby on the TV page; Back steps out of a game, then to the shelf, then out of the app, which stops the host. The night is announced over NSD for the controller app, and the ceremony avatars are served from the APK's assets.
- On Android 17 (API 37) Spieltisch asks for local network access before the night starts, so phones can find and reach it. The game page stays on the box's own host, and a keyboard, gamepad, locale or theme change no longer restarts the screen mid-night.
- `crates/spieltisch-core`: the app's native core over `mediagram-game`, with `start_night`, `night_back`, `stop_night` and `game_catalogue`. The shelf is built from the host's catalogue, so a new game appears on it with no Kotlin change; art stays keyed by game kind.
- `scripts/build-spieltisch-core.sh` and `scripts/generate-spieltisch-bindings.sh`; `scripts/check.sh` fails when the committed bindings no longer match the core.
- Spieltisch reads each night from the media app: the active profile's kids lock and the films it may see, for Poster-Raten and the film rounds of the quiz, Kopfnuss and Dreifelder. Posters, stills and textless posters are copied out of the media app into Spieltisch's cache the first time the host asks for them. No media app, a refusal, an answer that isn't a night, or no answer within 8 s all mean kids-locked with no films, and the shelf says the library's films aren't available. Spieltisch holds no Telegram session, TMDB key or profile.
- Spieltisch asks the media app once as it starts, without waiting for the answer, so the media app is already up when a night asks.
- A title found to have no textless poster is not asked about again that night, however late the answer came.

- Spieltisch updates itself from its own releases in the library channel (`#spieltisch-app`), through the media app and without the media app being released. The media app's provider answers `/release` (one row: `version_name`, `version_code`, `bytes`, `sha256`; no row for no library or nothing pinned, no cursor at all when the lookup failed, so a failure never reads as nothing pinned) and `/release.apk` (downloaded and verified by the core into the media app's cache; the call waits for the download and a caller that cancels ends it). Spieltisch copies the APK into its updates directory, checks size and sha256 against the row, deletes a mismatch, and installs when it goes to the background. A check or download may run during a night; an install waits for the night's stop, which going to the background always begins. Release builds only. The media app missing is a failed check, tried again at the next foreground.
- Spieltisch reads the media app through unstable provider clients (its night, images and release), so the media app dying or updating itself mid-read never ends a running night, and logs each update status change under the tag `update`.
- `scripts/release-spieltisch.sh` (avatars, client, native core, release APK, release-cert check and a check for the native library of both ABIs, publish; `--no-publish` stops after the cert check). A dex-metadata profile is published only if AGP produced one; Spieltisch has none today, and the provider does not serve one.

**Changed**

- The games have their own version line, starting at 0.175.0: `crates/mediagram-game` no longer inherits the workspace version, the game client's `package.json` carries it, and the phone controller reads its version from `crates/spieltisch-core/Cargo.toml`.
- `core:update` no longer depends on Hilt or `:core:data`: `AppUpdater` takes a `ReleaseSource` (the media app's is `CoreReleaseSource` in the app module, Spieltisch's reads the media app's provider), so Spieltisch's APK carries neither `:core:data` nor `:core:rust`. The media app's behaviour is unchanged, except that an install is skipped (and kept ready for the next background) when the app is back in front at the moment it would start.
- `mediagram_game::CATALOGUE` is public, for the new core to export.
- `start_night` takes the media app's titles as JSON and a `MediaImages` (implemented in Kotlin) that fetches their images; JSON it cannot read means a night with no films.
- `mediagram_game::start_game_night` takes an image hook (`ImageLookup`): when the image route cannot read a title's own file it asks the embedder for a copy, and a copy named without an extension is typed by its first bytes.

**Not yet**

- Install Spieltisch on a box before the media app version that drops the in-app games reaches it (the box run).

## 0.176.0 — The media app can hand a night to the games app

The games are moving into their own Android app, Spieltisch. This is the media library's side: what Spieltisch reads from the media app, and release posts kept apart per app. Its Games row now opens Spieltisch (see Removed).

**Added**

- `game_night_titles`: the titles a night may show, as JSON in the shape the game host reads, under the profile's kids and section rules. On a kids night only kid-safe titles leave the media app at all; the host filters by the same flag again. A fixture shared by the core and the game crate keeps the two sides to one shape.
- `textless_poster`: a title's textless poster as a file in the media app's cache, fetched from TMDB on a first ask. The TMDB key stays in the media app.
- `CatalogFacts.described`: a digest of the descriptions this device fetched for itself; any write to that store moves it.
- `GameNightProvider` (authority `com.mediagram.android.games`), the media app's answer to Spieltisch, read-only and guarded by the signature permission `com.mediagram.android.permission.GAME_NIGHT`, which both apps declare. `/night` is one row, the active profile's kids lock and its titles, built by the same rules as a night hosted here. `/image/{key}/{poster|still}` and `/textless/{key}` hand out a title's file only while that profile's night holds it. No profile, no core yet, or any failure answers locked with no titles.
- The last night built is kept, in memory and in a file, with a fingerprint of everything that decides it: the chosen profile, its kids flag, limit and hidden sections, the kids marks, the installed catalog's version, the descriptions this device fetched (which can move a title into Anime), and this app's version (an update's rule changes apply at once). Spieltisch's ask is served from it only while the fingerprint is unchanged (about 1 s from a cold media app on the emulator, instead of about 4 s); otherwise the night is built once, however many asks come together, and a build whose inputs moved meanwhile is not kept. A failure answers locked with no titles, never the night from before. Nothing is rebuilt in the background.
- Image checks use the night last handed to Spieltisch, so a running night keeps its titles.
- Release posts per app: Spieltisch's go out under their own tag, `#spieltisch-app`, with `spieltisch-{v}` file names. `mediagram publish-app` reads the app from the APK's package. Each app's "newer than the newest" check and the unpinning of its old release look at its own posts only. Media apps already installed read only `#mlib-app`, so a Spieltisch post can never become their update.

**Removed**

- The in-app game night. The Games row on the television rail opens Spieltisch (`com.mediagram.spieltisch`: its leanback launch intent, else the normal one) and says "Spieltisch ist nicht installiert" when it is missing; the media app declares `<queries>` for the package, which it could not see before. The phone's rail has no Games row, as before: Spieltisch is a television app. Gone from the media app: `ui-tv/games` and the games page's frame, `GameNightViewModel` and the NSD announcer, the core's `start_game_night`, `game_night_back` and `stop_game_night` (with `GameNightConfig` and `GameNightUrls`) and `Core.game_night`, `mediagram-core`'s dependency on `mediagram-game`, the game client build in `scripts/build-android-core.sh`, the avatar step in `scripts/release-android.sh`, `noCompress glb` and the avatars' gitignore line, the game fakes in `FakeCore` and `TvAppFixture`. Kept, because Spieltisch reads them: the provider, `game_night_titles`, `textless_poster`, the night snapshot and the release export.
- Permissions: none removed. `INTERNET` (Telegram, TMDB, updates), `ACCESS_LOCAL_NETWORK` and `CHANGE_WIFI_MULTICAST_STATE` (the LAN cache's discovery, `LanServerLocator`) and the cleartext network config (the LAN cache server speaks plain HTTP) are all still used. The network config no longer mentions the game page.
- Sizes, release build before -> after: APK 64,271,399 -> 34,825,001 bytes; `libmediagram_core.so` (on disk) arm64-v8a 39,153,888 -> 23,785,000, armeabi-v7a 31,802,224 -> 17,356,552, x86 39,250,672 -> 23,606,140, x86_64 38,677,088 -> 23,235,488. Spieltisch's 40 MB of avatars never shipped in the media app in this measurement (they are generated, not committed), so a release that had them is smaller by that much more.
- `versionCodeOf` lives once, in `android/build-logic`, and the media app, Spieltisch and the controller use it; each versionCode is derived as before.

**Changed**

- A night's titles are built once, in a shape the core owns.
- Textless poster downloads are serialised per poster file for the whole process and give up after 20 s, so a request that hangs can't block that poster for good.
- A textless poster handed to Spieltisch is read from the home cache server first, like the rest of the artwork.

## 0.175.0 — funstation, and one cache for every player

**Added** (user, 2026-11-10: a top-tier TV machine next to the Mali box, "funstation", set up by "one script on a fresh cachyos install", deployed more than once; "all player uses the cache server"; "the web player use the cache server on funstation too"; "set the cache server to 128GB")

- `scripts/setup-funstation.sh` turns a fresh CachyOS (Plasma) install into a funstation and is safe to re-run: passwordless sudo and the dev machine's SSH key, no dim/blank/sleep/lock, Plasma Bigscreen with autologin, Android TV 16 in WayDroid (WayDroid-ATV, with the remote-pairing screen skipped and ufw opened for its bridge), the cache server built on the box with a 128 GiB budget, and the web player on port 8770. On a fresh machine the web player signs in once with its own session (`bun run login --stdout`; it cannot start with neither a session nor a channel index), kept root-only in `/etc/mediagram-player.env`, never in the repo.
- The web player reads through the home cache server (`MEDIAGRAM_CACHE_SERVER`, `MEDIAGRAM_CACHE_SERVER_TOKEN`) in the Android app's own 1 MiB set-level chunks, stores what Telegram sends it with the same signed PUT, and skips an unreachable server for 30 s. Its own disk cache stays as a small layer above.
- The home cache server also keeps TMDB answers and artwork, so every player asks TMDB once per answer and once per image: `GET|HEAD|PUT /v1/tmdb/{key}` (newer replaces older) and `/v1/art/{size}/{name}` (first write stands), reads open, writes signed like chunk writes over the body's own length. They have their own budget, `MEDIAGRAM_CACHE_BLOB_BUDGET` (default 8 GiB), apart from the chunks'; `/v1/status` reports `blob_bytes` and `blob_budget_bytes`. A player looks in its own disk cache, then the server, then TMDB, and only that last step needs a key; a key never reaches the server. An unreachable server is skipped for 30 s.
- `mediagram posters` reads and fills the server named by `cache_server` and `cache_server_token` in its config, and `scripts/setup-funstation.sh` rewrites both on every run (so a recreated server token reaches it), also on a funstation with no TMDB key. It also sets `tmdb_language` to `de-DE` (`TMDB_LANGUAGE`) when the config has none, since the TV apps ask TMDB in the library's language (else the device's) and only answers in one language share a server entry.
- The Android app, with no TMDB key stored, gets its artwork from the home cache server it found, and its Library update card says "Artwork comes from the home cache server."; the LAN cache switch turns that off too. Away from home it reports "No TMDB key is stored." as before.
- On a wired funstation Android TV is on the home network with an address of its own, so phones can join a game night hosted there (port 8080, found over mDNS). `scripts/setup-funstation.sh` bridges the wired port (`br0`, with the port's MAC, so the machine keeps its address) and links WayDroid to it in place of WayDroid's own NAT bridge. The mediagram app there pairs with the funstation's LAN address (`http://<address>:7788`), since WayDroid's internal `192.168.240.1` no longer reaches it. A Wi-Fi-only funstation keeps the NAT bridge, where phones can't join.
- Measured on the first funstation (Ryzen 3 4300U): Android TV boots in 12–20 s, draws with the host's Mesa, and lists hardware-backed HEVC/H.264 decoders up to 4K60. Open: a 4K two-part MKV fails in the Android app there with Media3's `POSITION_OUT_OF_RANGE` although the file reads cleanly through the web player.

## 0.174.0 — Sternenstaub, and Matratzensport for grown-ups

**Added**

- A thirteenth question category, "Sternenstaub": 73 questions, 36 about Star Trek and 37 about Star Wars. They cover the series and films, crews and actors, ships, planets and gadgets, with the names of the German dubs ("Pille", "Energie!", "X-Flügler"). Each is sourced, from German Wikipedia or Jedipedia (dilithium from English Wikipedia). Kopfnuss offers it as a category of its own; the general quiz and Dreifelder mix it in with the rest.
- Five Sternenstaub fun facts for the Kopfnuss winner, as every other category has.
- "Matratzensport (ab 18)": 62 questions about sexuality for adults, kept in their own file (`questions/matratzensport.json`). They cover the body, hormones, contraception and sexual health, research history, culture and literature, and LGBT rights, all factual, nothing explicit, each sourced from Wikipedia. They are asked only when the leader turns on the new lobby switch of that name. It is off at the start of every night. Kids mode turns it off and locks it, and a kids profile never gets it. With it on, Kopfnuss offers Matratzensport as a category, and the general quiz and Dreifelder mix the questions in. The TV lobby shows "Matratzensport · ab 18" beside the game. The fun facts stay family-friendly.

**Changed**

- `LobbySettings` and the `configure` action carry `adult`. A client that leaves it out means off, so older phones and `tools/smoke.mjs` keep working.
- Flüchtig's rules are three files, so each stays under the 200-line limit: the setup in `fluechtig_rules`, the legal moves and the house's move for an absent mover in `fluechtig_moves`, playing a move in `fluechtig_play`. No behaviour change.

## 0.173.0 — Flüchtig, the hidden-move chase

**Added** (user: "lets create the scotland yard clone"; rules settled in a clickable prototype first, `plans/261109-1924-fluechtig/`, approved as it played)

- Flüchtig for two to six (catalogue entry): one player, drawn at random, runs unseen through an own 48-field city (taxi, bus, U-Bahn, a river with three bridges); the others hunt with four pieces (five at six players), dealt round-robin. 18 rounds; the fugitive is seen after rounds 3, 8, 13 and 18.
- The fugitive has 3 shadow rides (the log does not say which transport) and one double move, offered only where a second step exists; every ticket a hunter spends goes to the fugitive. Caught when a hunter lands on their field or they cannot move; free after the last round or when no hunter can move.
- Phones get their own screen (`PhoneScreen::Fluechtig`), the user's pick of three rendered looks: the mover picks where to from round number tiles drawn like the TV's fields, each marked with the tickets that reach it. A hunter with one ticket to that field moves at once; otherwise, and always for the fugitive (one tap or two would give away the line they ride), a second question asks which ticket, each saying what the room will see ("Alle sehen: Bus", or nobody sees with a shadow ride), with "Zurück". Tickets are in the plan's line colours. Other phones show who moves and who is next, their own pieces or hideout, the travel log and where the fugitive may be. Only the fugitive's phone ever shows their field. The house moves for an absent mover after the table's grace.
- The TV gives the whole screen to the city plan (2D, no three.js, no assets), with panels over it: the round, whose turn in the mover's colour, the rounds until the next sighting, the latest news with the travel log and the fugitive's tickets, and the hunters' fields. Hunters stand in their players' colours, the fields the fugitive may be on are ringed, the last sighting is marked; at the end the route they really ran, then the awards ceremony, titled for the side that won (`TvFinal` takes an optional `title`). The Android TV games shelf lists it.

## 0.172.0 — Grand Allee opens with three rules cards

**Added**

- Before the first roll the TV shows three rules cards, 10 s each: *Das Ziel*, *Dein Zug*, *Das Geld*. Each has a kicker, a title, bullet lines with gold keywords, three step bars (the current one fills over its 10 s) and "Überspringen: auf Lenas Handy". The top banner reads "Gleich geht’s los …" and no player is highlighted. The host sends the card's text (`GrandAlleeTurn::Intro`, gold words between `**`, the round count and lap bonus from the game). The TV draws it as a HUD label like the rest of the HUD: one upload per card, and the filling bar is a cropped quad, so nothing is redrawn while it runs.
- The room's leader (earliest-joined connected player) gets "Überspringen" on their phone; their tap starts the first move. Other phones show "Schau auf den Fernseher: <card>". The leader rule is one function (`room_seats::leader`) shared by the room and the game.
- `GrandAlleeConfig::intro_ms` (10 s per card; 0 leaves the cards out). The simulator plays without them and prints the same tables. The config moved to `live_config.rs`.

## 0.171.0 — Dreifelder, and Grand Allee keeps a decision log

Two lines both released 0.171.0: Dreifelder on `feat/dreifelder-on-games` and the decision log on `spieltisch-games`. They met on main, so the two are one entry here.

Built on `feat/kopfnuss` as 0.166.0 and 0.167.0, which this line had already used; merged here as one release. Dreifelder is in the game catalogue, so the phones and the TV list it from the host.

**Added**

- Dreifelder, a new game for two to eight beside Kopfnuss. Every question has three fields; a wrong pick, or none, puts a player out, unless everyone still in got it wrong. The last one in wins; after 12 questions the fastest right answers decide among those left. Twelve questions a game: nine general and three about the household's films (all general when the library has none), never repeated tonight, sharing Kopfnuss's question history.
- Players who are out keep guessing on their phone ("Du bist raus – rate mit"). Their guesses score nothing and never hold a round up, but they rank players who went out in the same round. Final scores follow the placing, 100 per player beaten, and the game ends on the shared awards ceremony.
- A player who leaves without a pick is out at the next reveal, even when everyone still in got it wrong; if nobody still in is connected, the game ends there. Not offered in kids mode.
- TV: the question over three coloured, numbered fields; at the reveal every pawn stands in the field it picked (players already out faded beside them), the right field lights, and the line under the question says who is out or that everyone stays. A row at the bottom collects who is out.
- Phones: three answer keys fill the grid, the third across the bottom (Kopfnuss's three-category vote now does the same).
- `tools/smoke.mjs --game dreifelder`: four bots that look the answers up play a scripted game through a leaver, an all-wrong round and the 12-question cap, and check the finishing order.
- Generic phone screens: `Choice` takes `numbered` and a `status` line, `Outcome` takes `keys` and `show_score`, and `Tone` gains `muted`. Every other game sends the defaults and looks as before.
- Grand Allee records a line per answered question (seat, round, the kind of question and of answer, think time, and whether the player, the clock or the house answered), a line per debt-auction bidder, and a start and an end line per game. No names, only seats. The game keeps them as data (`live_log.rs`); the host drains them after every event and tick through a new `Game::take_log` (default: none) and appends them, with the wall-clock time, to `grand-allee-log.jsonl` in the core's data folder. A failed write only warns.
- `GET /grand-allee-log` on the game-night server (port 8080) serves that file, since a release build's data folder can't be read from outside the box. A game ended early (back to the lobby, night stopped) leaves a start line without an end line.

The simulator never drains the log; it prints the same tables.

**Changed**

- The quiz's tap clamp and speed points are shared (`QuizConfig::claim_time`, `speed_points`), as are the question view and the by-placing final screen; the buzzer quiz and Kopfnuss behave as before.
- Dreifelder's answer buttons are numbered 1–3 like the fields on the TV, with the shape in the corner. A line under the clock says whether you are still in and how many are left; once you are out the buttons fade, and the line says your right guesses still count for your place (they rank players who went out in the same round).
- Dreifelder's reveal shows the right field as a small numbered key, and your own wrong pick struck through above it. Out players get a dark card. The "Stand: 0 Punkte" line is gone from Dreifelder, which only scores at the end.
## 0.170.2 — Grand Allee speaks to the mover, about the mover

**Fixed**

- The TV no longer shows the mover's own "du" question ("Ben: Dir fehlen 800 Taler. Was versteigerst du?"): it narrates with the mover's name first ("Ben fehlen 800 Taler. Was wird versteigert?"). The mover's own phone now says "du" in the notes it used to narrate in the third person ("Du kaufst Lagune.", "Du kannst nicht zahlen und bist raus."). Every question and note carries both forms (`Phrase` in `live_text.rs`); the name is filled in when a screen is built, so a renamed rejoin reads right. "Du ersteigert" is now "Du ersteigerst".
- "Kein Gebot" shows once on the TV, in the auction panel where everyone is already looking; the banner keeps the seller's line.

**Changed**

- An absent bidder in a debt auction gets the table's 1.5 s grace before counting as passed, like every other question (`auction_close`); before, the auction closed at once without them. The simulator, where everyone is connected, prints the same tables.

## 0.170.1 — Grand Allee's move travels in its stages

**Changed** (no behaviour change: the simulator's 4 000 seeded games print the same tables)

- The move in progress is no longer six loose fields on the game (`step`, `roll`, `rathaus`, `served`, `debt`, `building`). An ask carries where the move goes on (`Step`: the Rathaus menu with the hotels served so far, a `Debt` being settled, or done), a walk carries whether it passed the Rathaus, and an auction and its sale carry the debt they go toward. A permit debt cannot exist without its hotel, and a Rathaus step cannot sit beside a debt. `proceed` became three named steps: after the walk, to the guest, to the field.
- `begin_move` starts every move, in the game and in the tests, so a test can no longer start a move carrying the previous player's 6. New test: after a clock ran out, the house answers a 6's extra roll at once.

## 0.170.0 — The simulator plays the live Grand Allee

**Changed** (from an architecture review; the live game is unchanged)

- `grand-allee-sim` no longer keeps its own copy of the move order (`actions.rs`, `debts.rs` deleted). It drives `GrandAlleeGame` itself: a bot in every seat answers each question after a player's think time, and the clock jumps from one deadline to the next (`due`, which `tick` now also uses). The dice, the move order, the Doppelt choice and every timing are the live game's own.
- The house's picks moved into `Bot::pick`. The house still lets an extra turn go, takes the cheapest entrance and auctions the hotel in question; a playing bot rolls again after a 6 and, on a Doppelt it cannot pay, raises the money when its other properties at the bank's price cover the shortfall.
- New baseline (`plans/261109-1941-deepen-game-modules/reports/`): with the live game's real timings a game at 4–8 players takes 42–43 min, not 37–40. The rules play out the same; the old simulator under-timed entrance picks, declined questions and walks. Retiming waits for measured think times. A default run takes 0.8 s instead of 0.1 s.

## 0.169.0 — The game catalogue

**Fixed**

- The game factory built a quiz for any game it did not list; it now matches every game explicitly, so a new game does not compile without its builder.

**Changed** (no visible change; from an architecture review)

- A game's name and seat range live in one entry of the game catalogue (`catalogue.rs`). The lobby's start rule builds its seat messages from it (same texts), and both lobby views carry the catalogue (`games`), so the phones and the TV no longer keep their own names, seat ranges and list of games. Kopfnuss, the quiz and the poster game take the room's cap (8) as their maximum, as the room already enforced.
- The Android TV shelf keeps its own copy, now pointing at the catalogue.

## 0.168.0 — One grace for the house at every table

**Changed** (no visible change; from an architecture review)

- When the house decides for an absent player is one rule for every game, `GameCtx::house_at`: the grace (1.5 s, `HOUSE_GRACE_MS`) after the later of the player leaving and the question opening. Durak, Mau-Mau, Schwimmen, Heimlauf and Grand Allee each had their own copy; Grand Allee keeps its 20 s clock and its idle rule on top.
- `auto_ms` is gone from the five game configs.
- One `game::name` looks up a player's name ("Jemand" for one not seated) instead of five copies; Kopfnuss's "?" becomes "Jemand", which no game shows.

## 0.167.0 — Grand Allee: the host states what the clients worked out

**Changed** (no visible change; from an architecture review)

- The client tests' Grand Allee board is written by `cargo test` from the host's own board (`client/tests/grand-allee-board.json`), replacing a hand copy. A change to a hotel's frontage or stages in `board.rs` now fails the TV's layout and model tests instead of passing them.
- A debt auction's bid carries the bank's price (`BidRange.bank`); the phone starts the bid there instead of repeating the bank's 50 %.
- The note for a player going out says so (`GrandAlleeTurn::Note.broke`); the TV's scream follows that fact instead of inferring it from the seats.

## 0.166.0 — Grand Allee's phone: clock, hotel cards, a real bid

**Added** (phase 05; the user chose the bid control, the cards and the Doppelt choice from rendered mockups)

- The phone shows the decision's clock, 20 s for a move and 15 s for an auction, with the same seconds and meter as the quiz.
- The player's hotels are cards: the hotel's own colour, stages built as dots, rate per night, entrances and value. Cash and the round sit on top.
- A debt auction takes a real sealed bid: any whole hundred up to the bidder's cash, set with −1.000 / −100 / +100 / +1.000 and quick shares of the value (25 to 100 %), sent with one "Bieten" key, or "Passen". It replaces five fixed shares of the value (`Action::Bid`; `PhoneScreen::Sheet` carries `closes_at`, `hotels` and `bid` and drops `picked`).
- A Doppelt permit the mover cannot pay now asks, as the rules say: auction that hotel and the permit costs nothing, or auction other properties until it is paid and build. If the others do not raise enough, the hotel in question goes after all. The house, absent players and the simulator still auction the hotel in question.

## 0.165.0 — Bauherr retired: Grand Allee is the hotel game

**Removed** (user's decision when Grand Allee was planned: it replaces Bauherr rather than standing beside it)

- Bauherr is gone from the lobby, the phones and the TV games shelf. `GameKind::Bauherr`, its rules, turn flow and views, its wire types, the TV board (`client/src/tv/bauherr/`), its baked town (`client/public/bauherr/`, 8.8 MB) and its headless-Chrome bake (`tools/bauherr-bake/`) are deleted.

**Changed**

- What Grand Allee borrowed from Bauherr now lives with it: the name and Taler formatting on the host (`grand_allee/live_text.rs`, now tested), and on the TV the camera's glide, the start and frame timing log (marks and beacon now named `grand-allee`), the shadow blobs and the answer colours. The Basis transcoder moved to `public/basis/`.
- The dice are always the Blender models; the painted Bauherr dice that stood in before the models existed are gone.

## 0.164.0 — Grand Allee's curved road and plots, light on the TV box

**Changed** (user, after seeing Grand Allee on the box: "Each hotel has a plot of land that adapts to the course of the route", "make the players road curved")

- The road is one smooth curve: every field is drawn along it (`board_land.field_outline`), not as a straight quad. Pawns, the camera and coins follow the road's curved middle.
- Each hotel's land runs from the road's kerb along its frontage fields back past the hotel, so it touches the road and follows every bend. Neighbouring plots share their dividing line. On the board it is a striped lawn with edging; on the TV the owner's frame runs along it. `board_path.py` checks that every hotel stands on its land and that no land overlaps another, the road or the water.
- The board is re-baked to match: curved kerbs, inlays and bridge parapets; trees, houses and the market moved off the land. 10 598 triangles.

**Performance**

- The hotel and board atlases ship as Basis ETC1S KTX2 (`tools/grand-allee-models/glb-to-ktx2.mjs`, toktx 4.4.2), transcoded in a worker like Bauherr's. GPU memory for the 14 atlases drops from about 151 MB to about 19 MB. A test fails if a WebP atlas slips back in.
- On the Skyworth box (0.163.1 test build): 2.6–3.6 s from starting the game to the board, and 58.6 fps over a whole 29-minute bot game on a 59 Hz display (0.41 % of frames over 25 ms). App GPU memory stays flat at about 196 MiB.

**Fixed**

- The TV's games shelf holds more games than fit on one screen. It now scrolls like the film rows. Before, the ninth card (Grand Allee) was squeezed into a tall black panel over Durak and Bauherr, and the remote could not reach it.

## 0.163.0 — Kopfnuss, the quiz with tricks

**Added** (user, 2026-11-08: a quiz party game where players vote the category and throw "spanners in their opponents' works", with less waiting than the genre's usual one question per round; built on `feat/kopfnuss` as 0.160.0–0.160.2, renumbered here because those numbers collided with Grand Allee's)

- Kopfnuss, a new game in the lobby and on the TV games shelf for 2–8 players (not in kids mode). Seven rounds: every phone votes one of three categories, picks one of two tricks and a target; the majority's category wins, a tie goes to the last-placed player still playing. Three questions follow per round in the buzzer quiz's own engine and scoring, so a game asks about 25 questions instead of the genre's 15.
- Four tricks the target's phone draws over its answer buttons, stacking up to three: Wechselbad (buttons swap places every 1.5 s), Schneckenpost (answers trickle in letter by letter), Spiegel (mirrored text), Kleber (hold an answer one second). A fourth trick on one phone, or one it already carries, bounces off, and the TV shows it.
- Gipfelsturm finale: each phone runs the same question stream at its own pace, a right answer climbs a step, a wrong one shuts the next question for 2 s; the leaders start a few steps up. The TV shows a mountain running edge to edge (user: "change it to a climbing mountain", "make the mountain range go edge to edge"): a switchback trail with a station per step, each player standing on theirs, a flag on the summit. First to the top wins, then a fun fact from `questions/fakten.json` (60 facts) and the podium in climbing order. A summit bonus (100 points per step, more where a higher climb needs it) makes the points follow the climb.
- Sound on the TV (user: "add sound effects"): a chime for each new round, a click as each phone finishes its picks, a ta-da for the chosen category, a zap for each trick that lands and a spring for one that bounces, a beep as the answer buttons light up, ticks in the last three seconds, a bell for the answer, a wooden knock for every step up the mountain and a jingle on the summit. The voices are synthesised in Web Audio, so no new sound files; the knock and the jingle are the race board's. The TV's sound settings (mute, effects level) apply, and sounds start early by the speaker's delay so they land with the picture.
- Category "Eure Filme" draws its questions from the library. The night's question history is shared with a running Kopfnuss, so a later game tonight does not repeat what it asked.
- A tap opens the next pick step or climb question 400 ms later, and taps up to 150 ms early count, so a double tap cannot answer a screen nobody saw and a phone whose clock runs ahead is not ignored.
- On the box (Skyworth HPR302, WebView 156) three simulated games ran from the shelf to the podium. Janky frames per stage: rounds 1–2 %, climb 3–9 %, the shared 3D ceremony about 37 %.
- Plan and evidence: `plans/261108-1631-kopfnuss-quiz-party-game/` in the spieltisch-games worktree.

**Fixed** (user, 2026-11-08: "for the fourth time !!! the fetching progress bar is still missing !!!!!!", on the TV box)

- **The TV's fetch line and bar were drawn behind the top bar.** Since 0.147.0 the TV said "Downloading artwork · 300 of 900 · about 2 min left" with a bar under it, but as the first rows of the page, which the opaque top bar covers down to 84 dp. Earlier tests only checked that the line existed. It now lies over the page from the bar's foot down: the rule first, as on the web, then the words in a pill that stays readable over Home's cover. The refresh notice moved with it, for the same reason. A test checks that the line and rule start below the bar.
- **0.163.0 also carries `main`'s 0.158.0–0.159.1** (web progress, phones and tablets updating from the channel). Grand Allee's 0.158.0–0.162.1 had been sideloaded to the box from `spieltisch-games` without them.

## 0.162.1 — Grand Allee's early hotel stages without dark patches

**Fixed** (found in the TV scene's review screenshots)

- A hotel's early stages showed black ground where its later stages would stand: a black path and west wall at Riad Atlas stage 1, black patches on Savanne at stages 1–2. Each stage was baked with the later stages already present, so it carried their shadow. `bake.py` now bakes each stage with only that stage and the earlier ones present. All ten hotels are re-baked, with zero visible overlaps and unchanged triangle counts. Before/after renders are in `plans/261108-0455-grand-allee/reports/hotels-stage-bake/`.

## 0.162.0 — Grand Allee on the TV, and a town on the board

**Added** (user, 2026-11-08: "start phase 4"; for the town: "Fill it with a small town")

- The TV draws Grand Allee in three.js (`client/src/tv/grand-allee/`), replacing the debug board. It shows the board and dice, the hotels with their built stages in the owner's colour (a new stage rises), owner frames round bought plots, entrances as gates in the owner's colour, and avatar pawns hopping field by field (counting the occupied fields the engine skips).
- The dice land on the thrown face. Coins fly from the payer to the owner's hotel, and every cash change flashes on the player's tag.
- The camera looks 55° down over the whole board, leans towards the mover, and leans in closer on the north road behind the tall park hotels.
- The HUD is drawn in the canvas: round, banner, players' cash and hotels, question and auction countdowns, sealed auction answers. Sound uses the existing race sounds.
- A TV that pauses or reconnects picks up the current state instead of replaying what it missed. The board frees its GPU memory when rebuilt.
- 26–51 draw calls and 10–32 k triangles per frame in the review scenes. `tools/grand-allee-preview/` renders preset scenes to 1920×1080 for review.
- The board's town side has a small town of our own design: terraced townhouses and cottages (≤ 7.4 m, so they hide no road or hotel from the TV), a market square with stalls round a fountain, and front gardens. The board is now 8 602 triangles with a third 1024² atlas, 1.38 MB.
- Tests pin the shipped models: unlit materials, one `stage_n` per rule stage, the dice face names, and the atlas budgets.

## 0.161.0 — Grand Allee's board and dice

**Added** (user, 2026-11-08: "remember this is the board layout", then "Yes, build this one")

- The board is a winding road of 40 six-metre fields through the town, not an oval. Hotels sit in its bends, a river runs under the road by the Bank and the Rathaus and through a pond in the park, and the sea lies along the north. It is our own path; the classic board's photo gave the qualities, not the shape. `tools/grand-allee-models/board_path.py` is the one source of the geometry. It checks that no hotel touches the road, the water or another hotel, and writes `layout.json` for the TV.
- `board.glb`: fields with colour inlays and icons per kind ("Bank" and "Rathaus" lettered), kerbs, plot edging, bridges at fields 1 and 21, our own Bank and Rathaus buildings, 70 trees. Light is baked in the hotels' evening look, and the GLB is unlit. 6 476 triangles, a 2048 × 1536 ground atlas and a 1024² parts atlas, 1.06 MB.
- `die-number.glb` (ivory, pips) and `die-permit.glb` (oak: three ticks, cross, gift, double), 188 triangles each, with `face_*` empties so the TV lands them on the thrown value.
- No visible coplanar overlaps on the board or the dice. The TV does not show the board yet; the TV scene is next.

## 0.160.0 — Grand Allee plays live in the room

**Added** (user, 2026-11-08: "start phase 4")

- `GameKind::GrandAllee`: Grand Allee is in the lobby for 2–8 players and plays from the phones. Each turn: roll (with the leisure wing offered first), walk, Rathaus offer, the guest pays, then the field's action (buy or force-buy a plot, permit die on a Baustelle, Freier Eingang, Gratis bauen). A 6 rolls again; the game ends at the round limit or with one player left, ranked by net worth.
- Every phone ask has a 20 s clock. On timeout, or 1.5 s after a player's phone drops, the house bot decides for them.
- Debts are settled by auction: sealed bids on every other phone at once for 15 s, ties to the bidder nearest after the seller, the bank pays its share when nobody bids. Bids are fixed steps (10–100 % of the value) until the phone gets its own controls.
- The TV shows a plain debug board (`TvGrandAllee.tsx`) until the 3D board lands. The Android TV games shelf lists the game.
- The live game and the simulator share one engine (`offers.rs`, `money.rs`). The simulator's output over 300 games is unchanged.

## 0.159.0 — Grand Allee's ten hotels as 3D models

**Added** (user, 2026-11-08: "we need the types from the original", "u can use blender when creating the 3d models")

- Ten world-themed hotels with our own names and designs — Lagune (South Seas), Kirschblüte (Japan), Fjordhus (Scandinavia), Hacienda Sol (Mexico), Riad Atlas (Morocco), Alpenrose (Alps), Maharadscha (India), Skyline (New York art deco, 40 m), Savanne (safari lodge), Belle Époque (Paris) — replace Bauherr's hotel names in the Grand Allee engine. None is a hotel of the classic board game.
- `crates/mediagram-game/tools/grand-allee-models/`: every hotel as a headless Blender 5.2 builder script, built stage by stage in the "Abendsonne" look (golden hour, matte, CC0 textures, owner colour on `tint_*` parts). `bake.py` bakes the light into one atlas per hotel and exports `client/public/grand-allee/<hotel>.glb` (unlit; a body and an owner-tint mesh per stage): about 28 k triangles and 4.2 MB for all ten.
- Checks that come with them: a TV-view render of every GLB, a count of the coplanar overlaps the board camera could see (211 in the first bake, 0 now), and a fingerprint of every part to prove a refactor changed no model. The game does not load the hotels yet (the TV board is the next phase).

## 0.158.0 — Grand Allee's rules engine and simulator

**Added** (user, 2026-11-08: "Bauherr is just a proof of concept state … no rules defined"; game renamed Grand Allee)

- `crates/mediagram-game/src/grand_allee/`: the rebuilt hotel game's rules as a pure engine for 2–8 players — a 40-field oval boulevard with ten own hotels on both sides of the road, the permit die, forced purchase of unbuilt plots at half price, debt auctions of whole properties, Rathaus entrances on passing, a 6 rolls again, the Bank stopping with two players left, round limit scored by net worth. Design: spieltisch `design/grand-allee-design.md`.
- `grand-allee-sim`: plays thousands of bot games (three styles) at the live game's timings and prints the design's acceptance metrics. It tuned the numbers: rates halved, 280 shared turns (35 rounds at 8 players), 37–40 min at 4–8 players. Report: `plans/261108-0455-grand-allee/reports/`.
- The live room still plays Bauherr until the TV and phones are rebuilt on the new engine.

## 0.159.1 — First update a tablet takes from the channel

- No code change: published so the Mi Pad 7, on 0.159.0 since 2026-11-08 with Play Protect's app scan off, proves it updates itself from the channel.

## 0.159.0 — Phones and tablets update from the channel too

**Changed** (user, 2026-11-08: "no i wanted to update through the channel"; chose turning off Play Protect's app scan over registering with Google or staying on adb)

- **Every release build updates itself**, not only on televisions: `UpdateModule` no longer asks `isTelevision`. A phone or tablet with Google Play needs "Scan apps with Play Protect" off once, because Play Protect blocks an app-driven update from a key it has never seen (spike 2026-10-02, even after "Install anyway"). Each device still takes this release once by adb (an older build has the television check compiled in) and allows "install unknown apps" for Mediagram, by `appops` or on the screen Android shows at the first update.

## 0.158.0 — The web player says what it is waiting for

**Added** (user, 2026-11-08: "the fetching poster progressbar is still missing and while the loading libary on startup can we show more detail information ?")

- **Artwork fetch progress on the web.** After a new index the server runs `mediagram posters`; open pages now see a hairline along the masthead's foot and a line under it: "Looking up titles · 212 of 640", then "Downloading artwork · … of … · about 3 min left", the same sentences as the phone and TV. `mediagram posters` prints `progress <step> <done> <total>` lines when `MEDIAGRAM_PROGRESS=lines` asks (at most four a second); the server forwards them as a `posters` event on `/api/events` and clears the bar when the run ends. An older `mediagram` ignores the variable and the fetch runs as before, without a bar.
- **Startup steps.** "Loading your library…" now names the wait: "Asking the server for the catalog…", "Downloading the catalog · 9.1 of 22.6 MB" with a bar, "Sorting 28,040 titles into shelves…", then "Reading profiles and watch state…". Compressed responses carry `x-decoded-length` so the bar knows the size the page actually reads.
- The terminal's own lookup line counts too: `looking up artwork 212/640 (33%) · eta …`.

## 0.157.0 — A curtain opens on the champions

**Changed** (user, 2026-11-08: "the initial model quality is very low and its replaced by a higher quality. if its takes a bit more time to load then add a curtain to hide and then we reveal the champions")

- The awards ceremony starts behind a red velvet curtain while the 3D avatars load, so the low-detail flat figures are never seen. It opens once every avatar is in, at the latest after 8 s (on the TV box all three arrived after 3.8–5.6 s), and draws aside in 1.6 s; the winner's `victory`, the other places' clips and the jingle start as it opens. A flat figure still stands in for an avatar that fails or arrives later.
- The curtain is drawn inside the ceremony's canvas and hidden once open: 43.6 fps on the box with it, as without.

## 0.156.1 — The avatars' TV-copy tool lives in the repo

**Changed** (game tools)

- **`crates/mediagram-game/tools/slim-avatar-for-tv.mjs`** makes an avatar's TV copy, `assets/game-night/avatars/<id>/<id>-tv.glb` (15k triangles, 1K KTX2 textures, every clip), which `render-avatar-images.mjs` reads. It lived only in the 3D-framework spike's folder outside the repo, now deleted. Run from here on the fox, it reproduces the existing copy byte for byte. It needs `toktx` (KTX-Software 4.4.2) on PATH, and the game client gains `@gltf-transform/cli` as a dev dependency for it.
- The spike's measurements and contact sheets sit beside its report, `plans/reports/benchmark-261105-1611-tv-box-3d-framework-spike-results/`.

## 0.156.0 — Game night reaches main, with controller apps for the phones

**Added** (user, 2026-11-07: "to have more control over the device. awake, vibration, drawing on device"; merged with everything else at "collect ALL really ALL worktree and merge them to main")

- Game night (quiz, poster guessing, Heimlauf, Mau-Mau, Schwimmen, Durak, Bauherr, avatars and the awards ceremony, entries 0.149.0–0.155.0 below) is on `main` for the first time.
- **Spieltisch**, a controller app for Android (`android/controller`, `com.mediagram.controller`) and for iPhone and iPad (`ios/controller`, built on Linux with xtool). It finds the TV on the Wi-Fi by itself and opens its phone page, keeps the screen on, and accepts only addresses on the home network. A QR scan is the fallback.
- The phone page vibrates inside the apps at four moments: your turn, buzzer accepted, wrong answer, game won. A screen the host re-sends does not buzz again. The page keeps the player's name, token and avatar in the app. Guests in a plain browser see no change.
- The TV announces game night on the local network (`_mediagram-game._tcp`, with the join URL) while it runs.
- Not yet walked on real devices: the controller apps and the announcement still owe the box, phone and iPad walk (`plans/261107-1322-controller-apps/phase-06-box-walk-docs-and-versioning.md`).

## 0.155.0 — A poster shelf for the games

**Added** (user, 2026-11-07: "lets add also a poster overview in the games section and then load the game"; posters and backdrops made by the user)

- Games on the TV opens a row of game posters over the focused game's backdrop, at the film rows' plate size. The host starts behind the shelf, so most of its start is over by the time a poster is picked.
- A poster opens the lobby with that game already set: the TV may now choose the game, as the leader's phone can (the kids lock still holds). Back goes game → lobby → shelf → out; the host keeps running on the shelf, so joined phones stay.
- Heimlauf has no art yet and Bauherr no poster yet (the delivered one was titled "Hotel"); both show their name on the shelf meanwhile.

**Changed** (user, 2026-11-07, after watching Bauherr's board on the TV: real mountains and rocks, a smaller plaza and a closer view, a warmer evening, nicer unbuilt lots, and "move slightly the camera to the current figure and zoom out the overview after the figure moves")

- Bauherr's town: mountains, hills and coast in real rock, scree and snow; a lower, warmer sun with a warm haze in the distance; a smaller plaza with bigger dice, so the road fills the view. A plot for sale is a meadow; a bought one is a building site behind the owner's fence and sign until its first stage rises.
- The camera leans toward the pawn whose turn it is, follows its walk, and eases back to the overview for the payment, the permit die and the entrance choice.
- The board starts in about 4 s instead of 6: its images are compressed GPU textures unpacked off the main thread, and the scene is built while they arrive. Fewer slow frames in play.

## 0.153.0 — Bauherr's town on the TV

**Added** (user, 2026-11-07: golden-hour light; "hotels fill the board", own landscape per hotel, winding road, different hotel types, hotels and their plots upgradable)

- Bauherr is played on a 3D town in the evening sun instead of the 2D plan: a winding road of 36 fields with a bridge, and eight hotels of their own kind, each in its own landscape (lake shore, forest, mountain, coast, spa park, city block, hilltop, chestnut garden). A plot shows a for-sale sign, then the owner's property lines and sign; every stage rises in a scaffold, and the last one lays out its pool, terrace, garden or deck on the plot. The owner's colour is on awnings, flags, lit name signs and entrance canopies. The dice roll on the plaza in front.
- The town is painted once on the build machine (`tools/bauherr-bake/`) and shipped as images, so the box only decodes them.

## 0.152.0 — Card games and Bauherr

**Added** (TV game night, user 2026-11-07: "lets start to build the card games and our hotel clone")

- A card table shared by three traditional games, one lobby entry each: **Mau-Mau** (2–8; 7 draws 2 and stacks, 8 skips, the Jack wishes a suit, a "Mau!" button with the second-to-last card or a penalty card; 32 cards up to 5 players, 52 above), **Schwimmen** (2–8; swap one or all, pass, knock, 31 ends the round, 30½ for three of a kind, three lives and one round swimming) and **Durak** (2–6; 36 cards, trump under the deck, throw-in by rank). Your hand is on your phone; the TV shows the table with Heimlauf's wood, music and sound settings.
- The table never gives a hand away: in Durak everyone with cards is asked whether to throw in, and in Mau-Mau a drawn card always offers *Spielen* or *Behalten*, whether it fits or not (user: hidden information over pace).
- The phone hand is bigger: cards fan over two rows instead of scrolling, and the table cards fill the space above them. At Schwimmen's reveal the TV shows each hand's value on its seat.
- **Bauherr**, an own hotel-building board game with Hotel's mechanics: buy plots, build with a permit die, place entrances, guests pay per night. 2–4 players, about 45–60 minutes on a round limit, richest by net worth wins. The phone shows your Taler and hotels on a new money sheet. The TV board is a plain 2D plan for now; a realistic 3D town is in its look test.

**Fixed**

- A phone that slept re-syncs its clock with the host at once, instead of having dead buttons for up to a minute.

## 0.151.0 — The avatars in their viewer's light

Numbered above main's 0.150.0, which went onto the TV box in between.

**Changed** (TV game night, user on 0.149.4: "this is cheap", "use the originals", "we don't need reflection")

- The podium avatars are lit like the viewer they were approved in: model-viewer's neutral studio environment (three's RoomEnvironment) at exposure 1.1, diffuse only, with no reflections or highlights. It is still baked once into a light picture that each pixel looks up.
- Why not the untouched Meshy files, measured on the box with three avatars: with reflections 14 fps. Without reflections 17–20 fps, at 4K or 2K alike: their thousands of scattered texture pieces are what this GPU samples slowly, and they cause the seam scratches. The same colours and normal maps from the 4K files, re-laid into fewer pieces, run at ~42 fps.

## 0.150.2 — A set removed on one uploader no longer comes back from another

**Fixed** (uploader)

- **A pull drops local sets that another machine removed.** `remove` deletes a set's messages and its rows on the machine that runs it. Every other uploader kept the rows, and the merge before its next publish took them for sets it had uploaded and not yet published. So that publish listed the removed title again. On 2026-11-07 this put Roseanne in the library twice: 221 re-encoded episodes, plus the 198 originals they had replaced.
- **What happens now:** every pull, and so every publish, asks the channel about the sets only this machine has. A set none of whose part messages are left in the channel is dropped from the local index, with its parts and assets. The pull says `dropped N local set(s) removed from the channel elsewhere`, and `--dry-run` says `would drop`.
- **When it keeps a set:** the check is one-sided, because it deletes rows. A set with any part still posted, a part with no message recorded, or a part in another chat is kept. So is a set still uploading. If the lookup fails, the pull stops instead of dropping anything.

## 0.150.1 — The fetch's progress shows, and Update no longer freezes the screen

**Fixed** (Android TV, tablet and phone)

- **The app read the channel and fetched artwork on the screen's own thread.** The core does its database and disk work inside those calls. On the TV box, Update froze the picture for 2.5 s while reading the channel and for 8.7 s while fetching (`Skipped 514 frames`). The screen sat on "Fetching details and artwork…", and the 0.147.0 progress poll could not run beside it. Both calls now run on a background thread, like the rest of the catalog's reads.

## 0.149.4 — Studio-lit avatars

**Changed** (TV game night, user: "still bad quality", on asking what: "flat, cheap look" and "blurry or soft")

- The podium avatars look like glossy vinyl toys instead of matte clay. This replaces the matte look chosen on 2026-11-05 for speed. The set's lights and a soft studio environment are rendered once onto a sphere as the ceremony camera sees it: one picture of the diffuse light and one of the highlights. Each avatar pixel then looks both up by its surface direction. It matches real physically based shading, which ran at 24.8 fps on the box.
- The avatars are drawn front faces only. Meshy marks them double-sided, but on all 22 the back faces are never seen, capes and hoods included.
- Full resolution holds 42–43 fps on the box with three avatars, so it no longer drops to a lower one. The step-down now leaves out the slowest tenth of each 90-frame window; one texture upload or garbage collection used to lower the resolution without cause.

## 0.149.3 — Full-detail avatars on a smaller stage

**Changed** (TV game night, user: "only below 30 fps is not acceptable", then "reduce also the size of the characters and stage")

- Quality first, with 30 fps as the floor (0.149.2 had aimed at 60). The podium avatars keep all ~51k triangles and get their normal maps back (fabric folds, fur relief), baked onto the new charts from the 4K masters. Each normal is turned from the old chart's surface frame into the new one's, so the lighting matches the original. Colour 2048, normal map 1024: 40 MB for all 22.
- The camera stands further back: the winner and its block fill about two thirds of the band's height instead of all of it.
- The canvas draws at full resolution with MSAA: 36.4 fps on the box with three avatars. It steps down only if 90 frames average under ~32 fps.

**Fixed**

- An arriving avatar joins the scene only after its shaders are compiled; drawn while compiling, a frame blocked on it.
- The first frame no longer counts as a 0.1 s one in the frame-rate average that sets the resolution.

## 0.149.2 — Clean, sharp podium avatars

**Fixed** (TV game night, on the box after 0.149.1: "the avatars are still bad quality")

- No more white scratches along the avatars' seams. Meshy packs each colour map into thousands of tiny islands edge to edge, and every smaller mip level blended neighbouring islands. The ceremony tool now re-unwraps each simplified avatar with xatlas into fewer charts with gaps between them and bakes the colour onto them from the 4K master map (`tools/rebake-texture-atlas.mjs`).
- No more blur. The canvas draws at 1.5 device pixels per CSS pixel with MSAA and never drops below 1.25; the adaptive scale used to fall to 1, a quarter of the screen's pixels. Measured on the box with three 30k-triangle avatars: 59.5 fps at 1.5. At 2 it fell to 51 fps with MSAA, and without MSAA the edges crawled.
- The avatars face the room. They idle on `Idle_15` instead of Meshy's `Idle`, which turns the body by up to 81°: a third place stood side-on or with its back to the room. The per-frame turn-back is gone; it slid the feet around.
- 22 avatars, 31.6 MB.

## 0.149.1 — A ceremony worth watching

**Changed** (TV game night, after the first look on the box: "the avatars at the ceremony are in a bad quality", the winner sound "sad")

- The podium avatars are cut from the 2K game copies at 30k of their ~51k triangles with a 2048 WebP colour map (33 MB for all 22) instead of the 15k-triangle TV copies, whose compressed colours blotched and whose faces looked faceted close up. The full 51k dropped the box to ~43 fps, and the canvas scales its resolution down when frames run slow.
- They stand about twice as tall (lower blocks, the camera closer), lit by a key, a fill and a light from behind, and always face the room: some animations turned an avatar away, so it is turned back as it plays.
- The winner gets a rising fanfare with applause (a classic fanfare lick with clapping and cheering mixed in) instead of the falling sax jingle, on the race board and at the ceremony alike.

**Fixed**

- The quiz and poster ceremonies no longer redraw the whole page every frame; the first 3D avatar no longer stalls a frame (its shaders are compiled before it shows); leaving during loading builds nothing; Heimlauf plays its winner sound once; tied players share a place on the podium; a phone joining late no longer restarts the ceremony; a release refuses to build without the 22 ceremony avatars.

## 0.149.0 — Game night: party games on the TV box, Heimlauf, avatars and an awards ceremony

Built on the game-night branch as 0.143.0–0.146.2 and only ever sideloaded to the TV box; numbered 0.149.0 when main's 0.147.0 and 0.148.0 were merged in. The branch's entries follow as they were.

### Awards ceremony after every game

- When a game ends, the top three stand on a podium as their animated 3D avatars (the winner celebrates, second cheers, third shrugs), with confetti and the winner jingle, and everyone's points run in a strip below. Until a 3D avatar has loaded its flat figure stands in.
- The 22 ceremony avatars (five animations each, meshopt-compressed, 26 MB) ship once inside the app; the TV app's WebView hands them to the game page.

### Players switch off their phone's screen lock themselves (branch 0.146.2)

*Changed*

- The hidden keep-awake clip from 0.146.1 did not keep phones on in practice, so it is gone again. The phone lobby now says it plainly: switch off the automatic screen lock for the game night, or the phone goes dark mid-game.

### Phones stay awake and go fullscreen during game night (branch 0.146.1)

*Added*

- The phone goes fullscreen on the join tap (no address bar, no status bar); a phone that left fullscreen is back on its next tap, and one that rejoined its seat by itself on its first. iPhones cannot put a web page fullscreen, so nothing changes there.

*Fixed*

- Phones went dark in the middle of a game. The page is plain LAN HTTP, so the Wake Lock API is missing, and the NoSleep library's fallback video was never part of the page, which Chrome on Android needs before it keeps the screen on. The phone page now loops its own tiny silent clip full-screen behind its content (in the page colour, nearly transparent), and also when a phone rejoins its seat by itself, not only after typing the name. NoSleep is gone.

### Avatars for every player, and TV settings for sound and figures (branch 0.146.0)

*Added* (Android TV game night)

- **Pick an avatar on your phone** in the lobby: 22 characters (fox, panda, witch, yeti, granny, …), first come, first served. Whoever does not pick gets a free one, and the phone remembers yours for the next game night.
- **The avatar's head replaces the initial** everywhere a player is shown: the TV lobby, the board's name tags, the scoreboards, the ranking and the phone.
- **Settings on the TV, with the remote**: *Ton* on/off, *Musik* and *Effekte* each in 10 steps, and *Spielfiguren* — the wooden pawns or each player's avatar standing on the board. In the lobby through *Einstellungen* next to the start button; during Heimlauf OK opens them over the board and the game runs on. Back closes the panel first. The TV keeps them for the next game night.

### The Wilhelm scream for a thrown-out piece (branch 0.145.3)

*Changed*

- When a piece is thrown out, the classic Wilhelm scream plays while it flies home, after the wooden thunk, instead of the falling pizzicato.

### Heimlauf's hop knocks land with the pawn, the first one too (branch 0.145.2)

*Fixed*

- The knocks were still behind on the TV box: its WebView takes ~370 ms (±50) from starting a sound to the speaker, longer than the first hop takes, so the first knock of a move could only come late or be dropped. A move now starts 200 ms after it is decided, which gives the TV time to start every knock early enough, and the TV smooths the speaker delay over frames instead of trusting one jittery reading.

### Heimlauf's hop knocks land with the pawn (branch 0.145.1)

*Fixed*

- The knock for each pawn hop came late on the TV box: its audio output buffers about 128 ms. Sounds are now timed by the speaker's own clock, so they are heard as the pawn lands.

### Heimlauf sounds like a game evening (branch 0.145.0)

*Added* (Android TV game night)

- **Sound on the Heimlauf board**, from the TV: quiet cozy background music (two tracks taking turns), the die clattering as it lands, a wooden knock for every step a pawn hops, a thunk and a falling pizzicato when someone is thrown out, a rising one when a piece reaches its goal, and a saxophone jingle for the winner while the music fades. Phones stay silent.
- All sounds are CC0: Kenney's Casino Audio, Impact Sounds and Music Jingles; the music is "Apple Cider" (Zane Little Music) and "Cozy Puzzle In-Game 2" (MintoDog) from OpenGameArt.

### Heimlauf: a race board game for game night (branch 0.144.0)

*Added* (Android TV game night)

- **Heimlauf**, the third game in the lobby: the classic cross-and-circle race for 2–4 players, four pieces each. The TV shows a wooden board on a table in 3D; on your turn your phone shows *Würfeln*, the die rolls across the table, and when more than one move is possible your phone offers them as coloured buttons while the TV rings the matching pieces in the same colours and shapes.
- Classic rules: a 6 brings a piece out and rolls again, the start field must be cleared, landing on an opponent sends it home, the goal needs an exact count, three tries for a 6 when nothing can move. The first with all four home wins.
- A phone that drops out does not stall the table: its turns play themselves.

*Changed*

- A choice on the phone can be untimed: no clock, no countdown bar (the race game's buttons wait for you). A single button or a pair now fill the button area instead of leaving empty cells.

### Game night on the TV box (branch 0.143.0)

*Added* (Android TV, new `mediagram-game` crate)

- **Party games on the TV box**: a *Games* entry on the television rail starts a game night. Phones on the same Wi-Fi scan the QR code, type a name and join, up to 8, with nothing to install. The first to join starts and picks the game; a phone that sleeps rejoins its seat.
- **Buzzer-Quiz**: 8 questions, four answers on every phone at once, 1000 down to 500 points by speed. *Filme* asks about the library (a still, the year, the director, the cast), *Allgemein* draws on 311 German questions with their sources, *Gemischt* alternates.
- **Poster-Raten**: 10 posters, pixelated and sharper every 2 s; the first right tap wins 1000 down to 500, a wrong tap only sits that player out. Posters use TMDB's textless artwork when it has one.
- **Nur für Kinder**: on a kids profile it is on at that profile's own limit and locked; on a grown-up profile it starts off and means FSK 12. Every answer, wrong option and image is then a kid-safe title; a series counts only when all its episodes are.
- A game night writes nothing to any profile: no history, positions, stats or daily limit. Leaving the screen, or the app going to the background, ends the night.

*Changed*

- Television only by design; the web player does not host a night (`docs/system-architecture.md`, "Game night").

## 0.148.0 — A Deinterlace switch for combed old TV shows

**Added** (web player, Android TV, tablet and phone)

- **Framing → Deinterlace**:
  - **Why:** some DVD rips are field-interlaced video flagged progressive. Roseanne S02–S09 is one: a German PAL release. No player ever deinterlaces such a file. The box's Realtek decoder logs `nEnableDeInterlace:0 interlace:0`, browsers never do it, and every movement shows comb lines.
  - **The switch:** the Framing menu on every surface now ends in an on/off "Deinterlace" row. It is remembered per show under the shared `deinterlace` preference, so turning it on on the TV turns it on for the web as well.
  - **The filter:** a single-frame comb filter on the GPU, with the same maths in WebGL and in a media3 GL effect. Where a line sticks out from both neighbours the same way, it becomes their average; elsewhere it is left alone. Still areas keep their full sharpness and the frame rate is unchanged.
  - **Limits:** it is not as good as re-encoding with bwdif, which is what was done for Roseanne itself. It is not offered for HDR titles.
- **Android plays a filtered title through its own video renderer.** media3 builds an effects graph in a renderer the first time it is enabled with effects and never drops it. A second renderer that only effects titles may claim is what keeps every other title, 4K and HDR included, on the direct path after a filtered one. Turning the switch on mid-title re-buffers at the current position. The debug sharpening property (`debug.mediagram.videofilter`) uses the same renderer. Known limit: media3's GL output draws darker than the direct path. The sharpening spike measured 3.6% on the box, and the emulator's software GPU about 8%. Only a title with the switch on pays it. Checked on the Google TV emulator with Roseanne S3E5: the route switched, the shader compiled and drew, and comb lines on a moving head were gone.
- **Web subtitles while the filter is on**: the canvas covers the video's native cues. A layer above it shows the active cues instead, styled by the same size and backing rule as `::cue`.

## 0.147.0 — The artwork fetch says how far it has got

**Added** (Android TV, tablet and phone)

- **"Downloading artwork · 480 of 1290 · about 4 min left"**: a first fetch on a new device takes minutes, and the TV said only "Fetching details and artwork…" the whole time, so a viewer could not tell whether it was working or how long it would take. The core now counts its three walks — looking up each title, downloading each image, saving each description — and the TV names the step, its count and the time its own pace leaves, with a bar under the line that fills. The phone and tablet's bar above the shelves fills the same way, and their Update item gives the same sentence. The estimate waits until a step has done a few items and run a few seconds, because the first requests carry the connection's setup. The web player fetches its artwork on the server, where no viewer waits on it, so it has nothing to match.

## 0.142.2 — Measuring a file's end reads only its last frames

**Fixed** (uploader)

- **The end-of-file read from 0.142.1 starts at the container's end**, not a minute before it: ffprobe seeks back to the last keyframe on its own, so only the final frames are read, which matters for a file probed over the network. If that read fails, the container's duration stands instead of the whole probe failing.

## 0.142.1 — A file whose tracks carry no length is measured, not guessed

**Fixed** (uploader)

- **Where no video or audio track declares a length, `prepare` reads the last frames** instead of falling back to the container's duration, which also counts subtitles left running past the end. The Expanse S05E03's picture and sound end at 3117.1 s, but its subtitles, and so its container, at 3118.5 s; a faithful MP4 looked 1.4 s short and was rejected. ffprobe reads the last minute's packets (0.1 s on that file), only for files that need it.

## 0.142.0 — The ⓘ overlay names what is playing

**Added** (web player, phone, tablet, TV)

- **A `title` row heads the playback statistics**: show · episode · title, as the top bar names it (`titleLine`), so a screenshot of the numbers says whose they are. Android's rows come from the one `playbackStats` list, so phone, tablet and TV gain it together; on the web the overlay now wraps a long title instead of stretching across the picture.

**Fixed** (web player)

- **A title opened by hand starts itself once it holds a minute**, as on Android: it warms up under the leader ("Warming up · 0:42 of 1:00") and plays once the minute is held, the browser stops loading, or 45 s pass. Before, only the next episode did; anything opened from a shelf sat paused at a full buffer until the viewer pressed play. Pressing play still skips the wait, and a watch-together session still starts the picture itself.

**Fixed** (phone, tablet, TV)

- **The cold start's countdown no longer freezes while the library loads**: grouping and sorting twenty thousand sets into shelves ran on the main thread and held every frame for most of a second. `CatalogViewModel` builds the shelves, and every profile's projection of them, on a background dispatcher (`shelving`); tests pass their own main so they still advance it.

**Fixed** (uploader)

- **A removed set stays removed when the channel index is merged**: Telegram answers a deleted channel message with `messageEmpty`, which grammers returns as a message of the channel asked about, so `fetch_messages` counted it as present. `pull-index` and every publish then took the removed set back from the channel, and `verify` saw a part with no document instead of a missing one. Deleted messages are now dropped where they are fetched. Found when TNG S6E8's out-of-sync copy, removed and replaced, came back in the 20:09 channel index.
- **`prepare --mp4 --replace` names the result `.mp4`**: it wrote MP4 bytes back under the source's `.mkv` name, and since the container is read from the extension, the upload would have captioned and served the file as Matroska. The replacement now lands beside the source as `.mp4` and the `.mkv` goes once it has passed every check; an `.mp4` already there, perhaps another version of the same title, is left alone along with its `.mkv`. Found preparing the bytefortress staging folder, which used `--out <same folder> --delete-source` instead.
- **`add-show` reads an episode code joined to the name by hyphens** (`tvr-marco-polo-s02e07-1080p.mp4`): the file-name grammar took only a space, a dot or ` - ` before `sNNeNN`, so whole seasons were reported as "no episodes" — and that report exits 0. Found on Marco Polo and Super Happy Magic Forest (73 files).
- **`prepare` measures how long the picture and sound run**, not the container: Matroska's duration also counts a subtitle cue left running past the last frame, so a faithful MP4 of The Capture S01E05 looked 3 s short and was rejected. Each video and audio track's own length is read (MP4's stream duration, Matroska's `DURATION` tag), the container's only where none says.
- **`prepare --mp4` converts Dolby Atmos audio**: it decodes as 5.1.2 (or 7.1.4), which ffmpeg's AAC encoder refuses outright instead of converting, so a film whose German track was Atmos could not be prepared at all. The encoder is now offered the layouts it takes, and ffmpeg folds the height channels into 5.1 or 7.1. Stereo, 5.1 and 7.1 come out as before; a 5.1 with side surrounds is now labelled back surrounds, which AAC cannot tell apart anyway. Found on One Battle After Another.

## 0.141.1 — The next episode starts on the web without the long wait

**Fixed** (web player)

- **The countdown's next episode starts in seconds, not 45**: it waited for a minute of buffer, which a paused video played directly never gets — Chrome loads a few seconds and stops — so "Warming up · 0:15 of 1:00" sat still until the 45 s patience ran out. The wait now also ends once the browser has stopped loading with something held, the rule Android's warm-up already had. A conversion still waits for its minute.

## 0.141.0 — Search finds a title by its original name

**Fixed** (web player, Android tablet, phone and TV)

- **"point" finds Point Break**: the library knows a title by its German name only, so a film or a show was not found by the name it was released under ("point" found Match Point but not Gefährliche Brandung; "murder" missed Mord ist ihr Hobby). Search now also matches TMDB's original title, a film's as its title and an episode's show's as its show.

**Changed** (index schema v14, uploader)

- `shows.original_title` holds TMDB's `original_title` / `original_name`, filled from the cached details payload on the next `metadata` run (no TMDB requests) and merged between machines like every other `shows` column. An uploader older than 0.141.0 refuses to pull a v14 channel index, so the other uploading machine must be reinstalled before its next upload publishes. Players on older builds read the v14 index and ignore the new column.

## 0.140.2 — Episodes keep their own numbers

**Fixed** (Android, tablet, phone and TV)

- **A missing episode no longer renumbers the rest**: a season's episode list counted its rows, so a season without E02 called E03 "2". Each row now shows the set's own number (`4-5` for a double episode), as the web player's `episodeLabel` does; only a set with no number at all falls back to its place in the list.

## 0.140.1 — Ambient keeps its glow off the backdrops

**Fixed** (Android, Ambient)

- **No dark box around a backdrop**: on title pages and department headers (tablet, phone and TV) the glow used to run right up to the art's faded edge and stop there in a hard line. The glow is now cut away around each backdrop and fades back in over 96dp, so it never meets the art at an edge and never shows over the picture. The art itself is unchanged; every other style is untouched.

## 0.140.0 — Ambient on the tablet, season covers on TV

**Added**

- **Ambient on the tablet and phone** (Settings → Appearance → Artwork → Ambient): rounded cards and the drifting glow, in a title's or a show's own colour on its page, and on Home and the shelves in the colour of the row scrolled to (its first poster on screen). The glow and the colour pick are one shared engine with the TV's. Television keeps Ambient as a style and leaves it out of its Artwork list.

**Fixed** (Android TV)

- **A title opened from another's page glows in its own colour** (Ambient), not the first title's: the colour was kept with the page rather than with its picture.
- **Season cards show each season's own cover** (the TMDB season poster the library already carried), at a poster's proportions. A season without one shows the show's poster with its number over it.

## 0.139.1 — Ambient glows in colour

**Changed** (Android TV, Ambient style)

- **The glow takes the poster's strongest colour**, not its average: the average of a poster in red and blue came out grey and read as a pale patch on the box. A black-and-white poster still glows grey.
- **Four smaller blobs with soft edges** drift a little livelier and merge as they pass, instead of one large round glow; fainter overall.

## 0.139.0 — TV menu panel, season cards, a storage page, even cards

**Added** (Android TV, each chosen by the user from mockups; the web has none of these)

- **The avatar opens a menu panel** under it, over the page it was opened from (dimmed behind it), in the rail's look: who is watching with Switch profile, then Update library (with why it waits), TMDB key…, Preloads with its count, and Start over apart at the foot, each with a line icon. Back closes it and puts the remote back on the avatar; the page keeps its place. Back from the TMDB key screen lands on the avatar too.
- **Season cards on a show's page** in place of the season chips: the show's art with the season's number over it, its watched share as a rule along the foot, "Season 2 · eight episodes" and how many are watched under it; the season showing is underlined.
- **Settings → Storage** shows how much is held as a gauge, the budget as one stepper (Left/Right), and each place as a card with its free space, instead of radio lists.
- **Ambient, a fourth TV style** (Settings → Appearance), to try beside mediagram: mediagram's layout and type with rounded cards, a focus border in the focused poster's own colour, and soft blobs drifting behind the page like a lava lamp's in that colour, easing to the next poster's as the remote moves. The colour is the poster's strongest (its most vivid family of hue, from a few dozen pixels), lifted so dark posters still glow, and kept; a black-and-white poster glows grey. Four small blobs with soft edges, merging as they pass. A fragment shader on Android 13 and later (the box runs 14), one still glow before that; drawn in its own layer, so it never redraws the page.

**Fixed** (Android TV)

- **Every card in a row or wall stands as tall as the rest**: the name keeps room for two lines, the info line stays when empty, and the offline badge sits on the poster's corner across from the watched tick (the web sets it under the text, where its boxless plates hide the difference). "Mark finished" lines up again under Continue.
- **Rows of posters end on a whole poster** rather than half of the next one at the right edge.

## 0.138.3 — one frame for every TV page

**Fixed** (Android TV)

- **The rail and the departments bar stay on every page**, as the web player's shell frames every page. Before, only Home, the departments and My List/Continue had them; a title, a show, a person, a genre, Latest, search and the rest dropped both, and their content jumped 44dp left and 57dp up. On those pages Up reaches the bar, Left reaches the rail, and Back closes the page from any of the three. A show lights its department's pill, a franchise or a list Collections, and Latest, Genres and Stats their rail row, as the web's do. A pill or a My List, Continue, Latest, Genres or Stats row goes back to the catalogue and opens there, with the remote on that pill; Back then walks the catalogue's own way (pill, rail), not back to the page, where the web's Back would return to it. The bar's Search on the search page puts the remote back in its field instead of opening a second search. Settings and the player keep the whole screen.
- **A title's or a show's page spaces itself as the web's does**: the art runs under the bar, and the gaps from spread to tabs, tabs to panel and season picker to episodes are the web's. Episodes and lessons are ruled rows, at least 56px of the web's tall, with no gap between them; their words start on the page's edge (the web's are 8px in), so Left from one still reaches the rail. Moving down to the tab row stops it just under the bar.
- **The department pages start their words once, at the page's edge.** The hero's words stood two gutters in on Movies, Documentaries and Collections and three on Shows and Anime, with the rows below at two. The art now runs edge to edge and up under the bar, as on Home. The Continue rows there take the web's row gaps. Shows' last wall is "All shows" ("All courses"), with the web's gaps.
- Both kinds of shelf heading draw the same 1dp rule.

## 0.138.2 — the TV home's features in the web's three columns

**Fixed** (Android TV)

- **Home's three feature cards sit side by side**, as the web player sets them at the TV's width, instead of one full-width card over a pair (the tablet's layout below 1180px). The titles take the web's sizes, a short rule sits under each title, the art is cropped where the web crops it, and long titles and taglines are no longer cut off.
- **Down from the cover reaches a live watch-together invite** again: with the narrower cards, Down from Watch landed on the first card instead.

## 0.138.1 — playback before preload, warm-up and download facts

**Fixed** (Android phone, tablet and TV)

- **An episode no longer starves while the next one preloads.** The next-episode preload fetched beside playback at full speed: on the TV box, Immer wieder Jim S1E1 (15 Mbit/s) got 9.9 Mbit/s while S1E2 downloaded at 11.6, and stalled over and over. A preload fetch now waits while any playback fetch is running, as the web server's preload already did.

**Added**

- **Warming up** (Android). Every title opened starts paused and plays once its buffer is full (about 50 s, or after 45 s at most), with the leader and "Warming up · 0:12 of 0:50" on the stage. Pressing play starts at once. Not in watch together. The web says the same while an unattended next episode waits for its buffer.
- **The seek bar shows the buffer** (Android phone and TV), a dimmer band from the playhead to where the buffer reaches, as the web's bar already did.
- **ⓘ says what is downloading** (web player, Android phone, tablet and TV): `network` (the rate playback is arriving at and fetches in flight, or idle), `on disk` (how much of the title is held) and `next` (the episode preloading, how far, and "waiting for playback" while it holds off).

## 0.137.0 — cast to the TV

**Added** (web player, Android phone, tablet and TV)

- **Play on TV.** On a title page, beside Play/Resume, and in the player, beside Watch together. The TV plays the title in Mediagram (4K, HDR and Dolby Vision, decoded by the box) and this device becomes a remote: play/pause, seek, -10/+10 s, speed, Next episode, Subtitles & audio and Stop. Moving what is already playing continues at the same second. The TV plays as the caster's profile, so their progress, Continue and a kid's age and daily limits apply, and it returns to its own Home afterwards.
- **A busy TV asks first.** "The TV is playing *X*. Replace it?" before anything is replaced; "Mediagram isn't open on the TV" after 5 s when nothing answers.
- **The bar.** Backing out of the remote leaves the cast playing and a bar, **Playing on TV · Title**, on every phone, tablet and web player of the household. Tapping it opens the remote.
- **Only TVs in your household.** A device offers a cast only after it has joined a household, and only a TV of that household answers; a TV in another household ignores the offer and shows no bar or Join for it.
- **Pause and subtitles from the remote.** Pausing on either side shows on the other ("Paused on TV", "Paused by Tablet"), and a subtitle or audio choice on the remote is applied on the TV, and the other way round.
- **Back on the TV ends it.** The remote says "Stopped on the TV"; Stop on the remote closes the TV's player.
- **This device plays it (Android phone and tablet).** Play on TV also asks whether the TV plays it or this device does. For a TV without the box, connect it from Android's Cast screen; the player then puts the video on it (at most 1080p, no HDR) and the device shows the remote. If the connection drops, the video comes back to the device, paused.

**Changed** (format)

- Watch together's message is `#mlib-together v=2`: members gain `remote` and the session a `cast` object (including `cast.household`). Readers accept `v=1` and `v=2`; writers write `v=2`, so a screen on an older release does not see sessions, and all three surfaces ship together (`docs/mlib-spec.md` §7b).

**Not in this release**

- AirPlay from the web player in Safari. It needs an Apple device to probe and is deferred.

## 0.136.2 — profiles and households polish

**Fixed** (web player, Android phone, tablet and TV)

- **Join a household says "No household can be joined from here."** when no other household has anyone with a PIN to let the device in, instead of a heading over an empty row of buttons.
- **Web: Manage profiles asks who you are again** once you have been moved to another household on another device, instead of keeping your PIN and showing that household's people here — as the Android app already did.
- **Android: a household join with nobody chosen says when reading the households after it failed**, and asks again, instead of closing its PIN prompt without a word.
- **TV: the remote stays on the bar** when a household leaves Join a household's list meanwhile, instead of being pulled back into the list.
- **TV: Join a household opens only when pressed.** Closed because a grown-up came back to this household, it no longer reopens by itself when they leave again.

**Changed** (nothing a viewer sees)

- The core's log names the household when giving an admin to one that is gone.

## 0.136.1 — households on Android, fixes

**Fixed** (Android phone, tablet and TV)

- **The owner's Households part over the picker asks the owner's PIN.** After the owner had been watching, Switch profile then Manage profiles showed the part open to whoever came to the picker, and the TV opened it without the PIN. It now opens at once only for the owner chosen on the device, as on the web.
- **A fresh device on a one-household install no longer flashes Join a household** while the households are read again after its first sync round.
- **A household switch that took closes its PIN prompt** when only the households re-read after it failed, instead of saying the switch did not go through.
- **TV: back from Switch household lands on Manage profiles** when the This device row has gone meanwhile, instead of on nothing.
- **The owner's changes for a grown-up who has gone since say so** ("That profile is not here any more.") instead of doing nothing; on TV the step no longer waits forever.

## 0.136.0 — households on Android

**Added** (Android phone, tablet and TV)

- **A phone, tablet or TV joins one household**, as a browser does: with more than one household, a device that hasn't joined asks **Join a household** (the households by name, then that household's admin's PIN or the owner's) and its "Who's watching?" lists only that household's profiles. A device that chose someone before stays in that profile's household; while only one household exists nothing is asked. Households nobody could let a device into are not offered, and a device whose household has no grown-up left is offered the others.
- **Settings → Profiles → This device · Switch household**, for anyone but a kid, while more than one household exists.
- **The owner's Households part**, as on the web: every household with its admin and member count; create one (with a new grown-up, or a grown-up who moves in with their kids), rename, change who runs it, move a grown-up here, use it on this device, delete an empty one (never Home). The owner's PIN is asked once per visit and dropped on leaving, including from the picker's Manage profiles.
- **The owner's Manage profiles lists every household's profiles**, grouped under each household's name, with Reset PIN, Remove, Sections and a kid's limits — as on the web.
- **Sync keeps a renamed profile as one person** on Android too (the core understands the web's rename keys), ready for the Rename button.

**Fixed**

- A device whose chosen profile was left behind by a household switch shows the picker instead of waiting.

## 0.135.0 — sync keeps a renamed profile as one person

**Changed** (web player, Android phone, tablet and TV; nothing a viewer sees)

- **A profile renamed on one device stays one person on every device**, with its history, lists, PIN, limits and household, instead of turning up as a second profile under the new name. The sync carries when a profile took its name and the names it had before; a device takes a rename in by renaming its own row, and two rows it holds for one person are folded into the older.
- **A name a profile had before stays taken on this install**, as a current one is: a new profile may not take it.
- Nothing renames a profile yet. That comes once every device runs this version: an older one shows both names until it updates, and stops syncing until then if the renamed person has a list.

## 0.134.0 — the owner manages every profile

**Added** (web player; the Android core and app follow the same rule, its Manage screen follows with the Android households work)

- **The owner manages profiles in every household.** In Settings → Profiles → Manage profiles, as the owner, every household's profiles are listed, grouped under the household's name (this device's first), each with Reset PIN, Remove and Sections — and a kid's age and daily limit. A household's admin can now have sections hidden, by the owner only; the owner never has any hidden. Inside the owner's own household the rules are as before (another parent's kid stays theirs). Add a grown-up / Add a kid still add to this device's household; the Households part creates profiles elsewhere.
- Anyone else's Manage profiles is unchanged.

## 0.133.0 — set sections from Android

**Added** (Android phone, tablet and TV)

- **Sections per profile on Android**, as on the web player: in Settings → Profiles → Manage profiles every profile you manage has a Sections row (Movies, Series, Anime, Documentaries, Tutorials). A section the profile sees is a quiet chip; a hidden one is filled and struck through. On the TV, a row's Sections opens a step like Daily limit, and focus stays on the chip just pressed.
- The switches hold until the answer comes, so a quick second press can't undo the first; a refusal frees them and, on the TV, says why in the step.
- **Everyone here** says what each profile hides ("· hides Anime"), as on the web.

## 0.132.0 — hide sections from a profile

**Added** (web player; Android already hides them, its switches follow)

- **Sections per profile.** In Settings → Profiles → Manage profiles, every profile you manage has a **Sections** row: Movies, Series, Anime, Documentaries, Tutorials. A household's admin sets them for its grown-ups, a kid's parent for that kid; whoever runs a household always sees everything. A section the profile sees is a quiet outlined chip; a hidden one is filled and struck through.
- **A hidden section is gone for that profile**: its menu link and masthead count, its shelves and pages, and its titles in Home, Continue, My List, search, Latest, Genres, collections, next-up and the "Add titles" picker. A link to it says only "No anime yet." It works with the kids' age limit, not instead of it.
- **Everyone here** says what each profile hides ("· hides Anime").
- It is a household rule, not a lock, like the kids' age limit: the server still serves any title asked for by id, and stats count the whole library.

## 0.131.0 — households

**Added** (web player; the Android core carries them, its screens follow)

- **Households.** One install can be shared by more than one household; each sees only its own profiles: its picker, its "Everyone here", its Manage profiles. The four profiles that existed are the first household, **Home**, run by the owner (the install's first admin). It is a household rule, not real separation: everyone shares the same library and server.
- **The owner sets households up** from Settings → Profiles → Households: create one (with a new grown-up who runs it, or an existing grown-up who moves in with their kids), rename it, change who runs it, move a grown-up and their kids to another, and delete an empty one (never Home). Every action asks the owner's PIN once per visit. Anyone else sees an Owner button that asks it.
- **A browser joins one household**, once, with that household's admin's PIN or the owner's: "Join a household" on the picker when there is more than one, and "This device · Switch household" on the Profiles page. A browser that chose someone before stays in that profile's household; while only Home exists nothing changes and nothing is asked.
- **Profile names stay unique across the whole install** ("That name is already used on this install"); household names are unique among the live ones.
- Households and each profile's household travel in the state sync (stamped, newest wins). The Android core already stores, merges and imports them, so phones and TVs keep them; Android apps installed today keep showing every profile until the Android screens ship.

## 0.130.1 — Preloads stays reachable

**Changed** (Android phone, tablet and TV)

- **"Preloads" stays in the menu while anything is preloaded on this device**, not only while something is queued, so finished films and episodes can always be found and removed under "On this device". The number beside it still counts the queue; with nothing queued the entry reads plain "Preloads". A kid gets no entry for a title its profile hides.

## 0.130.0 — preload an episode, and see how much of it is held

**Added** (Android phone, tablet and TV)

- **Every episode on a show page has a Preload control**, the same one a film page has: the same queue, budget and words. On the TV the row still plays on OK; Right moves onto its control.
- **Every episode row shows how much of it is on this device**, whatever put it there (a preload, the next-episode preloader, or watching): "42%" beside the control, live while it preloads, the held badge at 100%, nothing at 0%. A queued row shows its own share, never another episode's.
- **A finished episode is listed under Preloads → On this device** as "Show · S1E4", removable there like a film; the queue names episodes the same way. TalkBack says "episode", not "film".

## 0.129.0 — one Profiles page

**Changed** (web player, Android phone, tablet and TV)

- **Profiles live on one page.** Settings → Profile and Settings → Profiles, and the picker's separate Manage profiles screen, are one **Profiles** page: who is watching (with Switch profile and your subtitle language), then everyone here, then Manage profiles. A kid sees only the first part. The picker only chooses now; its "Manage profiles" opens the same page with nobody chosen. Every visit still asks who you are and that grown-up's PIN, and leaving drops it. On the TV, Manage profiles opens the TV's own Manage screen from a row on the page.
- On Android the Settings line reads "<name> · <n> profiles" (a kid's: the name alone).

## 0.128.3 — the library opens without waiting for the channel

**Fixed** (Android phone, tablet and TV)

- **Every launch downloaded the whole channel index again** (~26 MB) before showing the library, even when nothing had been published since: "Loading your library…" stayed up 6.5 s on a Xiaomi Pad 5 Pro, about 8–9 s on the TV emulator, and about 15 s on the TV box. The snapshot already installed from the same library is no longer fetched again; a cold start now moves about 0.7 MB.
- **The installed catalog shows at once** while the channel is asked, as the web player's does; a newer index replaces it when the refresh lands, and a refresh that brings nothing new leaves the shelves as they are rather than regrouping them under a viewer's thumb. Measured on the TV emulator: library on screen at about 2–3.5 s instead of 11–12 s.

## 0.128.2 — speech in 5.1 titles no longer sounds under water on tablet speakers

**Fixed** (Android phone and tablet)

- **5.1 AAC titles played with muffled dialogue** on a tablet's own speakers (seen on a Xiaomi Pad 5 Pro, MIUI 14): since Android 12L the player let the AAC decoder output all six channels for a spatializer, and with none present MIUI sent the six channels straight to the speakers, where the centre channel — the speech — came out wrong. Where the output cannot render surround itself (built-in speakers, headphones, Bluetooth), the decoder now downmixes to stereo; a TV keeps 5.1. Checked on the tablet: the track is stereo and the speech is clear.
- Not yet covered: DTS and TrueHD titles, which FFmpeg decodes, still reach the output as six channels; a speaker downmix there is a follow-up. The choice is made when a title starts, so a route change mid-title takes effect from the next one.

## 0.128.1 — Profiles in TV Settings

**Added** (Android TV)

- **Settings → Profiles on the TV**, for a grown-up only: the same "Everyone here" list, and a "Manage profiles" row that opens the TV's own Manage profiles screen (who you are, the PIN, then what your role allows). Leaving it, Settings or the app drops the PIN.

## 0.128.0 — a Profiles page in Settings

**Added** (web player, Android phone and tablet)

- **Settings → Profiles**, for a grown-up only: "Everyone here" lists the household — Admin, Grown-up (with whether a PIN is set) or Kid with its parent, FSK limit and daily limit — and below it the same management as the picker's Manage profiles: add or remove grown-ups (the admin), add or remove kids, set a kid's age and daily limit, change PINs. Every visit asks who you are and that grown-up's PIN; leaving the tab, the page or the app drops it. A kid never sees the tab. Manage profiles stays on the picker too.
- On Android the same section sits in Settings on phones and tablets; the TV follows. No rename: devices sync a profile by its name, so a renamed profile would split in two.

## 0.127.0 — Stats no longer lists every title watched

**Removed** (web player, Android phone, tablet and TV)

- **The History list under Stats.** The page now ends with the achievements: totals, the counting-since line, the last 30 days and achievements are unchanged. The server and core still record and send every start, finish and rewatch, since that history still decides "Nothing watched yet." and dates "Counting since". On Android the Stats page no longer waits for the catalogue, which it needed only to name the history's titles.

## 0.126.2 — the web player no longer hangs on "Loading your library…"

**Fixed** (web player)

- **Every page load waited about 9 s on the leader, and the whole server stood still meanwhile.** Brotli at its default quality 11 took 9.4 s to compress the 16 MB catalog, synchronously, and the compression cache held only 64 bodies while a page load asks for about 145 static files, so each load evicted the catalog and compressed it again. Brotli now runs at quality 5 (85 ms, body 14% larger), and the cache is bounded at 32 MB, newest-used last, so the catalog stays compressed across page loads. `/api/sets` went from about 9 s to about 0.25 s.

## 0.126.1 — Report no longer closes the Android app

**Fixed** (Android phone, tablet and TV)

- **Send in the report sheet closed the app.** The report text's whitespace pattern used the `(?U)` flag, which the desktop JVM running the unit tests accepts and Android's ICU regex rejects, so the first report crashed before anything was sent. The pattern now spells out the same characters as JavaScript's `\s`.

## 0.126.0 — report a broken video

**Added** (web player, core, Android phone, tablet and TV)

- **A Report button in the player** (top bar; beside Retry on the phone and TV failure screen). Four reasons — Won't play, Picture or sound wrong, Subtitles wrong, Wrong title or poster — and an optional one-line note of up to 200 characters. It reads Reported until another title opens; a failed send says "Couldn't send. Try again later." and queues nothing. Kids may report.
- **It arrives as a reminder in the account's own Saved Messages**, scheduled 60 s ahead and not silent, because every screen is the same Telegram account and Telegram notifies an account of its own message only when it is scheduled there. It carries the reason, title, note, profile, screen, app version, position, how it played, the last error and the `mediagram verify --full <set id>` command. Never in the library channel; no reader parses `#mlib-report`.
- The text is written once in `web/public/lib/report/report-text.js`, ported to `ReportText.kt` and held to `web/test/fixtures/report/report-text.json`. New route: `POST /api/report`; new core call `report_send`. On the TV the note opens in its own window on OK.

## 0.125.0 — a daily watch limit for kids

**Added** (web player, core, Android phone, tablet and TV)

- **A kid profile can have a daily watch limit.** In Manage profiles, beside the age limit and when a kid is added: No limit, 30 min, 45 min, 1 h, 1 h 30 min, 2 h or 3 h, set by whoever may set the kid's age limit, with their PIN. It is the same every day and starts again at local midnight.
- **Every screen spends the one budget.** The time counted is what the viewing stats already record, summed over every device for today; another device's minutes arrive with its next sync round, up to about five minutes late.
- **Five minutes before the end**, once per title, over the picture: "Only a few minutes of watching left today. This one can finish."
- **At zero nothing new opens** — a shelf, a resume, Next up, the next episode, joining watch together — and the viewer stays where they were with "That's all the watching for today. See you tomorrow." What is already playing plays to its end. A household rule like the age filter, not a lock.
- The rule, words and choices are written once in `web/public/lib/daily-limit.js`, ported to `DailyLimit.kt`, and held to `web/test/fixtures/watch-state/daily-limit.json`. The limit syncs as `dailyLimit` on the kid (web state v14, core state v10; sync format still 1). New routes: `PUT /api/profiles/:id/daily-limit`, `GET /api/profiles/:id/today`.

## 0.124.1 — Up from Continue reaches the bar

**Fixed** (Android TV)

- **Up from Continue and My List reaches the departments bar again.** Neither selects a pill, so Up from the wall's top row went to the rail's own row instead, and Right from the rail went back to the wall: the bar could not be reached from either. Up now lands on the bar's first pill, still one fixed stop as on every other tab. Back still leaves for the rail.

## 0.124.0 — a frosted bar on the TV, and a sharpening switch to measure

The open branches, merged: `feat/tv-frost`, `spike/video-sharpen` and the superseded `measure/tv-frost`.

**Added** (Android TV)

- **The TV's departments bar is frosted, as the tablet's is, at the TV's scale.** In the mediagram style the bar blurs the page under it on every tab: the web's 18 px at the TV's 0.75 (13.5 dp), saturate 1.15, the 72% paper tint and the hairline. The Apple and Google styles keep their own bars. Below API 31 the bar draws as before. The 18 dp blur measured too slow on the box in 0.123.0 (`plans/reports/frosted-masthead-261009-report.md`); this smaller one has not been measured there yet.
- **An optional sharpening filter for playback, off unless asked for.** AMD FidelityFX CAS runs as a media3 video effect when the `debug.mediagram.videofilter` system property is `1` (`adb shell setprop debug.mediagram.videofilter 1`), read before each title opens; HDR titles have it taken out. Every player logs the video renderer's frame counters under `MgFilter` every 10 s, so both arms can be compared. Adds the `media3-effect` dependency.

**Fixed**

- The baseline profile generator waits up to 45 s for the library, not 15 s: a cold start on the box shows "Loading your library…" for about 15 s, so it often recorded the launch only.

## 0.123.2 — a franchise's films show on its page

**Fixed** (web player)

- **A franchise's page lists its films again.** Opening a collection such as "Hot Shots! Filmreihe" showed "2 films · 1991–1993" and nothing under it: the "In release order" row fades in as it scrolls into view, and the franchise page never set that up, so once any other page had turned the fade on the row stayed transparent. It now reveals its rows as every other department page does.

## 0.123.0 — watch together, and a frosted bar on the tablet

One release for the work that waited on its own branches: watch together, the phone and tablet's motion (0.121.0), the TV themes (0.122.0), the cheaper cover scrim (0.122.1) and the tablet's frosted bar.

**Added** (web player, core, Android phone, tablet and TV)

- **Screens in one household can play a title in step.** Play, pause, seek, speed and the next episode on one screen happen on the others within about a second, and anyone in the session controls it. A **Watch together** button in the player starts one, **Join** replaces it while one is live, and a label (**Together · TV, Tablet**) and a two-second notice ("Paused by TV") show who did what. Home's first row and a title's page offer Join.
- The transport is one unpinned `#mlib-together v=1` message per session in the library channel, edited in place (spec §7b). Sessions are found in the newest 100 messages plus the last one heard; a stale one is deleted by whoever reads it next, and the last screen to leave deletes it. Together edits are pushed on both surfaces at once, skipping the 5 s debouncer.
- The rules are written once, in `web/public/lib/together/`, ported to Kotlin and held to `web/test/fixtures/together/`; the Rust core only does the channel I/O. `GET`/`POST /api/together` and a `together` event on `/api/events` serve the browser.
- Known limits, documented in the architecture notes: a converted web title trails by the converter's start-up; Join is hidden (not greyed) on Home and title pages while Telegram is unreachable.
- **The tablet's departments bar is frosted, as the web's is.** Once the page scrolls under it, the bar is paper at 72% over an 18 dp blur with a hairline; over the cover it is unchanged. It needs Android 12 (API 31); below that the bar stays as it was. The television's bar stays unfrosted: the blur measured too slow on the box (`plans/reports/frosted-masthead-261009-report.md`).

**Fixed**

- The core's `next_library_event` doc said own writes are never reported back; a `Together` edit is. The doc is corrected, in the generated Kotlin too.
- **A move whose edit fails is tried again, and a screen whose move was lost follows the channel.** An edit that threw (Telegram unreachable, or any error but a flood wait) used to be dropped while the screen that made it carried on as if it had landed, out of step with every other screen. It is now retried every 30 s, never sooner; after three failures it is given up on and every screen, the one that moved included, follows what the channel holds. A last leave or end that throws is written once Telegram is back, if that is within the three tries. The web queues act, leave and end while Telegram is unreachable and says why; Android shows "Telegram isn't reachable" when an edit fails.
- A screen whose read finds another session newest leaves its own instead of staying listed in it; the web's drift check reads again after finding a session stale, so the server deletes it; the web sends the session text as plain text, as the core does, so a label's Markdown can't change it; a web join or re-read across which an edit was heard keeps the newer edit.

## 0.122.1 — a cheaper cover scrim

**Changed** (Android TV, phone, tablet)

- **The Home cover's scrim draws each of its three layers only where it shows**: the top shade over the top 22%, the paper fade over the bottom 26%, the side shade over the left 76%. The pixels are unchanged, pinned by `CoverScrimPixelsTest`. The scrim fills about 1.24 covers' worth of pixels per slide instead of 3, and a crossfade draws two slides. On the TV box, the full-bleed cover is what held Home's frames past one display interval in mediagram and Apple TV style.

## 0.122.0 — three TV themes

**Added** (Android TV)

- **Settings › Appearance › Theme: mediagram (default), Apple TV style and Google TV style.** Apple TV style is black, Geist, a centred tab bar and wide cards that lift on focus. Google TV style is dark grey, Google Sans Flex, a top bar with the avatar and gear, an inset rounded cover and wide cards with a white ring on focus. Row and tab names are the same in every style.
- **Shows carry their episodes' backdrop**, so a row of shows has a still to show.
- **Fonts:** Geist 700 and Google Sans Flex 400–700 ship as static Latin cuts (OFL).

**Fixed** (Android TV, found walking the box)

- **Up from a page's top row always reaches the bar**, even when the row has scrolled up under it. Under the floating bars of Apple TV style and Google TV style, Up there did nothing, and only Back left the page.
- **A focused swatch keeps the colour it previews.** In Settings › Appearance, focus filled the swatch with the text colour, which hid a theme's "Aa" and an Artwork mode's colour.
- Apple TV style's cards lift without a shadow: the shadow cost frame time on the box.
- Settings' sidebar, quiet lines and soft rules take each style's own greys.

## 0.121.0 — the phone and tablet move like the web player

**Changed** (Android phone and tablet; loading on the web too)

- **The web's motion, on the web's clock.** Pages rise in as they open, Home's
  sections rise as they scroll into view (once a visit), the cover fades up from
  black and slowly settles, and hero art eases in with its pull-quote after it.
  The Featured poster drifts once per slide and holds when paused, instead of
  looping. Arrows nudge toward where they lead; with a mouse or stylus, posters
  lift and artwork zooms.
- **Presses answer as on the web: a quiet tint and a snapped 0.98, never a
  ripple.** Menus fade in and drop 4dp and close at once; in the player they
  open and close without motion. Tabs fade their underline instead of sliding
  one, and dialogs open without the window animation.
- **Loading is the film leader's 3·2·1 countdown on every surface**: the web
  (`film-leader.css`, `lib/film-leader.js`) and Android (`CountdownLeader.kt`)
  share it, replacing the spinners and "Loading…" text. A cold start counts down
  once, through the setup check, the profile gate and the library, rather than
  starting again at 3 at each. The TV adopts it later.
- **The player's controls fade in and out over 260 ms**, and ignore taps once
  they start to fade.
- **"Remove animations" stops all of it**, as reduced motion does on the web.
  The TV is unchanged; it adopts the same module in its own parity work.

**Known issue**

- Under the Blurred backdrop, Home scrolls slower on this build than on 0.120.0
  (tablet benchmark: p50 14 vs 8 ms, p90 18 vs 11 ms, no deadline-missed frames),
  while the idle cover stays within budget (p90 16 vs 15 ms, 0.00% janky).

Frame times on the tablet, with and without the motion:
`plans/261010-0112-android-motion-parity/reports/frame-times-261010-motion-report.md`.

## 0.120.3 — Down off the bar glides the page in

**Fixed** (Android TV)

- **Down from the bar onto a department page glides the hero away instead of jumping.** On Anime with nothing underway, the wall's header jumped to the first plate in one frame and the page slid back two frames later. On the row pages, and on a wall whose header holds a row, Compose's own spring threw the hero off in about five frames and stopped dead at the safe band. The page now glides to the stop over 420ms on the web's `--ease` (`theme.css:120`), at the pace of its `page-in` (`shell.css:162`). It comes to rest where the TV's scroll already settles a stop coming up from below. The next press, or Up to the bar, takes over at once, and with animations off the page lands at once (`7a9a7981`).
- **The Anime and franchise section heads keep the web's row-head gaps**, 44px above (`.dept-row`, `departments.css:53`) and 20px below (`.row-head`, `home.css:194`), where they still had a shelf subheading's 40 and 20. A person, a genre and Latest keep 40 and 20.

## 0.120.2 — the TV's faces match the web's

**Fixed** (Android TV, and the phone for the quotes and the tracking)

- **Department, franchise and spread titles are set in Fraunces' display cuts.** They were drawn in the opsz-28 text cut meant for a name under a plate, the reason the TV still read as its old self. The web sets them at opsz 120, 80 and 92. The department and spread titles now take the 112 cut, and the franchise and a long spread title the 72 cut. The Settings and System title takes the 112 cut too (`c6df5627`).
- **Quotes are Newsreader's own italic.** The app carried only the roman, so every quote was the roman slanted. The web's italic file now ships beside it, on the TV and the phone alike (`4a2d3b04`).
- **The Anime department's "Series" and "Films" heads and the franchise's "In release order" are Geist 600**, the web's row head, not Fraunces (`3aadf30f`). They shrink with it to the web's 20.8px row head.
- **Meta and figure lines are Geist 400 on the TV**, where they were 500. The pull-quote credit and the Stats page's "Next" heading keep the web's 500 (`a75e323b`).
- **Every text role drops M3's baseline letter-spacing** for the web's normal, on both surfaces (`a75e323b`).
- **Home's feature titles are 600**, and search's match reason is upright, as the web's are (`c6df5627`, `307249d1`).

## 0.120.1 — the TV is a quarter smaller

**Fixed** (Android TV)

- **The TV is a quarter smaller: text, rail, bar and gutters, from one scale.** The TV now reads the web as a 1280px viewport on its 960dp, one CSS px to 0.75dp and sp (`TvScale`, with `tvSp`/`tvDp`), with no size floor, since the web has none. The rail drops the 48dp overscan inset for the web's own: collapsed it is the open rail's icon column, 60.75dp wide with the icons 22.5dp in where they stood 56dp in a 96dp column, and it opens at the web's 14rem (168dp) without moving a row. The bar's first pill stands one gutter off the rail, where the page starts. Display titles keep the web's 1920px size halved through the same scale (department 45sp) (`fe85a285`).
- **Up from any title on a list's first line lands on Play all.** By geometry alone the narrower Play all lost the first title's column to Rename beside it (`fe85a285`).
- **The page's spacing follows the same scale, and both sides share one gutter.** The page and the bar now end one web gutter (30.72dp) in from the screen's right edge, as they start off the rail, where the right side alone kept the 48dp overscan margin. A page's spacing comes from the web's px through the same scale: Home's band and section tops, a row head to its row (15dp), a department row's top (33dp), strip, Continue and tile gaps, a wall's 36 × 22 grid gap (27 × 16.5dp, from 16 × 16), This month, the feature copy, and the cover's and the department hero's text (`a8c0bc23`).
- **A wall's head and headings keep the web's margins, and cards, tiles and pills their insets.** A shelf head stands 27dp above a wall's first line (it had grown to 43) and a section heading 30dp above and 15dp below its line. The Continue caption, the art tiles, the "All N films" pill and the cover's actions take the web's px through the scale. The cover's words and Watch now start on the page's gutter with the bar and the bands, the rail's top sits on the bar's top line, and the Movies row's genre tile is the phone's 240 through the scale (`f83269b0`).

## 0.120.0 — the TV reads at the web's size

**Changed** (Android TV, and the tablet for the toolbar)

- **The television's text follows the web's sizes.** Every label sat at 18sp and every heading at 34sp; the TV now reads the web's CSS at a 960px window, one px to one sp, never under 11sp. Display titles take the web's 1920px sizes halved (department 60, cover 56, spread 46, shelf head 28.8sp), and the faces match the web's: Newsreader for decks, overviews, quotes and the department line, Fraunces for plate names, Geist 600 for row heads (`a6549c1c`).
- **The departments bar fits the box.** Pills drop their counts (the rail's foot keeps the totals), the avatar opens the menu, which now leads with Switch profile, and a row that still overflows fades only the end it clips. The rail opens at the web's 224dp (`a6549c1c`).
- **The Continue card's episode line no longer runs under its progress bar**: the line is capped at 42% of the caption, the bar sits at its far end, and the caption has a scrim of its own height (`a6549c1c`).
- **Search and the avatar stand at the bar's far end**, on the TV and the tablet, as the web's toolbar does (`a53e29a0`).

## 0.119.2 — "Stay as I am" hands the TV remote back to the avatar

**Fixed** (Android TV)

- **After "Stay as I am" the remote rests on the avatar that opened the picker**, as Back from search rests on the search button. 0.119.1 kept the library's tab across the picker, but a pill pressed before it still held the page off its arrival focus, so nothing held the remote until a key was pressed (`fdce2d78`).

## 0.119.1 — three remote-control fixes from the TV box walk

**Fixed** (Android TV, and the phone for the last)

- **Right past a title's last crew name stays on it.** On the Cast tab, a lone director's Right climbed to Preload on the action row, where a press started a download: a focus search counts anything whose edges lie further right as a candidate, however far above (`dd5cddd1`).
- **A focused pill's ring is no longer cut by the edge of the departments bar.** A focused pill grows past its bounds, and the scrolling row clipped the last one where it meets Search; the row now keeps room on both sides of the pill it brings into view (`6edb3c48`).
- **"Stay as I am" returns to the library as it was left**, on the TV and the phone: the tab and scroll were lost while the picker stood in for the library, so staying landed on Home. Another profile still starts fresh. The TV's department pill now tells a screen reader which one is selected, as the phone's does (`d5e08833`).

## 0.119.0 — TV updates arrive compiled

**Changed** (uploader, core, Android TV)

- **A release now carries the app's dex metadata, so an update installs compiled.** Until now a TV updated from the channel installed the app at dexopt `verify`, with its baseline profile never applied. It ran interpreted until the box's background compile, which on the TV box had not happened two days after an update. Measured on the box (0.117.4, cold start, the same walks), compiling cut the Movies median frame from 26 to 18 ms, the 99th percentile from 77 to 44 ms, and the share of frames over 16.7 ms from 75% to 28%. On Home the 99th percentile fell from 133 to 69 ms. Most of the stutter on the TV was this.
- `publish-app --profile` posts AGP's API 31+ `.dm` as a document of its own before the APK, and the caption names it in an optional `profile` field (spec §7a). The marker stays `#mlib-app v=1`, and installed apps ignore the field, so they keep updating. The core fetches the profile after the APK; a profile that fails to arrive, or has the wrong shape, never holds the release back. The updater installs it beside the APK (`base.dm`) on Android 12 and up, and an install Android refuses with a profile is retried without it.
- `scripts/release-android.sh` publishes the profile with every release.
- The Kotlin bindings are regenerated. The committed ones predated the doc changes of 0.118.0 and had drifted from the core.
- This release still installs without a profile on a TV, because the updater already installed there does the install. The next release is the first to arrive compiled.

## 0.118.2 — the TV hero comes back

**Fixed** (Android TV)

- **Leaving a page for the bar scrolls it back to its top.** Up off the first row, or Back from anywhere, now brings back the hero on Movies, Series, Tutorials, Anime, Documentaries and Collections, and the cover on Home. Before, the page stayed scrolled down under the bar. The hero has nothing the remote can focus, and the TV only scrolls a page to show what takes focus, so nothing ever scrolled it back. Going Left onto the rail or opening a title keeps the page where it is.
- **Anime can be entered with nothing underway.** Its header is then the hero alone, taller than the screen, so no plate was laid out when Down from the bar (or Right from the rail) asked the page to take the remote, and the remote stayed on the bar. A wall whose header holds no stop now takes the entry itself and passes it to the first plate. Found on the 0.118.2 box walk; it predates this release.

## 0.118.1 — Back on a tab returns Home

**Fixed** (Android phone and tablet)

- **Back on a department, My List or Continue goes to Home** instead of leaving the app; Back on Home still leaves. The tabs are not a back stack, so the web's walk through its whole history is not copied; Home-then-leave is Android's convention for top-level destinations. Found on the tablet walk for 0.118.0; it predates that release.

## 0.118.0 — a code-health cycle across the uploader, the player and the app

113 commits from a desloppify review of all three projects: fresh blind reviews, triage, then one commit per cluster with its regression test. Strict scores: uploader and core 88.3, web player 87.3, Android app in `plans/261006-1318-desloppify-code-health/plan.md`.

**Security** (web)

- **Sign-in responses no longer carry the Telegram session.** A finished sign-in through Settings sent the session string, the account's credential, to the browser, which never used it (`e9169658`). Anyone who signed in through web Settings from an untrusted browser or network should end that Telegram session.

**Fixed** (web)

- **A library switch proves the chosen channel before moving to it.** A channel with no readable index used to leave the player half-switched; now nothing moves until the new index is served (`18e5dd18`). Android still records the chosen library first, a known difference.
- **A subtitle preload that fails on disk no longer exits the player** (`bd1151f9`). An empty or non-numeric player setting falls back to its default.
- **An unreadable admin token stops startup** instead of being overwritten, which would have signed the admin out of every browser (`14da8e73`). A failed atomic write removes its `.tmp` file.
- Watch-state writes report the real error and keep synced choices; a blank list rename answers 400; the status page shows the cache budget Settings set; a failed transcode start keeps its reason (the 503 no longer points at a deleted `ffmpeg.log`); sign-in keeps Telegram's own error.

**Fixed** (uploader, core, cache server)

- **The cache server's PUT can no longer race eviction of its own set**, which could answer 500, or 201 for a chunk then deleted (`c2f9ee7e`). The home box needs the new build. Chunk files named `01` or `+1` are no longer counted as chunk 1 (`7305d606`).
- **Resolving an app release or subtitle bundle notices a revoked login** (`1ab59974`); the core refuses to forget a synced preference, as the web does (`41ab9392`).
- `edit --refresh` fills a missing year instead of replacing a hand-set one (`972292bf`); `pull-index` republishes on the merge's own finding and a failed connect stops the sender pool (`080e15df`); the session publish waits for any held slot (`891ee32e`); `prepare` removes its working copy whichever check fails.
- Part names with long non-ASCII titles cut at a word by characters, and the subtitles dry run prints episode ranges and `C01L02`. Version gates say "unsupported package format N (this reader reads 1)" instead of calling an old format newer. A documentary dry run says episodes. Warnings logged at `RUST_LOG=warn` keep their whole cause chain.
- The workspace declares Rust 1.88, which its let chains already needed.

**Fixed** (Android)

- **My List and Editor's-choice writes can no longer crash the library** (`ccacd98e`); an unreadable LAN token store no longer crashes playback or Settings (`80c11d67`); the encrypted settings stores leave the main thread themselves (`6fa612c5`).
- **No raw exception text on screen**; one way to fall back on failure (`a7f8c24d`). System's Telegram row asks Telegram instead of trusting the stored login (`d45bf800`).
- **Home's Latest courses holds six, as on the web**, and the TV keeps the chosen tab across a refresh that adds a department (`008dd50a`). TV department pages restore focus to the right row (`294a04f8`).

**Changed**

- Refactors with no behaviour change: one JSON body reader and one write guard in the web server, module layout and docs that match the code in Rust, typed departments, tabs and navigation ids, and a single package per module in Android. Tests added wherever a fix or a moved seam had none.

## 0.117.4 — every speed in sight on a television

**Fixed** (Android TV)

- **The Speed menu shows all six speeds.** It stopped under the title, and a 540 dp screen left it 176–204 dp where six rows need 224, so 2× was one press of Down away. It now reaches up to the overscan margin, covering the title for as long as it is open, as the web's menu covers its top bar; the remote cannot leave an open menu, so nothing it covers can be pressed. A longer list, such as many audio languages, still scrolls.

**Tests**

- The TV subtitle options test no longer expects the heading 0.117.3 removed, and the ui-tv test JVM gets 2 GB: about 570 Robolectric tests outgrew Gradle's 512 MB default and wedged `check.sh` (`1edf67f2`).

## 0.117.3 — the TV card menus lose their headings; the title gives way beside the episode list

Found while checking 0.117.2 on the box.

**Fixed** (Android TV)

- **Card menus have no heading line**, as on the web and the phone. Six speeds could not fit between the title and the card, so the Speed list scrolled, and the TV's focus scrolling cut its "Speed" heading in half. The button that opens a menu already names it.
- **Beside the open episode list, the title gives way to the marks.** The narrowed top bar gave its room to My List, the rating and Add to list first, which squeezed the title to "•••". The marks stay because they can be pressed; the list's "Now playing" row names the title until the list closes.

## 0.117.2 — card menus above the card; the TV card beside its episode list

Found on the TV box walk of the player card (`plans/261005-0157-player-control-card/reports/tv-box-walk-261006-report.md`).

**Fixed** (Android)

- **Card menus open above the card**, as on the web. Speed, Audio, Framing and the subtitle menu used to open just above their own button, on the phone and the TV alike, so they hung over the card's seek row ("2×" on top of "0:00"). They now sit just above the card, centred on their button, and a list too long for the room under the top bar scrolls inside itself.
- **TV: the title bar stops where the episode list starts.** The rating and "Add to list" used to read through the list's "‹ Season 1 ›" header.
- **TV: the stats wait while the episode list is open.** Beside the list the narrowed card wraps onto a fourth line, and a 540 dp screen has no height left for the title, the stats and that card together; the stats used to sit under the card. They come back when the list closes, and Back still closes the list first, then the stats. A deliberate difference from the web, noted in `docs/system-architecture.md`.
- **TV: a menu keeps its room with the stats on.** Its height was measured from the bottom of the stats rather than the title bar, which left no room at all: a menu opened with stats showing was 0 dp tall.

## 0.117.1 — the TV's baseline profile ships

**Changed** (Android)

- **The release build carries the app's own baseline profile.** It was recorded on the TV box (Android 14), driven by remote keys from launch through Home, the Movies page, the Movies wall and one title page, and is committed under `android/app/src/release/generated/baselineProfiles/`. Those screens are now compiled ahead of time instead of interpreted on first use.

**Fixed** (build)

- **The profile journey gets past Home.** On the box every iteration stopped at Home, for two reasons:
  - **Labels.** A bar pill takes focus on its own node while its label sits in a child, so asking whether the label was focused never matched. The generator now also accepts a focused node that contains the label.
  - **Stale reads.** A node found first and read afterwards goes stale when the screen recomposes in between. The generator now asks as a single query.
  - It also walks left along the bar before right, since focus can come back up anywhere along it.
- **Known limit.** The climb back up from the Home rows still misses on most iterations: focus can stick on a row at the bottom edge that Up does not leave, or fall into the side rail. ART merges every iteration's profile, so the 4 of 13 that got through carry the Movies page (68 rules), the wall (53) and the title page (28) into the shipped profile. A relaunch between Home and Movies was tried and dropped: an uncompiled cold start on the box often outlasts the 15 s wait for the library.

## 0.117.0 — sharper TV backdrops, a baseline profile, refresh-rate matching

**Changed** (Android TV)

- **Sharper backdrops.** The TV now asks TMDB for backdrops 1280 px wide, the same as the web player and tablets; it used to ask 780.
  - The Home hero spans 1920 px of screen, so the old images were stretched about 2.5×.
  - Backdrops already on the box are fetched again at the new width on the next library update, and the hero reloads them.
- **Refresh-rate matching.** On a television that offers it, playback switches the display to the film's own rate (23.976, 24, 25 Hz and so on) and switches back when the player closes.
  - A mode that already fits (30 fps on 60 Hz) is kept rather than switched, since each switch blanks the screen briefly.
  - Phones and tablets keep Media3's own seamless-only switching. A browser cannot switch display modes at all.
- **App baseline profile, wired.** A `:baselineprofile` module drives the TV with the D-pad, through Home, the Movies wall and one title page. `profileinstaller` is now a direct dependency. The profile itself is generated on the TV box and ships in 0.117.1.

**Fixed**

- **Artwork records its width.** Each downloaded backdrop records the width it was fetched at, in `<key>.width` next to the `.jpg`.
  - One held narrower than the device now wants is fetched again.
  - A failed re-fetch keeps the old image.
  - Images are written to a temp file and then renamed, so a half-written JPEG is never shown.
  - Custom backdrops set with `mediagram artwork --backdrop` are never replaced by TMDB's.
- **The fetch report counts truthfully.** A re-fetch that failed and kept the old file no longer counts as fetched.

**Build**

- **Uninstall guard.** `android/gradle.properties` sets `android.injected.androidTest.leaveApksInstalledAfterRun=true`, because AGP otherwise uninstalls the app after a connected run, taking a device's data with it.
- **Regenerating the profile:** `ANDROID_SERIAL=<tv> ./gradlew :app:generateReleaseBaselineProfile`.

## 0.116.0 — the TV player's control card

**Changed** (Android TV)

- **One control card.** The TV player's controls now sit in one frosted card, 760 dp, at the bottom of the picture, in the same three rows as the web and the phone:
  - position, seek bar, length and "ends at" on one line;
  - CC▾, speed, audio and framing;
  - ↺ ⏮ −15 ▶ +15 ⏭ with ⓘ and ☰.
- **The settings panel is gone.** CC switches subtitles on and off. Speed, audio and framing open small menus that land on the current value, and Back returns to the button.
- **Marks and Notes moved to the top bar.** Press Up from the seek bar to reach them.
- **☰ opens the episode list** on the right, landing on "Now playing". The card moves left of it while it is open.
- **Remote behaviour:**
  - The D-pad skips 15 s.
  - Focus starts on ▶/❚❚ and returns there after every title switch.
  - The ends of each row are fenced.
  - Back closes one thing at a time: menu, list, up-next, notes, stats, then the card.
- **Controls no longer grow when focused.** The focus border shows where focus is.

**Docs**

- `web/DESIGN.md`, `DESIGN.md` and `docs/system-architecture.md` describe the control card on every surface, and what differs on television and phone.

## 0.115.0 — the web player's episode list

**Added** (web player)

- **☰ in the control card** opens the show's episodes in a panel on the right, while the picture keeps playing:
  - A `‹ Season N ›` switcher opens on the season you are watching.
  - Watched episodes are greyed with ✓, a partly watched one shows a progress line, and the playing one reads "Now playing".
  - Picking an episode plays it.
  - Courses list their lessons the same way.
  - A film, or anything played from a hand-built list, has no ☰.
- **Room is made for the panel.** At 900 px and wider, the card moves left of the panel; the top bar does so from 768 px, so My List and ✕ stay reachable.
- **Closing the panel.** ✕, Esc or a pick returns focus to ☰.
- **Keys stay inside the panel.** Arrow keys inside the panel move through the list rather than changing the volume.

## 0.114.0 — the phone and tablet player's control card

**Changed** (Android phone and tablet)

- **One control card.** The player's controls now sit in one frosted card at the bottom of the picture, in the web's three rows:
  - Row 1: position, the seek bar, then length and "ends at". The length and end time go under the bar when they would squeeze it.
  - Row 2: CC▾, speed, audio and framing on the left; picture-in-picture at the right.
  - Row 3: ↺ ⏮ −15 ▶ +15 ⏭, with ⓘ and ☰ beside them.
- **No blur behind the card.** The card is black at 78% because the video draws on its own surface, which keeps HDR and Dolby Vision working. `DESIGN.md` records this.
- **The slim top bar** keeps the title, My List, Kids, Add to list and Notes.
- **The settings sheet is gone.** CC switches subtitles on and off in one press, and ▾ opens the languages and Style…. Speed, Audio and Framing each open a short menu above their button. On a landscape phone a menu scrolls rather than cover its button. Menu rows are at least 48 dp.
- **☰ opens the episode list** from the right:
  - It offers a season switcher, and watched episodes are greyed with ✓. Partly watched ones show a progress line; the playing one reads "Now playing".
  - Picking a row plays it. The card moves left of the list while the list is open.
  - On a phone under 600 dp the list is full width.
- **Double-tap skips 15 s.**
- **TalkBack** hears CC and stats as on or off, hears menus as expanded or collapsed, and moves into a menu or the list when it opens.

## 0.113.0 — the web player's control card

**Changed** (web player)

- **One control card.** The player's controls now sit in one blurred card at the bottom of the picture, in three rows:
  - the seek bar, running time and "ends at";
  - CC▾, speed, audio and framing on the left; volume and fullscreen on the right;
  - ↺ restart, ⏮ previous, −15, play/pause, +15, ⏭ next, and ⓘ stats.
- **A slim top bar.** It keeps the title, My List, Kids, Add to, Notes and ✕.
- **Small menus.**
  - CC switches subtitles on and off in one press, bringing back the language that was showing.
  - ▾ opens the languages and Style….
  - Speed, audio and framing each open a short list above their button.
- **Framing has a visible control.** Before, it was only the `z` key, with no feedback.
- **Skip is 15 s** on the buttons and the keys.
- **Restart and Previous are buttons.** Restart keeps play/pause. Previous is disabled on the first title, and hidden with no run.
- **ⓘ opens a stats overlay:** video, audio, buffer, cache, and dropped frames when there are any. The one-line file facts and the preload readout moved into it.
- **The card hides on the usual timer.** It stays up while paused, while a menu is open or while the pointer is over it. Clicking the picture no longer keeps it up for good.
- **Blur is allowed in a second place.** The card is now the second place, after the masthead. `web/DESIGN.md` has a Player section saying so.

## 0.112.0 — skip 15 s; the player model behind the coming control card

**Changed** (Android phone, tablet and TV)

- **Skip is 15 s.** The player's skip buttons and the phone's double-tap are now 15 s. The TV D-pad still moves 10 s until the TV card lands.
- **Seeking back off the end stops the Up-next countdown.** Before, rewinding or scrubbing back after the credits kept the countdown running, and it then switched titles under a viewer watching again.

**Added** (Android, not yet drawn on screen)

- **The model the new control card draws from:**
  - an episode list grouped like the web player's season page. Watched, partly watched and now-playing rows; a last "Episodes" group for episodes without a season. There is none for a film or a hand-picked list.
  - Previous and Restart. Restart after the end stays paused.
  - Picking a title from the run.
  - The rule that keeps the controls up while a menu or the episode list is open.

## 0.111.0 — profile security fixes

**Fixed** (Rust core, web player, Android phone, tablet and TV)

- **Manage profiles closes when the app is left.** It closes, and forgets the PIN it was opened with, when the app goes to the background or the library shows again. Before, it stayed open with the PIN still held.
- **The wrong-PIN wait survives a restart.** After five wrong PINs the 60 s wait is now stored, so restarting the app no longer resets it.
- **A first profile waits for the household.**
  - The first profile, and with it the admin role, is offered only after the device has taken in a sync round for the library it follows. Before, a device opened before its first sync could make a profile that took the admin role from the household's existing admin once the two synced.
  - Until then, phone, TV and web show "Waiting for this household's profiles…" with Try again. The web API answers `not-synced` (409).
  - The mark is kept per library, so switching libraries waits for the new household.
- **A first PIN never overrides.** A first PIN (set where the person had none) never replaces a PIN set earlier on another device. Only someone who knows the current PIN, or the admin's Reset PIN, can replace it.
  - Between two first PINs, the oldest wins. A proven PIN always beats a first PIN, and between proven PINs the newest wins.
  - This closes a stale offline device setting a grown-up's PIN that then won everywhere.
  - Schema: web state v13 and core v9 (`pin_proven`). PINs stored before this count as first PINs, so a PIN changed on 0.110.0 that hasn't reached every device yet can lose once to the older value.

## 0.110.1 — quieter menu counts

**Changed** (web player, Android phone, tablet and TV)

- The counts beside the rail items and department pills are smaller and fainter, at 40% of
  the ink: web 0.625rem, phone 10sp, TV 13sp (`TvTypeScale.count`). Over a cover they drop
  to 40% of the bar's ink.

## 0.110.0 — household admin, PINs and each kid's own limit on Android

**Added** (Android phone, tablet and TV; Rust core)

- The core enforces the household's rules, the same as the web player: the admin is a
  grown-up, a kid is never admin and has no PIN, a name another profile answers to is
  refused, five wrong PINs for one profile make that profile wait 60 s, removing a
  grown-up removes that grown-up's kids. PINs are salted and hashed in the core and never
  cross into Kotlin. All four shared rule fixtures (pin-hash, profile-rules, profile-names,
  pin-wait) pass in the core as on the web.
- The picker's three start states — the first profile (created as admin, with a PIN), "Who
  runs this household?", and tiles plus "Manage profiles" — on phone, tablet and TV. Grown-
  ups enter with their PIN; kids open freely; tiles read "Kids · FSK N". A reopened picker
  still offers "Stay as I am", and Back means it.
- Manage profiles: add a grown-up or a kid (a new kid starts at **FSK 6**, 12 selectable),
  set a kid's limit, reset a PIN, remove. On TV, a PIN pad the remote walks (number keys
  type too) and the choices in dialogs — written under "Television differs".
- Each kid sees titles up to its own limit; the player's Kids control chooses Not for kids /
  From 6 / From 12 (a menu on the phone, a dialog on TV); Settings › Profile reads
  "Name · Kids · FSK N".

**Removed**

- The player's one-button Kids toggle; every surface now sets an age.

## 0.109.1 — Back from Home's lead card returns to it on the television

**Fixed** (Android TV)

- Back from a film opened from Home's Editor's choice card landed on the bar's Home pill.
  The pushed page's removal hands focus to the bar; Home's arrival then asked its list for
  the card, and the list's restorer — which never remembers a card, because the chrome's
  exit handler replaces its own — redirected the request to the cover's Watch now, which
  the arrival had just scrolled away. Until the arrival lands, the list now falls back to
  the arrival's own card; the arrival also scrolls to the item that really holds a band.
  Verified on the box; a walk per Home band guards it.

## 0.109.0 — high-bitrate films fetch several chunks at once

**Changed** (Android)

- For a film whose average bitrate is high, the player keeps up to four chunks in flight
  ahead of the reader (N = ⌈2 × bitrate / 16 Mbit/s⌉, capped at 4; anything up to ~8 Mbit/s
  stays sequential). The first chunk of a read is still fetched alone, so first frame and
  seeks are as quick as before; a chunk already on its way is never fetched twice; a
  failed fetch drops every set to one at a time for 60 s. Preloads stay sequential.
- Measured on the TV box, cold, over Wi-Fi: about 30 Mbit/s instead of 15–17. Girl on the
  Train (HDR10, 28 Mbit/s) now plays in real time; The Fall Guy (Dolby Vision, 41 Mbit/s)
  keeps up for its first ~50 s and then rebuffers. 86 titles above 32 Mbit/s still need the
  home cache server or Preload when cold.

## 0.108.1 — what the TV box walk and the final review found

**Fixed** (Android)

- Phone: the Collections tab builds only the lines in view rather than every franchise card
  at once; art tiles grow to hold their words at large font sizes (genre tiles 240 dp).
- TV: arriving on a franchise page keeps its name and hero in view; Left from Search reaches
  the department pills scrolled out of view; the season picker scrolls to and enters the
  season it shows; title pills stay inside the text column, clear of the tagline; Back from a
  franchise returns to its "Part of" link; a course's play line reads "▶ Continue lesson 3";
  the Preload and Remove pills are outlined like the rest.
- Resume wording, season labels and franchise year spans are built once for phone and TV;
  the unused season screen is gone on both, and course pages stop fetching details they
  never show.

## 0.108.0 — the web player: household admin, PINs and each kid's own limit

**Added** (web player)

- The first profile created runs the household and may set a PIN; grown-ups enter with
  their PIN, kids open freely. The admin adds and removes grown-ups and resets PINs; a
  parent manages its own kids. "Manage profiles" adds a grown-up or a kid — a new kid
  starts at **FSK 6** (the user's choice), 12 still selectable — sets a kid's limit and
  removes profiles; removing a grown-up also removes that grown-up's kids.
- Each kid sees titles up to its own limit; a Kids mark says "from 6" or "from 12", set from
  the player. Settings › Profile reads "Name · Kids · FSK N".
- PINs are salted and hashed and never leave through any route but the sync record. Five
  wrong PINs for one profile make that profile wait 60 s; only its own right PIN clears its
  count. A name another profile already answers to is refused ("A profile with that name
  already exists") — sync keys profiles by name, so a duplicate could otherwise turn the
  admin into a kid. The household-admin PIN is separate from the Settings admin token.
- A reopened picker still offers "Stay as I am", and Escape now means it; inside Manage
  profiles, Escape closes the panel first.

Claim admin on the web straight after this reaches the live player: until someone does,
anyone can.

## 0.107.0 — the core carries profile roles, PINs and kid limits (data layer)

**Added** (Rust core, for Android; the rules and screens follow)

- Core state schema v8 — the same roles the web player's v12 carries: an admin claim, a PIN,
  a kid's own limit and parent, and a Kids mark's age — on the sync record, merged and
  exchanged exactly as the web does. All 31 shared role-fixture cases pass, and 3,000
  random cases agree with the web in both orders. The migration repairs before it
  migrates, so an early pre-release file gets the `kids` column the v8 step needs.
- A same-millisecond admin claim breaks its tie in UTF-16 name order, as JavaScript
  compares, so the web and Android never name different admins.
- No change to the Kotlin API yet; Android takes the core with its next native build.

## 0.106.2 — DTS and TrueHD films play on the television

**Fixed** (Android)

- A film with DTS or TrueHD audio sat at 0:00 with no sound on the Realtek Google TV box
  (444 DTS and 18 TrueHD titles in the library). The box advertises both as HDMI
  passthrough, then stalls its compressed output on every buffer (AudioFlinger "pause
  because of UNDERRUN" with frames ready). The player's audio sink now refuses DTS and
  TrueHD passthrough, so FFmpeg decodes them to PCM; AC-3 and E-AC-3 passthrough are
  unchanged. Verified on the box: Magnolia (DTS) and Rocketman (TrueHD) play in real time
  with the HDMI output opened as PCM. A receiver behind HDMI now gets those two as PCM
  rather than bitstream.

## 0.106.1 — courses read as an index on the phone; TV cast as person cards

**Changed** (Android)

- Phone and tablet: a course page opens like the web's — the name, the extent in small
  caps ("two lessons · one document") and a rule over its lessons — rather than a film-style
  header of art and overview a course has nothing for.
- TV: Cast shows round person cards (portrait, name, character) instead of poster plates,
  the same card TV search uses for people; crew-name links and Up-to-the-tab are unchanged.

## 0.106.0 — the last editorial gaps on Android close

**Changed** (Android)

- TV Cast: each "Directed by" / "Created by" name is a stop on the remote that opens the
  person's page, as the web and phone link them.
- A TV course page is the web's index: the page heading ("two lessons · one document")
  over its lessons, without the film-style tabs a course has nothing for. Written under
  "Television differs": a "▶ Continue …" line under the heading, because a remote walks a
  long course one row at a time.
- TV search shows people as round portrait cards with name and count.
- A tablet in portrait overlaps a department hero's words onto its art, as the web does
  below 900 px; a list's own phone page opens with the web's page heading.

## 0.105.2 — Android's tests run the real watch-state repository

**Changed** (internal, Android tests)

- The four hand-written watch-state fakes, their mocks and failure wrappers are gone. Player,
  catalogue, profile, phone and TV tests now run the real `WatchStateRepository` over the
  contract-checked fake core through one fixture, `testing.WatchStateFixture`; failures are
  injected at the core provider. Only `WatchSyncTest`'s recording double remains — it tests
  WatchSync's own calls. A finish's effect (position cleared, watched stamp newer, a second
  finish moves it) is now asserted on real state rather than on a call log.

## 0.105.1 — the last browse gaps on Android close

**Changed** (Android)

- TV search shows films and shows as posters and collections as cards, as the web does;
  a film poster opens its page rather than playing; Down from the field lands on the first
  result.
- TV Movies department ends on the "All N films →" pill; a list's own TV page opens with
  the web's page heading.
- Phone: a department hero overlaps its words onto the art as the web does at narrow
  widths; franchise and department grids keep the page's side gutter.

**Removed**

- The television's old list-of-lists screen, which nothing could reach once Collections
  showed lists as cards.

## 0.105.0 — profiles carry a role, a PIN and a kid's own age limit (web data layer)

**Added** (web player state; the screens and rules follow)

- State schema v12: a profile can be the household admin, hold a PIN, and — as a kid —
  carry its own age limit and a parent; a Kids mark can say "from 6". All of it syncs
  through the state channel as new keys (`admin`, `pin`, `kidsAge`, `parent`, a list
  row's `age`) and merges deterministically: the earliest grown-up claim is admin, a kid
  is never admin and never has a PIN, and at an exact tie a Kids mark from 6 beats one
  without it (an older build echoes a mark without its age at the same stamp).
- Every new time is bounded like the shipped ones (2^53 − 1) and own writes are clamped.
  Builds without this ignore the new keys and echo nothing that undoes them.
- Shared fixtures for the core to follow: `profile-roles-merge.json` (20 cases) and
  `profile-roles-record-parse.json` (11 cases).

## 0.104.0 — the television's title and series pages read like the web's

**Changed** (Android TV)

- A film or show opens on the web's spread: backdrop, title, facts, overview and tagline,
  with Play (or "Resume from 12:30"), "+ My List" / "✓ My List" and ⋯ pills. ⋯ holds
  editor's choice, for shows as well as films.
- Overview, Details and a show's About are the web's fact sheets — Audio, air dates,
  "1 of 73 episodes" — built once in the catalogue for phone and TV alike.
- Similar is always a tab, with the web's sentence when nothing is similar. Episodes is a
  season picker over that season's episode list, not a wall of season posters.
- Up from a panel lands on the selected tab rather than the nearest one.
- Written under "Television differs": a 380 dp minimum spread; tabs switch on OK and the
  tab row rises to the top so a sheet with nothing to focus shows whole; the season picker
  is a row of pills; ⋯ opens its choices in the same row.

## 0.103.0 — the television's browse pages read like the web's

**Changed** (Android TV)

- One focusable art tile, name and spelled count over the picture: the Genres page (16:9,
  four across) and the Movies department's genre row (16:8).
- Collections: franchises and lists as 4:3 cards, three to a line; a list is pictured by
  its first title with art; "＋ New list" is a pill.
- A franchise page opens with a hero — the name, "two films · 1999–2003" and TMDB's
  introduction — then "In release order". A person page has a round portrait, "N in your
  library", and separate Films and Series sections.
- Genres, a genre, Latest and a person open with the web's page heading. Search's
  headings read "Movies" and "Lessons" like its chips, counts up to twenty are spelled,
  and a franchise counts films.
- Written under "Television differs": a fresh franchise visit lands on the introduction
  rather than the first film (it runs to seven lines on a television, and landing below it
  would scroll the name away), and "No lists yet." shows under Your lists, as on the phone.

## 0.102.1 — Android's watch state says who is watching; no position clear without a finish

**Changed** (internal, Android)

- The watch-state repository answers who is watching (`chosenProfile`), so the catalogue,
  the player's marks and Settings › Profile stop each looking the chosen id up for
  themselves. `clearProgress` is gone from it: finishing a title, which always re-stamps
  "watched", is now the only way a position is dropped. A position cleared without that
  stamp is what let another device bring it back.
- Tests can make a core call fail or hold it open (`FakeCoreProvider.beforeCore`), ready
  for moving the remaining test doubles onto the real repository.

## 0.102.0 — Android browse pages read like the web's

**Changed** (Android phone and tablet)

- One art tile, the web's, with the name set over the picture: the Genres page (16:9),
  the Movies department's genre row (16:8), Collections and Search (4:3 cards that wrap).
  A list's card uses its first title's art, and in Search a franchise reads "N films".
- Latest heads its parts Movies / Series / Tutorials and lists courses rather than
  tiling them; the Tutorials department's "All courses" is a list too.
- The Movies department ends with an "All N films →" pill; a franchise page carries its
  overview inside the hero and heads its films "In release order".
- Counts up to twenty are spelled out, as on the web; a person page reads "N in your
  library"; Latest, Genres, a genre and a person open with the web's page heading.

## 0.101.0 — Android title pages read like the web's

**Added / changed** (Android phone and tablet)

- A tablet in landscape draws a title page the way the web does above 900 px: art
  full-bleed from 28% across, the words and buttons bottom-left, the tagline quote
  bottom-right. Phones keep the stacked layout.
- Film page: the facts line ends with the first three genres, and Details has an
  "Audio languages" row. Series page: About has an "Audio" row, the facts line spells
  seasons ("two seasons"), and the season picker reads "Season 1 · one episode".
- Series pages show the provider's air dates, and "8 of 16 episodes" when the library
  holds fewer than the provider lists. The core's title info now carries `first_air`,
  `last_air`, `total_seasons` and `total_episodes`, read from the same `shows` row the
  web reads, so both surfaces print the same thing.
- "Directed by" and "Created by" names open that person's page, as on the web.

## 0.100.1 — no synced row can be stamped into the far future

**Fixed**

- Core and web: a synced position, My List entry, collection, Kids mark or editor's
  choice whose time is above 2^53 − 1 is now dropped when parsed, as watched, stats and
  preference rows already were. Before, a peer's far-future stamp beat every later real
  edit of that row on every device it reached: the position, a removal, a rename, the
  editor's choice pick. One helper per engine now checks every row's time. Android takes
  the fix with its next native core build.

## 0.100.0 — "0 min", "Continue", "My List": the wording the user chose, everywhere

**Changed** (the user's decisions, 2026-10-04 — web, phone/tablet and TV alike)

- Stats: watch time below one minute reads "0 min" instead of "under a minute".
  While nothing has been counted yet, a line "Counting since <date>" sits under the
  three totals, dated from the first play stats saw. Finishes recorded before stats
  existed don't count. Contract §6 says so.
- The rail's resume row reads "Continue" instead of "Continue watching", which no
  longer fit beside a two-digit count at tablet width. Android's narrow-screen overflow
  menu says the same. The home's "Continue Watching" band and the departments'
  "Continue watching" rows keep their names, as on the web.
- The player's list button reads "My List" / "On My List" instead of "Watchlist" / "On
  the list", like every other place the list is named. Android defines the text once,
  for the phone and TV players.

**Fixed**

- Web: a department pill clicked earlier no longer looks lit on a rail page such as
  My List or Stats. The pill kept keyboard focus across Back and Forward, and the next
  key press drew a focus ring around it. A nav link that doesn't name the current page
  now lets go of focus.

## 0.99.12 — a corrupt "watched" time from another device can no longer win or stop sync

**Fixed**

- Core and web: a synced "watched" or "un-watched" time above 2^53 − 1 is dropped
  when parsed, as stats times already were. Before, a peer's far-future mark beat
  this device's real un-mark, and the same import deleted a saved position on another
  title. A mark at the very top of the integer range made the next un-mark store a
  real number, after which every export failed and the device stopped publishing its
  state. Marking and un-marking now step at most to 2^53 − 1, and the core's export
  reads a value an older build already saturated instead of failing on it. Android
  takes the fix with its next native core build.

## 0.99.11 — a department's Continue row keeps its own titles

**Fixed**

- Web and Android: a department page's Continue row (Series, Tutorials, Anime,
  Documentaries) is now built from that department's own titles first and only
  then cut to twelve. Both surfaces used to narrow lists already cut to the
  titles touched most recently anywhere. So on the web a course with a next
  lesson dropped off "Continue your courses" once six series had been watched
  since, and on both surfaces a lesson or episode in progress dropped off once
  a dozen films had been started since. Same function on both surfaces:
  `departmentUnderway` and `departmentUnderwayOf`.

## 0.99.10 — an episode range reads 3-4 on the web, as on Android

**Fixed**

- Web: a file that holds two episodes is labelled `S2E3-4`, not `S2E[3,4]`.
  The index stores the uploader's JSON (`7` or `[3,4]`), which the web printed
  as stored while Android parsed it. The series page's play button had the same
  problem (`S3 E[15,16]`) and now names the first episode, as Android does.
  Both surfaces now read a stored value that is neither a number nor a pair as
  unnumbered.

## 0.99.9 — the Android home checked against the web; Back on the profile chooser stays

**Fixed**

- Android (phone, tablet, TV): Back on a reopened "Who's watching?" chooser now
  means "Stay as I am", as Escape does on the web. The chooser stands in for the
  library, so Back used to close the app. On a first run, with nobody to stay
  as, Back still leaves.
- Android: the My List page and its empty state now read "My List" and
  "Nothing on your list.", like the web. They still said "Watchlist" from
  before the web renamed the shelf.

**Docs**

- The Android home and chrome were walked on the tablet against the live web
  player, landscape and portrait. The home's section order, the rail, the
  departments bar and all six departments match. The remaining differences
  are recorded as deliberate or as owned by later plans, in
  `plans/260927-2050-android-home-web-parity/reports/home-web-parity-tablet-report.md`.
- `DESIGN.md` now describes the chrome and home that shipped in 0.71: the
  rail, the departments bar and the compact header, and the home's section
  order. It no longer describes the serif tab row they replaced.

## 0.99.8 — a cache-server address without a port finds the server

**Fixed**

- Android: a home cache server address entered as just a host
  (`http://192.168.0.240`) is now tried on `mediagram_cache`'s own port,
  7788, instead of HTTP's 80. On the home server port 80 belongs to another
  web server, which answered 404, so Settings showed "Not found" while the
  cache ran. The port is added when probing, so an address already saved
  without one heals on its own. An address with its own port is unchanged.

## 0.99.7 — the player's own controls hover on the shared token

**Changed**

- The player stage's ghost buttons, transport buttons and featured actions
  hover on `--hover` too; they had kept their own `120ms ease`, the last
  hover literal on the web.
- `SwatchCard` drops a `shape` parameter no caller passed and draws at
  `Radius.card`; its comment no longer calls 12dp an exception.
- Five stylesheet citations that 0.99.6 missed or had swapped point at
  their rules again, and `PageHead` no longer claims a web header the
  settings page stopped drawing.

## 0.99.6 — the hover and card-corner rules become tokens

**Changed**

- Web hover transitions take `--hover` (160ms on `--ease`) instead of a
  literal repeated in eight stylesheets; the unused `--dim` is gone.
- Android gains `Radius.card` (12dp, the web's `--radius-card`), used by the
  phone's and the television's feature cards and Appearance's swatch cards,
  so the three cannot drift apart again; `DESIGN.md` lists it.
- Comments citing a stylesheet line (`home.css:180` and the like) point at
  the rules they named before 0.99.3 moved them; the nav icons in
  `index.html` share one scan pin; the redundant `.settings-head` rule is
  gone.

## 0.99.5 — Android feature cards match the web's card corner

**Fixed**

- The home feature cards on the phone and the television round at 12dp, the
  web's `--radius-card` since 0.99.3; they had stayed at the old 14.

## 0.99.4 — the player's remaining design choices pinned for the slop scan

**Changed**

- Every hit the kill-ai-slop scanner still reported in `web/` was a recorded
  choice; each now carries a `deslop-ignore <id>: reason` comment (scrims over
  artwork, link underlines, round dots and portraits, the masthead blur, the
  type system), so a fresh scan reports nothing and a new tic stands out.
- `titleSpread` loses its `eyebrow` option and `.spread-kicker`, which no page
  ever passed or drew.

## 0.99.3 — template tics removed from the player

**Changed**

- The third home feature reads "Best-rated in the library" instead of "Staff
  pick": there is no staff, and the pick is a daily turn through the ten
  best-rated films. Web, phone and television.
- Department and franchise heroes drop the "Only in your library" / "The
  collection" kicker; the department's name is the heading. Web settings drop
  "Make it yours"; the Android Appearance page says "How the player looks on
  this device" instead, in the voice of the other settings pages.
- Web hover feedback is a 160ms colour, border or background change. Theme
  swatches, accent dots, the solid pill and the profile tiles no longer lift or
  grow; artwork still lifts and arrows still nudge toward where they lead.
- Web image cards (home features, genre tiles, collection cards) share one
  `--radius-card` of 12px instead of 12, 14 and 16px.

## 0.99.2 — viewing stats merged with the fake core's sync and preferences fixes

Merge of `feat/viewing-stats` (0.95.3 on that branch through 0.99.1, below) with
`main`'s 0.95.3 and 0.95.4 (test-only fake-core fixes, further below). No
behaviour of its own; one number for the combined tree.

## 0.99.1 — final-review fixes for viewing stats

**Fixed**

- The television's progress rule keeps the track's full height at any fraction.
- A day-based achievement is dated at the day's local noon, so a clock change
  cannot move it to the neighbouring day.
- A stats stamp above 2^53 - 1 is dropped on parse, and a stamp a write pushed
  past that range is not exported.
- The month total starts at the month's first day, so a day numbered 00 is not
  counted.
- A day row stops at a whole day on write, as every reader keeps it.
- A stats answer without its history or achievements shows the failure line.

## 0.99.0 — achievements on Android

**Added**

- Achievements on the phone's and the television's Stats page, derived in the
  core from the same rows and held to the web by the shared fixtures; the dot
  on the Stats rail item lights for one this device has not shown (the seen set
  is per device, never synced).

## 0.98.0 — achievements on the web

**Added**

- An Achievements section on the Stats page (earned with dates, then the next
  few with progress), `GET /api/profiles/{p}/stats` answers them with the
  stats, and a dot on the Stats rail link for one not yet seen. Kids profiles
  earn only finishing and exploring achievements.

## 0.97.0 — the Stats page on Android, phone and television

**Added**

- A Stats rail item between Genres and Settings and its page: this week, this
  month and all-time minutes, the last 30 days as bars, and the history.

## 0.96.1 — the core records, syncs and summarizes viewing stats

**Added**

- The core records watch time on its own position writes, syncs every device's
  rows and summarizes them over uniffi (`stats`).

**Changed**

- `set_progress` takes the local day as a new last argument.

## 0.96.0 — the web's Stats page

**Added**

- Viewing stats: both state engines count watch time between a title's
  position writes (state schema v11 on the web, v7 on the core) and sync it as
  two optional per-profile keys, `titleStats` and `dayStats`, of the
  `#mlib-state` documents. `SYNC_FORMAT` is unchanged; older readers drop the
  keys. Totals are sums of per-device rows, so a merge cannot double-count.
- A Stats rail item and page on the web: week, month and all-time minutes, the
  last 30 days, history (Started, Finished, Watched again). The pure rules and
  shared fixtures arrived first, on this branch's own 0.95.3, which is not
  the 0.95.3 released from main.
## 0.95.4 — the Android core fake fails a sync for a library it never stored

**Fixed**

- `FakeCore.syncState` answered every library with a clean, empty round,
  where the real core answers a library this device never stored with a
  failed one — read from the local list of stored libraries, before any
  connection, and as an outcome rather than a throw. The fake now answers
  the same, and `CoreContract` pins it against both cores. No test relied
  on the old answer: every one that syncs supplies its own `syncState`.
- `WatchSyncTest` now covers a round that pulled rows but failed to send:
  the core keeps and counts those imports "so the caller can reload", and
  the test fails if `WatchSync` ever skips the reload on a failed round.
  The existing pulled-rows case now also reports the send a real round
  makes after importing. Test code only; no app change.

## 0.95.3 — the Android core fake keeps preferences the way the real core does

**Fixed**

- `FakeCore` answered `preferences()` with nothing and `setPreference()`
  with `false`, so `PlayerPreferencesTest` carried its own in-memory core
  instead — one no contract checked, which accepted a choice for a profile
  nobody created where the real core's foreign key refuses it. The fake now
  keeps preferences by the real rules (trimmed and capped scope, name and
  value; a blank scope or name refused; a blank value forgets; a value for
  an unknown profile refused; a profile's removal takes its preferences),
  `CoreContract` pins them against both the fake and the real core on the
  tablet, and the test's own core is gone. Test code only; no app change.

## 0.95.2 — second channel release, for the playback check

No code changes: published so the TV box has an update waiting while a
title plays, to confirm it neither downloads nor installs until playback
stops.

## 0.95.1 — first Android release published to the library channel

No code changes: the first build sent with `scripts/release-android.sh`, so
the TV box's 0.95.0 release build has something newer to update itself to.

## 0.95.0 — television release builds keep themselves current from the library channel

**Added**

- Release builds of the Android app on televisions (Android TV, Google TV)
  check the channel's pinned `#mlib-app` release when the app comes to the
  front (at most hourly, never while something plays), download it verified
  by size and sha256 into `cacheDir/updates`, and install it over themselves
  through PackageInstaller when the app goes to the background; Android 12+
  shows no prompt. The permission is granted once by adb at TV setup
  (`adb shell appops set com.mediagram.android REQUEST_INSTALL_PACKAGES allow`).
  Phones and tablets never update themselves (Google Play Protect blocks
  app-driven updates from our signing key) and keep getting new versions by
  adb; debug and benchmark builds never update themselves either.
- Settings › System shows an "Updates" row wherever the updater runs.
- `mediagram publish-app` sends the APK pinned with a `#mlib-app v=1` caption
  (version, code, bytes, sha256, published_at) and unpins the previous
  release; index pins are untouched.
- `scripts/release-android.sh` builds the minified arm64 and armv7 release
  APK, checks it carries the release-key certificate, and runs `publish-app`.

**Changed**

- Android `versionCode` is derived from `versionName`
  (major x 1,000,000 + minor x 1,000 + patch), so the two cannot disagree.

## 0.92.2 — Android rows show what arrives in front of them

**Fixed**

- A row still at its start now shows its new start when a catalog refresh
  puts something in front: the tablet's Series "New episodes" row kept
  opening on Bones while Seinfeld and Boston Legal, newer, sat scrolled off
  to its left. A keyed `LazyRow` holds on to the item it showed first;
  `rememberRowState` (`ui-common`) moves the row back to its start instead,
  as the web player's rebuilt row does, and leaves a row the viewer has
  scrolled into where it is. Applied to the phone's New episodes, Popular,
  category, Latest/Recently added, film, documentary and Continue rows, and
  to the television's department and Continue rows.

## 0.92.0 — lesson subtitles move into bundles; subtitles backfill from folders or the channel

**Added**

- `mediagram subtitles move-inline` gives each lesson whose subtitles sat
  inline in the index a `#mlib-subs` bundle (track numbers unchanged) and
  removes the rows only after the bundle, read back from the channel, matches
  what was sent. Three mismatches stop the run with an error; one publish at
  the end.
- `mediagram subtitles backfill` now sends:
  - from folders, matching files to uploaded sets by size (a name-and-duration
    match is sent only when named with `--accept-fallback`);
  - with `--channel`, reading the German and English text tracks from the
    uploaded copy through a loopback server on the same Telegram session —
    MP4 first, `--mkv` for the rest, `--limit N` per run — and remembering
    sets that have none (`subs-none:<set>`);
  - `--redo <set>` replaces a bundle; the old message is deleted only after
    the index naming the new one is published (with `--no-push` its id is
    listed instead).
- Runs hold the upload lock, pace sends 2 s apart, publish every 100 sets and
  at the end, finish the set in hand on Ctrl-C (a second Ctrl-C quits), and
  stop with an error after five failures in a row; `--dry-run` writes nothing.
  ffmpeg and ffprobe run in their own process group, so Ctrl-C never cuts an
  extraction short.
- A channel read that ends early is a failure — never a short bundle and
  never a `subs-none` mark: ffmpeg exits 0 on a cut HTTP read, so channel
  extraction runs with `-xerror` and every wanted track must come out. An
  oversized track (over 4 MiB) is left out rather than failed, since every
  run would find it oversized again.

## 0.91.0 — the uploader attaches German and English subtitles when a set completes

**Added**

- At set completion (after the last part is up, before `--delete-source`), the
  uploader reads a film's, episode's or lesson's German and English text
  subtitles and sends them as one `#mlib-subs` bundle per set, recorded in
  `subtitle_files`/`subtitle_tracks` with a publish owed. Tracks come from the
  file the person named, read in one ffmpeg pass into a private temp folder:
  embedded `subrip`, `ass`/`ssa`, `mov_text`, `webvtt` and `text` streams, and
  sidecars named `<video>[ ._-]<language and flag words>.vtt|.srt`
  (`de|deu|ger|german|deutsch`, `en|eng|english|englisch`; `forced`, `sdh`,
  `cc`, `hi`; any other word means another video's file; `.vtt` beats `.srt`).
  Non-UTF-8 SRT sidecars and embedded tracks are read as Windows-1252 — ffmpeg
  otherwise drops every line with an umlaut and still exits 0.
- Forced is the flag, a `forced`/`erzwungen` title, or an embedded track with
  no forced flag or forced title (and not SDH) of at most 120 cues an hour
  (measured on 78 tracks: signs-only German runs 1–86, full tracks 442 and up)
  or a quarter of its language's densest track. SDH is the flag or a title
  naming SDH, CC, hearing or hörgeschädigt. Picture subtitles are skipped and
  counted. A failure costs only the bundle, never the upload.
- `subtitles::attach` takes a file or a URL, so the backfill can read an
  uploaded copy through a loopback server; URL reads time out after 60 s of
  silence and are never retried per track; sidecars are found for files only.
- Planning records the file the person named (`orig:<set>`), because
  completion deletes the remux and forgets the source. The key outlives
  completion until extraction is done, and `--delete-source` keeps the file
  while it is recorded, so a second process can never delete it mid-read.
- `remove` deletes a set's bundle message along with its parts.

**Changed**

- A lesson's `.vtt` no longer lands in `assets` at planning; it travels in the
  bundle like every other subtitle. Summaries are unchanged. Readers older
  than 0.86.0 (web) / 0.87.0 (Android) do not see bundled subtitles, so
  install this uploader only once every player is on those.

## 0.90.0 — Android: a CC button, the remote's captions key, and a Profile section in Settings

**Added**

- A CC button in the phone/tablet transport row and the TV tool row turns
  regular subtitles on and off, and the remote's captions key does the same
  from any player state, showing the controls briefly. The button appears only
  for a title with a regular subtitle track; the key does nothing (and
  remembers nothing) on a title without one. Forced lines keep following their
  own rule.
- Settings has a Profile section showing who is watching and that profile's
  default subtitle language (Off, German, English) — the same preference the
  web player's Profile panel writes, and since 0.89.0 synced between devices.
  Disabled until a profile is chosen.

**Changed**

- The player settings' size, backing and sync rows show for any title with a
  subtitle track that can show, forced-only titles included; the language rows
  still need a regular track.
- The phone transport row wraps instead of squeezing its last buttons to
  nothing on a narrow portrait screen.

## 0.89.0 — subtitle language and cue style follow the profile to every device

**Added**

- Subtitle language and cue style (size, backing, offset) now follow the
  profile to every device through the existing watch-state sync: an optional
  `preferences` list on each profile in the `#mlib-state` document, merged
  newest-write-wins per scope and name with the device-id tie-break, on both
  the web player and the Rust core. Audio, speed and framing stay per device.
  No format bump: older builds drop the key and keep syncing positions. A
  local write is stamped no earlier than the row it replaces, and the web
  player now runs a debounced sync round after a preference write.
- A preference row whose time is fractional or past 2^53 is dropped on read:
  beyond that a local write's `stored + 1` stamp stops advancing and the
  peer's row would win every tie.

## 0.88.4 — the Settings subtitle choice looks like the rest of the page

**Fixed**

- Settings › Profile › Subtitles was a bare browser `<select>` beside the
  page's pill controls. It now shares the season picker's pill style
  (`title-page.css`).

**Changed**

- `PREVIEW_SUBTITLES` takes several set ids, comma-separated, and
  `forced:<id>` lists only the forced track, so the whole subtitle
  walkthrough — the rule across two episodes of one show, a forced-only film —
  runs in one preview.

## 0.88.3 — the web player serves subtitle bundles

**Fixed**

- The player now builds its `SubtitleBundles` store at startup and hands it to
  the router, the catalog follower and the preload route (`src/index.ts`).
  Until now a title whose subtitles live in a bundle listed its tracks but
  answered no `.vtt`: phase 03 had built the store but could not wire it.
  Titles held in full have their bundles reconciled to disk at startup and
  after every catalog swap, so they keep their subtitles offline. The store is
  built even with the cache off; only the held copies need it.

## 0.88.2 — the web player stops fetching the same bytes over and over

What the viewer saw: `Sleeping for Ns on flood wait (Caused by
upload.GetFile)` in bursts of four whenever a title started or seeked — every
download slot hitting Telegram's limit at once. The limit counts requests,
not bytes, and every request asked for 512 KiB when Telegram allows 1 MiB.

**Changed**

- The cache chunk, and so the request a miss makes, is 1 MiB
  (`cache/key.ts`). The same bytes now cost half the `upload.getFile` calls;
  the series preload's one request a second now fetches 8 Mbit/s, not 4. The
  chunk size is part of the cache path, so the old `524288/` chunks are never
  read again; startup deletes any chunk-size directory but the current one
  (`retireOtherChunkSizes`), rather than leave it counted against the budget
  — 52 GB of 64 GB here.
- A fetch run stays 4 MiB (`MAX_RUN_BYTES`, now 4 chunks), so a cold seek
  waits for no more bytes than before.
- The channel index downloads in 1 MiB requests too.

**Fixed**

- The same chunks were fetched from Telegram many times over. ffmpeg opens a
  new range request for every seek while it finds its way around a file, and
  each one that landed on a chunk not yet fetched started its own fetch of it:
  one 4 MiB run went out 47 times in 45 seconds, all of them queued for the
  four download slots and drawing the flood waits that slowed the next. A read
  now waits for a fetch already bringing its chunks (`cache/in-flight-chunks.ts`).
  The same reproduction afterwards: 136 MiB fetched, 136 MiB cached, one flood
  wait. The series preload's own fetches are not shared — they are paced and
  yield to every viewer's read, so no viewer is left waiting on one.
- Telegram refuses any request that crosses a 1 MiB boundary of the file,
  whatever its size (`LIMIT_INVALID`; checked against the live API). Reads
  without a cache started on a 4 KiB boundary and broke on their second
  request after most seeks. Every read now starts on a 1 MiB boundary
  (`range.ts`'s `ALIGN`), which keeps each request inside one block.

The Android app still asks for 512 KiB: grammers 0.10 caps `chunk_size` there,
so matching this means a `upload.getFile` loop of the app's own.

## 0.88.1 — TV subtitle tests follow the track-based, off-by-default rule

**Fixed**

- `:ui-tv:testDebugUnitTest`'s three subtitle-cue tests now mock
  `SubtitleTrackSource.load(setId, track: Int)` and set up a forced track in
  the file's own audio language, or a regular track chosen by hand, rather
  than assuming the retired "first language wins" default. The two
  compatibility shims kept only for those tests —
  `SubtitleTrackSource`'s deprecated `load(setId, lang: String)` overload and
  `MediaSet.subtitleLanguages` — are removed now that nothing calls either.

## 0.88.0 — Measure existing titles before any subtitle backfill

**Added**

- `mediagram subtitles backfill <folder>... --dry-run`: matches local video
  files against every complete `movie`/`ep`/`docu` set in the local index by
  exact byte size first (a size shared by more than one set is ambiguous,
  never sent); an `.mp4` whose size names no set falls back to its parsed
  show/SxxEyy or title/year plus a duration within 2 s, only when that names
  exactly one set, and is listed apart from the matches — a later phase
  sends it only with an explicit per-file opt-in. Two files naming the same
  set are both rejected as a conflict. A header `ffprobe` of each matched or
  fallback source then counts its de/en text and picture-only subtitle
  tracks; the command prints a TSV per file plus totals by kind/container,
  and lists the de/en-subtitled sets no file matched. Nothing is extracted
  or sent — `--dry-run` is required until a later phase adds sending.
- `reports/uploaded-stream-headers.sh` gains a `subs` mode alongside `audio`:
  the same loopback-`serve` header probe, over every complete set whose
  `slang` lists de or en, counting the uploaded copy's own de/en text and
  picture-only subtitle tracks. Paired with the dry run above, a title's two
  rows say whether it already has subtitles in the channel, could gain them
  from a local source, or neither.

## 0.87.0 — Android: subtitle tracks, bundle cache, and the shared playback rule

**Added**

- `mediagram-core` reads a set's subtitle tracks (`catalog_subtitles`): a
  bundle's own `subtitle_tracks` row once uploaded, else its legacy inline
  `assets` rows in language order until then — a reader never needs to know
  which. `SetSummary` carries the tracks plus `alang`/`slang`, and
  `Core::subtitle_text(setId, track)` answers one track's WebVTT, `None` for
  legacy text and for a bundle it has to fetch first.
- The on-device bundle cache: one small file per set
  (`<data_dir>/subtitles/<sha>.json.gz`), sha-checked and written through a
  `.tmp` + fsync + rename, size-capped at 64 MiB rather than pruned on
  install so a pre-v13 push never wipes bundles already held. A corrupt or
  missing cache entry is refetched; two callers wanting the same bundle at
  once share one fetch through a per-sha lock.
  `Core::holdSubtitles(setId)` warms one set's bundle — wired into
  `CacheDataSourceWriter.write()`, so both series and film preloads take a
  title's subtitles along with its video. `Core::holdCourseSubtitles(setId)`
  warms a lesson's own bundle plus up to ten that follow it in its course's
  own order, sequentially — never the whole course, which can run to
  hundreds of lessons.
- Android ports the web's playback rule exactly (`SubtitleChoice.kt`,
  checked against the same shared fixture,
  `web/test/fixtures/subtitles/choice-cases.json`): subtitles off by
  default, a forced track in the playing audio's language shown regardless
  — even with subtitles off — a per-show remembered choice over a
  per-profile default, and a toggle-on rule that prefers this session's
  last regular track, then the profile default, then a track in the audio
  language, then the first one. The audio language follows the playing
  track when `AudioChoiceController` knows it, falling back to the set's
  own `alang` until it does.
- The Subtitles fact on a film's detail page and a show's summary
  (`slang`) now describes the file's own embedded tracks, distinct from
  the tracks a viewer can pick in the player (`subtitles`) — the same split
  the web player already drew.

**Changed**

- `crates/mediagram-core/src/api/channel/install.rs`'s capped download loop
  moved into `download.rs`, shared now by the index snapshot and a subtitle
  bundle fetch — one place enforcing a byte cap on anything downloaded
  through `iter_download`.
- `Core::set_text` answers only `"summary"` now; a subtitle track's text
  comes from `Core::subtitle_text`, keyed by position rather than language.

## 0.86.0 — Web player: subtitle files, the playback rule, picker, profile setting

**Added**

- The web player reads v13 subtitle tracks and fetches/caches their bundles
  through the existing Telegram fetch path: a bounded in-memory map keyed by
  `sha256` (so a title's forced and regular tracks share one fetch), backed
  by a disk store beside the chunk cache that is written only for a held or
  preloaded title. Every byte is verified — `sha256` shape and size checked
  before a fetch, the fetched bytes hashed before anything is written,
  decompression capped through `node:zlib` rather than `Bun.gunzipSync`,
  which has no such limit. A held title's next catalog swap reconciles its
  bundle back onto disk without ever deleting one; nothing is lost if a
  channel is pushed without the v13 tables.
- The default + toggle rule from a single shared fixture
  (`web/test/fixtures/subtitles/choice-cases.json`, the same one phone and TV
  are proved against): subtitles off by default; a forced track shows
  automatically in the audio's own language whenever no regular track is
  showing, including while regular subtitles are switched off — 'c' and the
  picker's Off row only ever touch the regular track. A per-show remembered
  choice, then a per-profile preferred language, decide what shows passively;
  'c' turns a regular track on to the last chosen this session, else the
  profile preference, else the audio language, else the first regular track.
- The subtitle picker offers Off plus the regular tracks only, never a
  forced one, and disappears entirely for a forced-only title — its style
  trigger (size, backing, sync offset) stays, since a forced track can still
  show. Settings → Profile gained a Subtitles row (Off/German/English),
  disabled with a "choose a profile first" hint until one is.
- New `/api/sets/:id/subtitles/:n.vtt`, keyed by a track's position in the
  catalog's own list rather than by language — several tracks per language
  are now possible. An index without the v13 tables still serves its legacy
  inline `assets` rows through the same route.

**Fixed**

- The film page's "Audio languages" and "Subtitles" facts were silently
  empty on every title: `languages()` required an actual array and was
  handed the index's raw JSON-string column. Parsed before use now, the way
  the show summary already did.

**Changed**

- `transport.js`'s subtitle picker, 'c' toggle and menu-building moved to
  `playback/subtitle-picker.js`; the rule itself is pure and lives in
  `playback/subtitle-choice.js`.

## 0.84.0 — Index v13: subtitle bundle tables, merge, publish guard

## 0.85.0 — Index v13: subtitle bundle tables, merge, publish guard

**Added**

- `library.db` schema v13: `subtitle_files` and `subtitle_tracks`, additive —
  every deployed reader keeps working against a v13 index, the web player's
  `EXPECTED_SCHEMA` included. A merge takes a channel bundle whose
  `uploaded_at` is newer than the local one, tracks replaced whole rather
  than filled row by row, since the two uploaders never split one set's
  bundle between them; a bundled set keeps no inline `assets` rows, and the
  channel-side exclusion stops a stale inline row from being refilled once a
  set is bundled.
- The subtitle bundle format itself (`mlib_spec::subtitle_bundle`): gzip'd
  JSON, one document per set, decoded through capped reads at every stage —
  compressed size, decompressed size, each track's cue text — before any of
  it is trusted, with its own channel caption (`#mlib-subs`) that collides
  with neither a part's marker nor an index snapshot's.
- A push or pull now refuses a channel index whose caption names a schema
  newer than the build understands, `--force` included; a pull that finds
  the channel missing its subtitle tables while the local index still holds
  rows records a publish owed and republishes to restore them, printing why.
- `ChannelRemote::send_index` is now `send_document`, taking bytes rather
  than a path: one send path for the index snapshot and, once the uploader
  writes them, a subtitle bundle — no second way to post a small document to
  the channel.

**Changed**

- `crates/mlib-spec/src/schema.rs` moved v7–v9 into `schema_versions.rs`
  alongside v1–v6, keeping both files under the crate's line limit as v13
  landed; a new version still lands in `schema.rs` itself, and the next one
  to force a move takes the oldest group there, not the newest.

## 0.84.8 — Faststart remux keeps every stream mp4 can hold

**Fixed**

- The faststart remux (`ensure_faststart`) no longer relies on ffmpeg's
  default stream selection, which kept one video and one audio stream and
  dropped every subtitle. The map is now built from a probe: every video
  stream that is not an attached picture, every audio stream, and one
  `-map` per subtitle stream whose codec the mp4 muxer accepts
  (`mov_text`, `dvd_subtitle`). A source whose mapped remux the muxer
  refuses — a stream that today's blanket copy would have silently
  dropped — falls back once to today's unmapped arguments rather than
  failing the whole upload.
- Added a one-off, read-only audit script
  (`plans/260930-0303-subtitles-for-films-and-series/reports/uploaded-stream-headers.sh`)
  that probes already-uploaded mp4 sets over a loopback `mediagram serve`
  and reports which lost an audio language under the old remux.

## 0.84.7 — the uploader refuses a channel index newer than it understands

**Added**

- `pull-index` and `push-index` (`--force` included) now refuse when the
  channel's own index caption names a `library.db` schema newer than this
  build's, naming both versions and asking for a reinstall rather than
  silently dropping rows it cannot read or overwriting them with an older
  copy.
- The index caption now carries the uploader's own version (`"uploader"`),
  so a push can be checked from the *other* machine's own pin without
  running a command there.
- `resume`, `verify --all` and merge-conflict resolution skip a set whose
  `kind` this build cannot decode — from a newer uploader, not corruption —
  and print one line naming the kind and how many were skipped, rather than
  aborting the whole run. Naming a set explicitly still fails on it.
- `rescan` and merge-conflict resolution now count and print captions whose
  `#mlib v=N` is newer than this build reads, instead of only a debug log.
- A set already finished on another machine under a caption version this
  build cannot read is refused rather than adopted or resent: `resume`
  now says to finish it on the machine that started it.

## 0.84.6 — Android TV: keep-alive withdrawn; stable card focus across reorders kept

**Changed**

- Home goes back to unmounting under a pushed frame and rebuilding on
  return, as it was before 0.84.1 — `TvHomeLayer`, `coveredLayer`,
  `heldWhile`, `LocalLibraryCovered`, `rememberArrivalReady`, the `arrived`
  re-arm-on-covered latch, the `PinnableContainer` pin from 0.84.5, and the
  generic bar-recovery rule (`barRequested`/`requestBarFocus`) are all
  removed. User decision after five box rounds (0.84.1–0.84.5) each fixing
  a different Compose mechanism that landed the remote on the bar's first
  pill instead of the stop a pushed frame was opened from — frame removal,
  a startup refresh resetting a just-granted arrival, a modifier's own
  presence toggling, a lazy layout deactivating a focused card's own slot,
  and, last, the cold-start first title-page return still losing focus with
  neither of those four fixes catching it. Full account in
  `docs/system-architecture.md` § Television differs and
  `plans/260929-0215-tv-web-look-chrome-home-departments/phase-04-tv-home-kept-alive-measure-docs.md`.

**Kept**

- Every card on this surface (Home's bands, a department's rows, a wall's
  own grid, cast/similar/search rows, the departments bar's own pills, a
  franchise row, and static choice leaves) still carries its own stable,
  always-attached `FocusRequester`, from 0.84.4 — a real bug independent of
  keep-alive: a reorder or refresh moving which card an arrival names would
  detach and reset the focused card's own modifier chain either way.

## 0.84.5 — Android TV: a lazy layout deactivating the just-focused card, and a generic recovery rule

**Fixed**

- Found on the box after 0.84.4: the cold-start repro (launch, Down to the
  first Recently Added poster, OK, Back) lost focus to the Home pill again,
  1/1, once the previous round's safety net was gone. Stack: a
  `SubcomposeLayout` — Home's own `LazyColumn` — deactivating a lazy item's
  slot out of frame, in a runnable it posts to run after the current one,
  even though the slot held the node arrival focus had just landed in;
  `FocusTargetNode.onReset` only clears when the node it is on holds focus.
  Fixed by pinning a band's own slot, through `PinnableContainer`, for as
  long as focus sits inside it — the same guarantee a lazy layout's own
  pinned items lean on internally, asked for here the public way instead.
  Not reproducible in Robolectric — its lazy-layout machinery never runs the
  out-of-frame executor a real device's own `Choreographer` does.

**Added**

- A generic rule at `TvLibraryChrome`, catching the shape all three bugs
  found so far this round share (frame removal, a modifier's own presence
  toggling, and this one) rather than a fourth: the bar gaining focus with
  nothing behind it that names this app's own reason to put it there — no
  directional/OK/Back key event, and no deliberate `requestFocus()` call
  onto one of the bar's own requesters (a `BackHandler`, or a sentinel in
  `TvCatalogNav.kt` restoring the search icon or ⋮) — sends the remote back
  to content instead of leaving it on whatever the bar's first pill happens
  to be. Verified in Robolectric with a forced `FocusManager.clearFocus`
  after an arrival with no key input, and confirmed a real Up-press still
  lands on and stays on the bar. Known gap, left for the box to confirm:
  the rule races the search-icon/⋮ sentinel's own restore after Back closes
  a frame that covers the chrome, in a way three different Robolectric
  settling strategies could not resolve either direction — the three tests
  for it are `@Ignore`d with the investigation left in place at
  `TvLibraryChrome.kt`.

## 0.84.4 — Android TV: the root cause of a reordered card losing focus

**Fixed**

- Found on the box: playing the second Continue card, then Back, lost focus
  to the Home pill every time — the reorder that plays it moves it to the
  row's own front, and every row on this surface (Home's bands, a
  department's rows, a wall's own grid, cast/similar/search rows, the
  departments bar's own pills, a franchise row, a settings choice, a
  profile tile, an accent swatch) attached its arrival `FocusRequester` to
  whichever card an index currently named and omitted it from every other
  one — so the moment that index moved, the modifier that had been on the
  focused card's own chain vanished from under it. Compose detaches and
  rebuilds a focus target's whole chain when a modifier structurally
  appears or disappears ahead of it, clearing whatever it held; the root's
  own focus search then lands on the first focusable it finds, the bar.
  Fixed at the source, everywhere this pattern appeared: every card carries
  its own stable requester now, always attached, so only which requester
  a caller passes changes, never whether one is there at all — replaces the
  three-frame safety net 0.84.3 added, which patched the symptom for one
  path and is no longer needed once every path's own root cause is fixed.
  Not reproducible in Robolectric — confirmed by hand-reverting the fix and
  re-running the test written for it, which stayed green either way, the
  same limitation already found and reported for the two regressions before
  it.

## 0.84.3 — Android TV: a safety net for the first return after a cold-start refresh

**Added**

- Found on the box after 0.84.2: on the very first return from a title page
  after a cold start — but not on later ones — focus still landed on the
  Home pill, 2/2. A startup refresh completing while the title page covered
  Home released a changed catalogue the moment Back uncovered it
  (`heldWhile`), and the resulting lazy-layout churn cleared the arrival
  grant's own request a few frames after it had already landed, past
  `TvRecentBand`'s own row. Not reproduced in Robolectric despite trying the
  box's own shape (a Recently Added list gaining an item, with and without a
  cover appearing for the first time alongside it) — Home's own arrival
  grant now asks again once, a few frames later, if nothing in it still
  holds focus by then: far sooner than a viewer could press anything to
  explain the loss honestly, so it never answers for a deliberate move to
  the bar instead.

## 0.84.2 — Android TV: a title-page return landed on the Home pill, not the poster

**Fixed**

- Found on the box, 3/3: Back from a title page (or a season, a collection,
  a franchise…) opened from Home returned focus to the departments bar's
  Home pill rather than the poster that opened it, Home left scrolled to
  Features/Continue with the poster's own row off screen. Root cause: the
  frame that removes the pushed frame from the composition is also the
  frame Android notices that frame's own focused view just detached, clears
  focus on the whole `AndroidComposeView`, and re-grants it to the first
  focusable it finds — ahead of whatever Home's own arrival effect asked
  for a moment earlier in that same frame. Fixed generically, not per
  effect: `rememberArrivalReady` (`TvArrivalFocus.kt`) delays "safe to take
  arrival focus" by one frame past a pushed frame's own removal, so a real
  return's request is the last one standing rather than the one the reset
  undoes.
- A second, separate bug the same fix uncovered: the catalogue's own root
  was reading and writing its restore keys at whatever depth was currently
  on top of the position stack, rather than always at its own fixed depth
  — harmless before this phase, since the catalogue only ever existed at
  the top; wrong now that it stays composed under every pushed frame. A
  return from two or three frames deep (an episode played from a show
  opened from Home) restored correctly regardless, by coincidence, until
  the arrival fix above made the correct depth matter.

## 0.84.1 — Android TV: Home kept alive under a pushed frame

**Added**

- The television catalogue's own root — the rail, the departments bar and
  whichever tab is chosen — stays composed and laid out under a title, the
  player, Search, Latest, Genres, Settings/System, a list or the menu page,
  rather than being torn down and rebuilt every time one of them opens and
  every time Back leaves it: hidden (not drawn, not focusable, its semantics
  cleared) and inert (its own `BackHandler`s off, the cover's rotation
  paused, its `CatalogUiState` frozen at the moment it was covered) while
  covered, so a return is a focus restore rather than a full
  compose/measure/place (`ui-tv/.../TvHomeLayer.kt`). Tab switches are still
  a rebuild, by design: a new tab must not inherit the old one's scroll.
- Every arrival effect this touches now re-runs on that same return, not
  only once per mount, which no longer happens: `TvWall`, the two kept
  tabs' own empty state, and the Collections/lists row all gained the key
  they were missing; Home's own arrival grant now re-arms itself the moment
  a pushed frame covers it, rather than staying spent from the first time
  the app ever opened it; and the chrome's own six sentinel restores
  (Search, ⋮, Latest, Genres, Settings, System) now wait out being covered
  before consuming their own restore key, so a Back from any of them still
  finds it there instead of a key already forgotten the instant that frame
  opened.
- DESIGN.md now documents the television's own chrome (rail, departments
  bar, cover remote, focus treatment) as its own section rather than only
  in passing beside the Pill and Artwork entries, and both the Wall Rule
  and its Don't now say plainly that Home's own curated bands and a
  department's own rows were never the shelf wall they describe.

## 0.84.0 — Android TV: department pages in the web player's own layout

**Added**

- Every television department pill — Movies, Series, Tutorials, Anime,
  Documentaries, Collections — now opens the web player's own department
  hero (kicker, huge title, a figures line, lead art fading in from the
  right, a pull-quote top-right) above the web's own rows, in place of the
  old, department-specific headers. The hero is fixed at 360dp (the web's
  own fluid clamp would fill most of a 540dp screen) and is never a focus
  stop itself — Down from the pill lands on the first row's own first stop.
- Anime and Documentaries stop being plain poster walls: Anime draws a hero,
  Continue watching, then every show and film as one wall with "Series" and
  "Films" headings sections (a show's plate opens the show; a film's opens
  the title page, never plays directly — a locked, deliberate difference
  from the web's own direct play). Documentaries draws a hero, Continue
  watching, one row per hand-set category (a folder opens, a single plays),
  Recently added, one row per folder ("All N →" when it holds more), and
  Standalone documentaries — every plate here plays on OK, the same as the
  web and the tablet.
- Movies' front page is a `LazyColumn` now, not a `Column` with
  `verticalScroll`; Documentaries' is too. Every department row is keyed by
  its own id, and each page carries its own `focusRestorer` so the rail's
  Right returns to the plate it left without outranking an explicit restore
  key naming a row further down.
- `heroArtOf`, the department hero's own spelled figures line
  (`moviesLineOf`/`showsLineOf`/`animeLineOf`/`documentariesLineOf`/
  `collectionsLineOf`) and `resumeCardsOf` moved to `feature:catalog`,
  shared by the tablet and the television rather than each keeping its own
  copy — the tablet's own Movies, Series/Tutorials, Anime and Collections
  hero lines now spell a count of twenty or fewer the way the web's
  `countOf` and Documentaries' own line already did ("four courses", not
  "4 courses").
- The departments bar's own bar-over-hero blend, until now Home's alone,
  now reads whichever department tab is showing too, through the same
  fixed hero height every department page draws.

**Removed**

- The two written-down differences from the web player — Anime and
  Documentaries drawing as plain poster walls with no category rows — no
  longer exist to record.

## 0.83.0 — Android TV: Home in the web player's own magazine layout

**Added**

- The television's start page draws the web player's own magazine layout
  instead of a plain row of "Latest films": a cover story under the
  departments bar (bleeding full-width, the bar reading translucent-to-opaque
  from its own scroll position), three feature cards, Continue watching
  beside a pull-quote, Recently added beside This month, then Latest series
  and Latest courses. Watch now plays straight away; + My List reaches
  `CatalogViewModel.setWatchlisted`, new on this surface; a focused dot in the
  cover's own pager shows its film. Home is now a `LazyColumn` of these
  sections rather than a `Column` that composed every row at once, with a
  cache window generous enough (six sections at most) to keep them all
  composed almost all the time on a 540dp screen.
- `CoverBlend` and the cover's own scrim moved to `ui-common` so the
  television's bar-over-cover bleed reads the same live measurement the
  tablet's own hero pages already do, and `spelledCountOf`/`FeatureKind`'s
  label mapping moved to `feature:catalog` so both surfaces spell a series'
  episode/season count and a feature's own label the same way.
- The open rail's own "Continue watching" row is no longer missing its
  count: its label pushed the number past the row's own clipped edge for
  want of a `weight(1f)` "My List" (a shorter label) never needed.

**Fixed**

- The television's own resume cards (Continue, Next up) now carry the
  offline badge held titles already show everywhere else on this surface —
  dropped by mistake when Continue moved from a plain row into this band,
  which would have been a silent loss of something a viewer relied on before
  pressing Watch now.
- Back from the player lands on the title just played, now first in Continue
  watching, and the row scrolls to show it. Home's cards were matched by
  position rather than by title, so focus stayed in the old slot and fell on
  whichever title had moved into it; the four home rows now key their cards
  by title.
- A title two bands carry at once (a new upload that is also trending) comes
  back to the band it was opened from, not the first one down the page.
- Home's own return focus is no longer turned into the bar's pill after the
  remote has passed through the bar. The chrome restored focus over bar and
  page together, and that restore always found the bar; the rail's Right now
  goes back to the side it was left from, the bar's pill or the page.
- Entering the cover from the rows below brings the whole cover into view, so
  its heading no longer sits under the bar.

## 0.82.3 — a runtime that rounds up to the hour no longer reads "2h 60m"

**Fixed**

- `humanDuration` rounded only the minutes left over after the whole hours,
  so a film of 2h 59m 40s printed as "2h 60m" and a 59m 50s one as "60m".
  It now rounds the whole runtime to minutes first and splits that, giving
  "3h" and "1h". The web player's `format.js` and Android's `TitleFacts.kt`
  had the same code, so the fix is in both; the TV cover on the box is where
  it was seen.
- The Android Movies department cut its "hours of film" total down to the
  whole hour while the web player rounds it, so the two could disagree by
  one. Android now rounds too.

## 0.82.2 — a backdrop kept only in the index's artwork table now shows on Android too

**Fixed**

- Android's backdrop resolution checked disk and disk alone, unlike a poster
  or a season poster, which already materialise from the index's `artwork`
  table on a miss. A title whose backdrop an uploader supplied only into
  that table — no packaged or fetched file on disk — showed its backdrop on
  the web player and not in the Android app; 12 titles on the current index
  were affected. Backdrop resolution now materialises the same way a poster
  does, closing the gap.

## 0.82.1 — the TV chrome could close the app before the remote landed anywhere

**Fixed**

- The new chrome's Back chain (0.82.0) only caught Back once the remote had
  genuinely reached content, the bar or the rail — every fresh mount of the
  chrome (arriving on Home, or returning to it from a title, the player, any
  pushed page) has a real gap, at least one frame wide, between that mount
  and arrival focus actually landing: none of the three regions has focus
  yet, the same shape a viewer genuinely resting on the rail leaves. A Back
  arriving in that gap fell through and closed the app uninvited. Fixed by
  tracking the rail's own focus alongside content's and the bar's, and
  catching (not redirecting) a Back while none of the three has settled yet.

## 0.82.0 — Android TV: the library wears the web player's chrome

**Added**

- The television's masthead is gone; in its place, the web player's own
  chrome: a left rail (icons alone until the remote reaches it, opening then
  to My List, Continue watching, Latest, Genres, Settings, System and the
  library's own tally) beside a departments bar across the top (Home, the
  shelves, Collections, search, the viewer's avatar, ⋮). Pressing a
  department pill swaps the page but keeps the remote on the pill — Down is
  what steps it into the page — and Back walks out one region at a time:
  content to the selected pill (or, on a kept wall, the rail's own active
  row), the bar to the rail, the rail unhandled so a further Back closes the
  app. The ⋮ menu keeps only the phone's three Android-only rows (Update
  library, TMDB key…, Start over) plus Preloads; every pushed page (a title,
  Search, Latest, Genres, Settings, System…) still fills the whole screen,
  rail included — a deliberate difference from the tablet, which keeps its
  rail beside a pushed frame (`docs/system-architecture.md` § Television
  differs). `TvFocus` gained two more shapes beside its square plate — fully
  round for a pill, and Settings' own rounded corner for a rail row — both
  cut from the same constant as the border drawn on top of them.
- `ChromeCounts` and the `RailItem` enum moved to `feature:catalog` and
  `ui-common` respectively so the television's own rail and departments bar
  can read the same counts and rows the tablet's rail already does, without
  either surface owning the other's copy.

## 0.81.1 — an upload-lock test that failed on a busy run

**Fixed**

- The upload-lock tests asserted that a lock is free the instant its holder
  drops it. It is, unless a test running beside them starts a child process
  (the `prepare` tests run ffmpeg) at that moment: the child holds a copy of
  every open descriptor until its `exec` closes them, and `flock` stays held
  through that copy for a moment. The two affected checks now wait up to a
  second for the release. Nothing in the lock itself changed; it had failed a
  pre-push run once.

## 0.81.0 — Android: Tutorials and Documentaries grouped by category

**Added**

- The Android app draws the same category rows the web player does: the core
  attaches `category` to every `SetSummary` (`mlib_spec::category_key`
  against the index's `categories` table, `None` for a film, an episode, an
  unfiled unit, or an index older than v12), carried through to
  `MediaSet.category`. On the phone and tablet, the Tutorials and
  Documentaries department pages gain one row per category after the
  Continue row — same alphabetical, natural-order rule as the web
  (`categoryRowsOf`, `android/feature/catalog/src/main/kotlin/Categories.kt`),
  held to the same shared fixture (`web/test/fixtures/categories/rows.json`).
  On television, the Tutorials front page gets the same rows between Continue
  and Popular/New; Documentaries stays the plain wall it already was — its
  own front page never became a rows page in the first place, the same
  reason Anime is a wall there.

## 0.80.0 — Tutorials and Documentaries grouped by category

**Added**

- The web player draws the categories 0.79.0's uploader can now set:
  `/api/sets` and `/api/search` carry `category: string | null` on every
  row (`null` for a film, an episode, or an unfiled unit, and for every
  row of an index older than v12). Once at least one course, documentary
  collection or standalone documentary in a department is filed, its page
  gains one strip per category, right after Continue — alphabetical,
  natural order, with an "Other" strip last for whatever is not yet
  filed. Nothing is filed yet: every existing library keeps rendering
  exactly as before, since a department with nothing categorised draws no
  rows at all. The rule (`categoryRows`, `web/public/lib/categories.js`)
  and its key derivation (`web/src/catalog/categories.ts`, a TypeScript
  twin of `mlib_spec::category_key`) are both held to fixtures the Android
  port will run too.

## 0.79.0 — courses and documentaries can be given a category

**Added**

- Schema v12: a `categories` table holding a hand-set label on a course, a
  documentary collection or a standalone documentary, keyed the way a
  unit's custom artwork already is (`department`,
  `title_art_key(show ?? title)`), so a category survives a re-upload or a
  resume and follows a course uploaded from two folders under one title.
  `add-course`/`add-docu --category "<name>"` file a unit at upload time;
  `edit <set-id> --category "<name>"`/`--clear-category` correct it
  afterwards, index-only. A name is trimmed, collapsed, refused empty or
  "Other" in any case, and a case-insensitive match of a spelling already
  used elsewhere in the same department adopts that spelling instead.
  `pull-index`/`push-index` merge the table last-writer-wins between two
  uploading machines. Uploader-only: no reader draws from the table yet.

## 0.78.0 — an Anime department on phone, tablet and television

**Added**

- Android draws the Anime department the web player already shipped in
  0.77.0: `shelvesOf` pulls anime out ahead of Movies and Series the same
  way it already pulls out Documentaries, and the shelf sits between Series
  and Documentaries — a hero, Continue watching, every anime series and
  every anime film. The tab hides at zero; genre pages, search, person
  pages, franchises, Similar, Continue, Next up and autoplay all still find
  an anime title where it actually is, and a kids profile that cannot see
  any of it gets no Anime tab. On television it draws as a plain poster
  wall, the same as Documentaries, rather than the Series-style department
  page phone and tablet get — a show-only page there would drop every anime
  film.

## 0.77.1 — Android: the core knows which titles are anime, not yet reachable from the UI

**Added**

- `mediagram_core::shows::is_anime`, a line-for-line port of the web
  player's own rule, held to the same fixture cases the web's own tests run
  (`shared_anime_fixtures.rs`). `SetSummary.anime` carries the verdict across
  the UniFFI boundary — computed in `store::editorial::enrich` from the
  index's genres and `original_language`, this device's own fetched sidecar
  as a fallback, and the index's `anime_overrides` — and lands on
  `MediaSet.anime`. An index older than schema v11 lists everything
  `anime = false`, same as it always has. Android-only: the web player
  already shipped this in 0.77.0.

## 0.77.0 — an Anime department for Japanese animation

**Added**

- The web player: Japanese animation (TMDB genre "Animation" plus original
  language `ja`, or a `mediagram edit --anime` override) leaves Movies and
  Series for its own Anime department — a hero, Continue watching, every
  anime series and every anime film, the same shape Documentaries already
  has. The nav tab hides at zero (no upload command points at an empty one);
  `#/anime` itself still renders the empty state. Genre pages, search, person
  pages, franchises, Similar, Continue and Next up all still find an anime
  title where it actually is; the home page's editorial picks stay
  Movies-only, the same rule Documentaries already followed. An index older
  than schema v11 shows no anime at all — Movies and Series read exactly as
  they did before this release.

## 0.76.0 — titles carry their original language, and anime can be set by hand

**Added**

- Schema v11: `shows.original_language`, TMDB's code for a title (`ja`, `en`,
  …), backfilled by `mediagram metadata` from the cached TMDB payload — no key,
  no network needed for a library `add` already resolved. A new
  `anime_overrides` table holds a hand-set decision that a title is, or is
  not, anime, kept apart from `shows` because that table's writer replaces a
  row whole on every `metadata` run. `mediagram edit <set-id> --anime
  yes|no|auto` sets or clears an override, keyed to the TMDB title so it
  covers every episode of a series, including ones uploaded later;
  index-only, `--dry-run` supported, refuses a set with no TMDB id or a
  course. `pull-index`/`push-index` merge both: `original_language` rides the
  existing NULL-fill, and overrides take whichever machine's `set_at` is
  newer. Readers on v10 or older simply do not see the column or table yet;
  no reader behaviour changes in this release.

## 0.75.5 — the television's episode rows play too

**Fixed**

- On the television, an episode or lesson row plays, on a show, a season and
  a course alike, as it does on the phone since 0.75.3 and on the web
  (`lessonRow`); it used to open a title page first. Back from the player
  lands on the row that was played. The television's own Continue rows still
  open a title page — `TvHome` documents that difference, and its Series and
  Tutorials pages keep to it.

## 0.75.4 — the app opens in the theme you chose

**Fixed**

- The window Android draws before the app's first frame follows the theme
  chosen in Settings › Appearance, not the device's own mode. 0.75.3 made it
  follow the device, so Dark chosen on a light-mode device opened on a light
  flash; the choice is now handed to the system as the app's own night mode
  (`UiModeManager.setApplicationNightMode`, API 31+), at startup and on every
  change. Checked on the tablet (light system, Dark chosen): the cold start
  opens dark. Below API 31 the window still follows the device.

## 0.75.3 — the phone after review, ported onto the redesign

The phone review's fixes from 2026-09-26, never committed until now, carried
onto the pages the home and department redesign rebuilt since. Fixes the
redesign had already made (Collections scrolling as one list, the department
hero's height, the Similar tab's empty sentence, no department highlighted for
Continue or My List) were left as they are.

**Fixed**

- The app opens in the right colours. The cold-start window is light on a
  light system and dark on a dark one (`window_ground`, per night mode), and
  always dark on the television, which is dark whatever the system says. The
  status and navigation bar icons follow the theme actually chosen in
  Settings › Appearance, live, not a guess made before Compose started.
- An actor's portrait no longer falls back to initials when its card scrolls
  away and back: a found portrait is remembered for the session.
- Every episode and lesson row plays, on a series page, a course page and a
  season page alike, as the web's `lessonRow` does; none opens a title page
  first.
- A Continue card on the Series or Tutorials page plays, like every other
  resume card; it used to open the title page.
- Popular and New rows appear on Series only, never on Tutorials, however
  many courses there are: the web's own `series && shows.length > ROW` gate,
  now in the shared model, so the television follows it too.
- A title opened from another title's Similar row opens on Overview, and
  going back finds the first one still on the tab and scroll it was left on.
  Each screen keeps its own saved state, dropped once it is popped.
- A series page opens on the season the resume point is in even when watch
  state arrives after the first frame, which it usually does.
- Film and documentary rows on the department pages mark what has been
  watched; they drew every card as unwatched.
- A title page's tagline is drawn over its art in the web's `--on-image`
  with a text shadow, readable in Light, and only on a wide window, as the web
  hides `.spread-quote` below 900px. The art is capped at 40% of the screen's
  height, so a landscape phone keeps the title and tabs above the fold.

**Tests**

- Accent colours are checked at 4.5:1 against the containers they sit on
  (`Sunk`, `LightSunk`, `LightPage`), not only the page.

## 0.75.2 — the cache server's set status, in files of its own

**Internal**

- `GET /v1/sets/{id}` and the store query behind it move into
  `http/set_status.rs` and `store/set_status.rs`. The 0.73.0 change that
  added them left `http.rs` at 224 lines and `store.rs` at 223, over the
  200-line limit `code_standards` holds every source file to, which failed
  the pre-push check. Nothing the route answers changed.

## 0.75.1 — `PreloadService` teardown, made robust

**Fixed**

- `PreloadService.onDestroy` now mirrors `onTimeout`'s own
  `pauseForTimeLimit()` call whenever the service is torn down while a
  preload is still genuinely outstanding (`FilmPreloading.hasWork` true at
  that moment) — previously only `onTimeout` (Android's own dataSync
  ceiling firing) did this; any *other* reason the service stops mid-work
  left the affected film reverting to a bare "Preload · N% held" pill
  instead of the already-designed "Paused — background limit" + Resume
  treatment. Guarded on `hasWork` itself so the service's own ordinary
  self-stop (once the queue empties) stays a no-op, not a blind call.

**Investigated, not a bug**

- A tablet device-verification pass had flagged `PreloadService` being
  torn down roughly 55–75s after every start, logged by
  `ActivityManager` as "Stop FGS timeout" preceded by a MIUI-only
  "does not have any types" warning — read at the time as a possible
  platform/targetSdk issue. Root-caused this pass: `dumpsys activity
  services` shows the service's own foreground type correctly held as
  `dataSync` (`types=0x00000001`) for its entire life; AOSP's
  `ActiveServices.maybeStopFgsTimeoutLocked` (the function behind that log
  line) is called from the *ordinary* `stopService`/`stopForeground`
  paths, not from the abuse-prevention timer itself (`onFgsTimeout`) — it
  is bookkeeping cleanup for a stop that already happened, not evidence
  one was forced. A clean, isolated repro on the same tablet confirmed the
  timing lines up exactly with the film's own completion (`FilmPreload:
  ... held` logged 119ms before "Stop FGS timeout"), i.e. this service's
  own `hasWork.filter { !it }.collect { stopSelf() }` stopping itself
  normally once the queue emptied. The MIUI "no types" warning does not
  reflect the real, correctly-typed service record either. No manifest or
  targetSdk change made. `PreloadService.onDestroy`'s new guard above
  stands regardless, as defense against whatever *does* someday stop this
  service outside the two paths it already expects.

## 0.75.0 — Android: the preload queue, made visible

**Added**

- `FilmPreloader` exposes its own queue as one ordered list — the running
  film first (its live held bytes and pause reason, if paused), then every
  waiting film in FIFO order — without touching any of the engine's own
  rules. A queued film's own label on the film page now names what it is
  actually waiting on instead of the bare "Queued": "Queued · after Der
  Pate, 36%" when nothing but the running film precedes it, "Queued · 2
  ahead" otherwise. Phone and TV alike; a tap still cancels.
- A Preloads page (phone/tablet and TV), reachable from the overflow menu
  (phone) or the TV menu once anything is running or queued — "Preloads ·
  n", present only then. Three sections, empty ones hidden: Preloading
  (title, bar, "x of y · n%", its own pause reason, Cancel), Queued (in
  FIFO order, Cancel), On this device (films fully held — the catalogue's
  own held set, Remove). Each row opens its film. An idle, empty page says
  nothing is preloading rather than showing three empty headings.
  Android-only, the web has no film preload.
- `NeedsSpace` now names the live cache budget beside what the film needs
  — "Needs 30 GB · budget is 8.0 GB · Try again" — the same figure the
  engine's own `fits` rule reads, so the reason a 30 GB film cannot start
  is visible without opening Settings first. A test walk against a real
  8 GB TV box budget is what asked for this.
- A film Android's own background time limit paused stays listed on the
  Preloads page — under Preloading if it was the one actually writing,
  under Queued otherwise — named "Paused — background limit" with one
  Resume action, rather than disappearing along with the rest of the
  queue the time limit clears. The engine reports these apart from the
  queue itself (`FilmPreloader.timeLimitPaused`), since pausing for the
  time limit empties the queue by design; the menu's own count includes
  them.
- A kids profile's Preloads page, menu count, and a queued film's own
  "Queued · after …" label all read only what that profile's own catalogue
  can resolve — a grown-up's own preload never surfaces there, the same
  reason it never appears on a kids profile's shelves.

## 0.74.0 — Android: Preload reaches the film page

**Added**

- A Preload control beside Play on a film's own page, phone/tablet and TV
  alike — the first thing on either screen that drives `FilmPreloader`
  (0.70.1). Films only (`Kind.MOVIE`, with a real size on record; a show's
  episodes already preload two at a time on their own): "Preload · 5.8 GB"
  idle, "Preload · 36% held" once playback alone has already put some of it
  in the cache, "Queued" waiting behind another film, "Preloading" with a
  thin full-width bar underneath on both surfaces ("2.1 of 5.8 GB · 36%",
  tap or OK to cancel), "Paused while playing" / "Waiting for Wi-Fi" / a
  background-limit pause (tap or OK resumes it) with the bar left standing
  through all three, "Preloaded ✓" with "Remove preload" in the phone's ⋯
  menu or a second TV plate, and "Needs 5.8 GB · Try again" — retryable
  the moment the cache budget is raised, not a dead end — beside a "Raise
  the cache budget" link straight into Settings › Storage. Reachable for a
  kids profile the same as Play is — it is not a household mark the way the
  editor's-choice pin beside it is. The phone's own pill row wraps
  (`FlowRow`) rather than crowding My List and ⋯ off a narrow phone once a
  Preload pill joins them.
- A quiet "Home server: x of y GB" line under the control once a paired LAN
  cache server actually holds some of the film (`GET /v1/sets/{id}`,
  0.70.0) — polled every 5s while the page is open and the film is
  actually writing, once on open otherwise, and not at all with the LAN
  cache off, no server paired, or an older server that has never heard of
  the route.
- `MenuScreen.Storage`: Settings opened straight to its Storage section,
  the same direct-section shape `System` already had — what "Raise the
  cache budget" actually opens.
- Android-only, by the same decision `FilmPreloader` itself shipped under:
  the web player has no film preload and gets none.

## 0.73.1 — Android: a film preload engine, not yet reachable from the UI

**Added**

- `FilmPreloader` (`:core:playback`): takes one film at a time into the
  device cache through the same strict `CacheWriter` writer `SeriesPreloader`
  already uses, now sharing one writer instance behind a `DownloadLane` so
  the two never write at once. `CacheWriter.cache()` blocks its own
  dedicated thread (`CacheDataSourceWriter`'s own dispatcher, not the
  preloader's worker), and is interrupted by cancelling the coroutine that
  called it — cancel, remove, and Android's own foreground-service time
  limit each cancel that one film's own `Job`, which reaches a running
  write, a metered-network wait, and a retry backoff alike. Per-film state
  (`Idle`/`Queued`/`Running`/`Paused`/`Done`/`NeedsSpace`/`Failed`) reads
  its held bytes from the cache on every observation, not once and
  remembered — a film already part-held from playback starts at its real
  percentage, a cancelled or removed one settles back to one just as
  honestly, and a `Done` film that eviction later took back stops claiming
  to be held. Pauses while a title is open in the player — playing,
  buffering, or paused by the viewer, any film, not only this one — and
  resumes once the player closes; pauses on a metered network instead of
  failing, checked both before a write starts and while one is running. A
  film's own whole size, not what else the cache happens to hold, decides
  whether it fits the budget (the LRU cache evicts older content to make
  room; only the title open in the player, if a different film, is
  reserved); a write failure backs off and retries a bounded number of
  times rather than giving up outright, since the core has no way to tell
  Kotlin a Telegram `FLOOD_WAIT` apart from any other transient fault.
- `PreloadService`: a `dataSync` foreground service that keeps a queued
  preload running while the app is backgrounded, started the moment
  anything is enqueued and stopping itself once the queue empties (staying
  foreground through a pause, since a `dataSync` service cannot be
  restarted from the background). Android's own 6h/24h ceiling for the
  type surfaces as a resumable pause rather than a crash. No
  `POST_NOTIFICATIONS` — the service runs regardless; its own notification
  is simply never shown, and a film page's progress bar is where a viewer
  actually watches it.
- `ActivePlayback`: feeds the engine what the player has open from a
  main-thread listener only — a film's own worker never touches the real
  `ExoPlayer` directly, which media3 does not allow off its own thread —
  and starts listening lazily, the first time a film is actually
  preloaded, so the catalogue merely being open never forces the app's
  player to build.
- Nothing in the app calls any of this yet: no button, no bar, no route
  into `FilmPreloader.enqueue`. The engine exists on its own; the film page
  that drives it is a later change.

## 0.73.0 — Cache server: a per-film status route

**Added**

- `GET /v1/sets/{id}` on `mediagram_cache`: `{"total","chunks_held","bytes_held"}`
  for one set, `total` null when the server holds no recorded total for it. A
  question, not a read — it touches no chunk's mtime and moves nothing in the
  LRU order, so polling it cannot itself change what eviction picks next.
  Answered straight from the in-memory index (already keyed per chunk) rather
  than a directory scan, since the index already makes a per-set tally cheap.
  Android's `LanChunkProtocol.setStatus` reads it the same lenient way
  `status()` already reads `/v1/status`: `null` for a 404 (a malformed id,
  or an older server without the route at all), a network error, or a
  malformed body — an id the server simply holds nothing of is a 200 with
  zeros instead.

## 0.72.1 — the department hero, in the web player's own layout

**Changed**

- Movies, Series, Tutorials, Documentaries, Collections and a franchise's
  own page open the way the web player's own department pages do: a lead
  title's art fading into the page from the left under the departments bar,
  an uppercase Fraunces name set as large as the cover's own, a Geist
  eyebrow, a Newsreader facts line, and that lead's own tagline as a
  pull-quote — top-right on a wide window, matching the web's own 900px
  breakpoint exactly (hidden below it, not kept visible, on a phone). The
  hero itself is never a tap target, on any of the six; only the quote's
  own credit opens the lead it names, the same as the web. Replaces the
  smaller, hard-edged hero these pages drew before, and the separate
  pull-quote block Movies, Series and Tutorials each drew under it — the
  quote is part of the hero now, so `PullQuote` is gone. A department's own
  name — one line always, "Documentaries" included — shrinks to fit its
  column rather than wrapping or truncating; a franchise's own name, never
  chosen to fit the way a department's is, wraps across up to three lines
  instead.
- A department tab bleeds its own hero under the departments bar the same
  way Home's cover does — the bar starts translucent and settles solid as
  the tab's own list scrolls the hero's bottom edge past the bar's, driven
  by that tab's own scroll position rather than Home's. A department with
  no lead art (or Solid artwork mode) keeps its bar solid from the top, the
  same as before.
- Every screen's own page ground moves from `colorScheme.surface`
  (`#151517` dark, `#FBF8F2` light) to `colorScheme.background` (`#0D0D0E`
  dark, `#F4F0E8` light) — the web's own `--paper`, which `surface` sat one
  step above. A department hero's own art already faded toward
  `background`; the page around it had not caught up to drawing on that
  colour until now, which is what the hard edge at the art's own bottom
  was.
- Collections gained the same kind of hero the four departments already
  have, crediting a franchise's own lead film, and its own franchise row
  and lists now scroll together as one page rather than a fixed column
  that could clip "＋ New list" off the bottom of a phone screen.

## 0.72.0 — Documentaries get their own place on Android

**Added**

- `Kind.DOCUMENTARY` for the index's own `docu` kind, which the Android app
  had been filing under Movies since documentaries themselves shipped
  (0.63.0) — a library's film count and film wall previously folded
  documentaries in with films for exactly that reason. A documentary plays
  and resumes like a film; a folder of them groups by show the way a
  course groups by folder, and anything uploaded on its own stays a plain,
  standalone title, the same split the web's own `groupDocumentaries` makes.
- A Documentaries tab, between Series and Tutorials, the same place the web
  player's own bar has carried it since 0.63.0 — the one department pill
  that is never hidden, reading "0" rather than dropping out of the bar for
  a library that holds none yet.
- The Documentaries department page: a hero ("Only in your library" ·
  "Documentaries" · a spelled count, not itself a link), Continue watching,
  Recently added, one row per folder ("All N" on the row's own heading opens
  it, the same course-style page a folder of lessons already opens), and a
  Standalone documentaries row for the rest — a Compose port of the web's
  own `renderDocumentariesDept`. Every plate here plays on tap rather than
  opening a title page, matching the web: nothing about a documentary comes
  from a provider, so there is no synopsis or cast worth a stop before
  playing it. An empty Documentaries library — every library, until someone
  uploads one — shows the same upload hint the web's own empty state does,
  on the phone and on television alike.
- Documentaries in search, between Series and Tutorials in the filter pills,
  the same order the web's own pills carry them in. A search hit had quietly
  stopped finding any documentary once `docu` moved off `Kind.MOVIE` here;
  it has its own group again now, playing on tap the same as an episode or
  a lesson row does.

**Changed**

- A film's Similar row and franchise link (`filmsOf`) now read the Movies
  shelf alone rather than every shelf's own films — what keeps a
  documentary, shelved on its own now, from turning up as "similar" to an
  unrelated film.
- A documentary folder gets its own collection key, distinct from a course
  or a show that happens to share its name — the two no longer resolve to
  whichever shelf is searched first.
- `runFor` (what a title not opened from a list or a search result plays
  into) now finds the collection that actually holds the set, not just the
  first one with a matching name — a documentary in a folder plays on
  through the rest of the folder, the same as a lesson or an episode does,
  and two collections that happen to share a name (a course and a
  documentary folder, or two shows) no longer hand a title the wrong one's
  run.
- The chosen tab is kept by its name rather than its plain position for the
  rest of a session — a profile switch, or a rail tap made while the
  library is still loading, now lands on the same tab regardless of
  whether a department shifted everything after it by one in between.

## 0.71.1 — the Android home tab, in the web player's own layout

**Changed**

- The phone/tablet home tab is rebuilt to the web player's own magazine
  front section, section for section: a cover story rotating through the
  day's featured films under the chrome (uppercase Fraunces headline at the
  web's own weight and optical size, eyebrow, deck, meta line, and three
  pills — Watch now plays the film, + My List toggles and reads back "✓ My
  List", Details opens its page), then the three editorial features (a
  wide lead plus two beside it on a tablet, one column on a phone; the
  second card alone keeps its own case rather than running uppercase),
  Continue Watching beside a pull-quote in one band, Recently Added
  (posters alone, no caption) beside This month's own numbered column,
  Latest series with its own captions, and Latest courses as a plain list
  — an index rather than posters, since a course carries no artwork of its
  own. Replaces the plain poster grid the tab drew before.
- A collection's own caption ("21 episodes · three seasons") now spells
  counts under twenty-one as words the way the web's own captions do,
  rather than printing every count as a figure.
- The tab's own scroll position is what the departments bar reads to
  decide how solid to draw itself over the cover, in place of a
  viewport-percentage heuristic an earlier build used, which stopped
  tracking the cover's real height once the cover stopped being a fixed
  aspect ratio.
- Fraunces across the whole app — not just the phone/tablet catalogue — now
  draws through static, pre-instanced font files rather than the variable
  font's own axis settings, which a device was found to ignore outright
  away from the font's own heaviest default instance. The shared design
  system carries this, so the television's own shelf headings and title
  names change weight the same way the phone's do.

## 0.71.0 — Android library chrome, in the web player's own layout

**Changed**

- The phone/tablet library's Material top app bar and serif tab row are
  gone. A tablet held wide gets the web's own left rail — wordmark, My List
  and Continue watching with their counts, Latest, Genres, Settings, System,
  then the library's own tally — beside a Geist pill bar (Home, Movies,
  Series, Tutorials, Collections, each with a count) laid over the Home
  tab's content; the bar starts translucent over the cover and settles
  toward solid as Home scrolls, and sits flush and solid above every other
  department. A phone or a narrower tablet gets the web's own ≤900px shape
  instead: the wordmark and icon-only rail row, a scrolling department pill
  row, then a search field and the avatar — the whole header hiding on
  scroll down and returning on scroll up, since a fixed three-row header
  would eat a phone screen the way the web's own static one never has to.
- The overflow ⋮ beside the departments bar now holds only the three
  actions the web has no counterpart for at all — Update library, TMDB
  key…, Start over — since every other destination it used to carry (My
  List, Continue watching, Latest, Genres, Settings, System) now has its
  own control right there in the rail or the header. A pushed page (a
  title, a genre, Latest opened this way) keeps its own back bar; on a
  tablet held wide the rail joins beside it and its own ⋮ trims to the
  same three actions, since the rail beside it now carries the rest — a
  phone or narrower tablet keeps the full menu there, with no rail to
  carry them instead. Settings and System still render without either, on
  every width.
- The rail's icons are the web's own line-drawn marks, traced into vector
  drawables at the same 1.4 stroke rather than redrawn from a different
  icon set.

## 0.70.2 — the one watch-state fake follows the core's rules

**Internal**

- `FakeCore`'s progress, watched marks, watchlist, Kids, editor's choice and
  collection stubs (`core:testing`) are no longer no-ops: a new
  `FakeWatchState` (its own file, so `FakeCore.kt` keeps its line budget)
  keeps them per profile, against a test-controlled clock that defaults to a
  plain monotonic count. `CoreContract` gains one case per rule — progress
  upsert and its non-negative clamp, newest-first order, finishing always
  re-stamping and clearing the position even on a repeat mark, taking a mark
  back leaving the position alone, the watchlist and Kids both idempotent
  and tombstoned, Kids shared across every profile, the editor's choice
  keeping one live pick, a list's rename/delete/membership refused off its
  owning profile — run against the fake now (`core:testing`'s unit test) and
  compiled for the real core's device run (`core:rust`'s `androidTest`) next
  phase. `WatchStateRepositoryTest` (`core:data`) drops its own hand-written
  `StateCore` for this one fake; two of its nine cases now check the actual
  written state on a second profile instead of a call-log string, which is a
  stronger proof of the same claim they always made.
- No behaviour change: this is test infrastructure only.

## 0.70.1 — a watched test that failed on a fast run

**Fixed**

- The web's "a finished show says when" test allowed the re-marked stamp one
  millisecond past the clock, but the test before it marks and un-marks the
  same title, and each of those clamps a millisecond forward — so when all
  three land in one millisecond the stamp is two ahead. The bound is now two,
  with the reason beside it; nothing in the state rules changed. It had
  started failing the pre-push run intermittently.

## 0.70.0 — more than one upload at a time

**Added**

- `upload_slots` (config, default 1): how many uploads may run at once
  across processes. Telegram limits upload speed per connection, not per
  account: measured with one film uploading beside the normal queue, two
  uploads together moved 26–31 MB/s against 12–13 MB/s for one, with no
  flood waits. Each slot is its own lock file; slot 0 is the historic
  `upload.lock`, so an older binary still running shares it and the total
  never exceeds the setting (`upload/lock.rs`).

**Fixed**

- Opening the Telegram session no longer fails when another process has the
  session file locked for a moment ("database is locked"); it waits and
  tries again, for up to about a minute (`telegram/client.rs`).
- `mediagram status` showed one upload with two running: both wrote their
  progress to one shared file, overwriting each other, and the first to
  finish deleted it. Each upload now keeps `upload-progress-<set>.json`,
  `status` reads them all (and the old shared file an older process may
  still write), and counts uploads as running while any slot is held.
- A part upload that Telegram rate-limits at the transport level (`bad
  status (negative length -429)`) is now waited out — 30 s, doubling to ten
  minutes, on a budget of its own — instead of being retried within three
  seconds and ending the whole run. Two seasons had stopped on it the hour
  two upload slots first ran (`upload/transport.rs`, `telegram/retry.rs`).

## 0.69.4 — closing the Settings/System redesign

**Fixed**

- Switching Settings sections on phone and tablet (Telegram → Appearance →
  Storage, and so on) could open the new section already scrolled to
  wherever the previous one had been left, instead of at its own top — the
  same bug the television's own Settings pane had already been fixed for.
  Each section now keeps its own scroll position again.

**Changed**

- `DESIGN.md` and `docs/system-architecture.md` now record the shipped
  Settings/System redesign: the Artwork picker's four modes, Settings'
  two-pane index and its lack of a top app bar, and where television's own
  Appearance answers fewer of the four questions than phone and tablet do.
  No other behaviour changed in this release.

## 0.69.3 — the television's Settings, in the same look

**Changed**

- The television gets the same Settings/System index the phone and tablet
  already have: a focusable column on the left — Telegram, Storage,
  Appearance, System, each with its own one-line status — beside the open
  section on the right, at ten-foot type and overscan-safe spacing. Moving
  the remote along the column only shows a section; Right or OK actually
  steps into it, onto its own first control. Left inside a row of controls —
  the accent swatches, the artwork cards — moves along that row first, only
  reaching the index once nothing is left of it; Up or Down at a section's
  own top or bottom edge stays put rather than falling through to the index
  above or below. Back from anywhere inside still comes straight back to the
  row that opened it, and each section opens scrolled to its own top. The
  overflow menu's System shortcut still opens straight to that row.
- Appearance gained the same Artwork question (Default/Blurred/Artwork/Solid)
  the phone and tablet ask, beside the accent swatches already there; a
  television still never asks Theme, since it stays dark regardless. The
  chosen accent and the chosen artwork now wear a light ring even when the
  remote is elsewhere — before, only a screen reader could tell which one
  was current.
- System re-reads every two seconds while its section stays the one shown,
  matching the web player's own poll and the phone/tablet's own release.
- The old single-scroll Settings and System screens, and their plain
  label/value rows, are gone — replaced by the same ledger look (a quiet
  label, its value, a soft rule beneath) the phone and tablet already draw.
- On the tablet, Settings' columns get room to breathe: the index is 280dp
  rather than the mockups' 320dp, the page margins are sized to the
  ≈1160dp a tablet actually has, and a section's columns sit side by side
  only while each keeps at least 320dp — the rest move to a second row
  instead of every column squeezing narrower.
- Storage's home cache server block reads the server's own `GET /v1/status`:
  what it holds against its budget ("1.0 MB of 10 MB (10%)") and how many
  chunks, on every surface that shows the block — the television's own copy
  included, which before this only ever read the connection line.

## 0.69.2 — Android Settings and System, in the web player's look

**Changed**

- Settings and System are one screen now, not two: on a phone, an index of
  four rows — Telegram, Storage, Appearance, System, each with its own
  one-line status — opens the one asked for, with Back returning to the
  index; on a tablet held wide, the index sits beside the open page the
  whole time, Telegram selected by default. The overflow menu's System
  shortcut still opens System directly, and Back from it leaves straight
  back to what was on screen, since it was asked for directly rather than
  found through the index.
- Every row and page now draws in the web player's own settings look: a
  huge uppercase title over a small tracked-caps line, quiet ledgers for
  facts, outlined pills for actions, and one soft-cornered "ledger" table in
  place of the plain label/value rows Settings and System used before.
- Appearance gained the web's Artwork picker (Default/Blurred/Artwork/Solid)
  — modelled and rendered since 0.69.1, now with a way to choose it — beside
  round accent swatches and theme cards drawn the same way.
- System re-reads every two seconds while its page stays open, the same
  interval the web player's own status panel polls at, rather than only
  once per visit.
- Television's own Settings/System follows in a later release.

## 0.69.1 — Android pages follow the web's Artwork setting

**Added**

- The web's fourth Appearance question — Artwork: Default, Blurred, Artwork,
  Solid — now has an Android answer, held per device beside theme and accent
  in the same preferences file. Blurred softens a hero's picture to colour
  and light (a real blur from API 31; a tiny decode upscaled by the crop
  below it, everywhere older); Solid drops the picture and its tagline quote
  from the title spread and a department's own hero, leaving the words on a
  plain page; the magazine home's cover story keeps its picture in every
  mode but Blurred, matching the web's own `.cover-stage`, which Solid never
  touches either. Artwork reads the same as Default on Android by design:
  the web's Artwork rule only changes its wide two-column spread, which
  Android does not have yet — the phone's spread is already the web's own
  narrow layout at every width, so there is nothing for the rule to move.
- Not yet: a way to choose it. The model, persistence and every hero's
  rendering are in place; the Settings picker that writes the choice is
  separate, later work.

## 0.69.0 — the Android app takes the web player's colours and type

**Changed**

- Every screen's dark palette is now the web player's own dark theme
  (`styles/theme.css`'s `:root`), not a warmer near-black tuned separately
  for the phone: pages read darker and cooler than before, most visibly on
  the catalog wall's ground and app bar. Two web tones without an Android
  equivalent, sidebar and rule-soft, are now carried too, for a settings rail
  still to come.
- Counts, labels, captions and other interface text — everywhere that isn't a
  title or a whole sentence — is now set in Geist, the web's own interface
  face, in place of Newsreader. Sentence-length text (loading, empty and
  failure messages) stays in Newsreader.
- A control — a button, an input, a dialog — now takes a 6dp corner, the
  web's own radius, through Material's `Shapes`. A plate is deliberately not
  a control and keeps its square corner.
- Not changed yet: the Settings and System screens' own layout, the ported
  Artwork setting, and plate corners, which stay square while the rest of
  the system moves to a soft 6dp — each is separate, later work.

## 0.68.15 — the web player loads into the page it is loading

**Fixed**

- Opening the web player showed "Loading your library…" over a row of grey
  poster boxes — the shelf layout the home page no longer has — and then the
  magazine home replaced it: one layout, then another. The loading state is
  now shaped like the cover story the first page opens with (the same dark,
  full-bleed block, the words where its title will be), and the page starts
  with the cover's dark-glass masthead, so the home fades in over the block it
  was waiting in. The first draw clears the cover look for any other page.
  The masthead also gets the cover's opening colours when its scroll timeline
  is idle, which on the one-screen loading state left black links on the dark
  cover.

## 0.68.14 — the Android catalog asks its core once per question

**Changed**

- The catalog listing (`Core::list_sets`) now carries every set's poster,
  backdrop and (for an episode) season poster already resolved to a path on
  disk — matching what the web player's `/api/sets` has always carried for a
  poster and a season poster. A backdrop is a known, pre-existing exception:
  it resolves disk-only on Android, where the web also counts one the
  `artwork` table alone carries (daBOB/mediagram#1 tracks closing that gap).
  `CatalogRepository` used to make one further `posterPath` crossing per set
  per artwork field to get there (poster, backdrop, and per season plate on
  the TV surface); it now reads the resolved fields straight off the record.
  A title's credits, a person page and search-by-name results carry their
  portraits the same way, so a cast list or a page of people costs the one
  crossing that fetched it, not one more per name.
- A new `Core::media_set(setId)` answers one set by id directly
  (`catalog::playable_set`'s own indexed lookup), replacing
  `CatalogRepository.mediaSet`'s former "list everything, then find it" —
  the player's five `mediaSet` calls opening one episode measured
  107–251 ms each against a ~1,160-set catalog before this; the id is now
  looked up without listing, enriching or crossing the boundary for every
  other set in the library.
- On a listing, the index's `artwork` table (custom poster/backdrop bytes,
  see §10.1) is read once into the set of keys it actually holds, rather
  than queried per set with a miss — a key the table does not hold is never
  queried about at all, not just once a snapshot with no table at all is
  ruled out.

**Internal**

- `Core::poster_path`, the per-key FFI method, is gone — nothing on the
  Kotlin side still resolves a key to a path itself, now that a listing and
  a one-set lookup both carry resolved artwork and credits carry resolved
  portraits. The internal resolver it wrapped survives as `store::poster_path`,
  still used for a single portrait fetch download; a title's credits, a
  person page and search-by-name results resolve their portraits through
  the batched resolver instead (`store::resolve_with`, reusing the
  connection and the artwork-key set that call already read), rather than
  reopening the index per name the way `poster_path` would on a miss.
- `SetSummary.backdrop_key`/credit records' `portrait_key` are gone,
  replaced by `backdrop_path`/`portrait_path` carrying the resolved value
  directly — nothing needed the raw key once nothing resolves it separately.
- TV season plates and the mobile `CollectionScreen` no longer take a
  `posterPath` lookup of their own; `SeasonPlate.posterPath` reads straight
  off the episodes the core already resolved it for.
- Artwork materialised from the `artwork` table is now written beside its
  final name and renamed into place, not written to the name directly — a
  listing and a `mediaSet` call can now resolve the same key at the same
  time, each against its own connection, and a reader must never see a
  half-written file at the name it is about to open.

## 0.68.13 — the Android app speaks to its core through the generated interface

**Internal**

- `CoreClient` and `DefaultCoreClient` (android/core/data) are gone. Every
  ViewModel and repository above `core:data` now reaches the generated core
  through its own `CoreInterface` directly; the 7 call sites where it uses
  unsigned integers (`refreshLibrary`, `refreshCatalog`, `totalSize`, `read`,
  `fetchMissing`, `person`, `fetchPortrait`) convert at the call site instead
  of through a wrapper. The close fence — retire local state, then release
  the native handle, once, with a failed retirement left open for retry —
  moved into `CoreProvider`, which already owned every production close;
  `StoredCoreProvider` is now generic over a type that is both `CoreInterface`
  and `AutoCloseable`, since the generated interface itself has no `close()`.
- A new module, `core:testing`, holds the one fake of `CoreInterface` every
  other module's tests now build on (`FakeCore`, plus `FakeCoreProvider` and
  two same-shaped aliases, `ResolvedCoreProvider`/`CatalogCoreProvider`),
  replacing six separate per-module fakes and five `mockk<CoreClient>`
  doubles. `FakeCore` keeps the real contract where tests touch it — `NotFound`
  reading past a set's end or an unknown set, the same for `totalSize`,
  `revokeSession("0")` refused — checked by a shared contract suite run once
  against the fake (`core:testing`'s own unit test) and once against the real
  generated `Core` on a device (`core:rust`'s `androidTest`, next to
  `CoreLoadsTest`).
- No behaviour change: this is the seam the app talks to the core through,
  not what either side of it does.

## 0.68.12 — Android preloads what the web player preloads

**Fixed**

- The Android player preloaded episodes the web player never would. Played
  from a hand-built list or the Kids wall, it walked the list and took the
  next two episodes it found; and it walked past anything that was not an
  episode to find two. The web player — the reference — preloads only while
  an episode plays through its own show, only the next two positions, and
  only those that are episodes, because the preload fetches in the
  background from a flood-limited account. Android now keeps the same rule
  (`PlayerViewModelPreload.kt`, after `playsNext`).
- Behind it: an up-next switch stored a show's own run on the player frame
  as if the viewer had picked it by hand, so "played from a list" could not
  be told apart after the first episode. `LibraryPositions.replacePlayer` now
  keeps a run only when the frame already had one.

## 0.68.11 — what plays next and what is preloaded are one answer

**Internal**

- The web player's choice of what plays after a title, and of what the
  server is asked to preload while it plays, moved out of `app.js` into
  `web/public/lib/playback/plays-next.js` as one pure function, `playsNext`.
  The rule it keeps is unchanged: the next two series episodes, and nothing
  for a lesson, a documentary or a hand-built list, because the preload
  fetches in the background from a flood-limited account. The browser half of
  that rule had no test before; `web/test/plays-next.test.ts` now pins it,
  beside the "next" it must always agree with. `app.js` is 30 lines shorter,
  and its line ceiling came down with it.

## 0.68.10 — the web player's addresses have one home

**Internal**

- The hash address format — `parse`, `href`, `go` — moved into one module,
  `web/public/lib/address.js` (+ `address.d.ts`). `drawRoute` (`app.js`) now
  dispatches on a typed address instead of splitting `location.hash` by hand,
  and every card, crumb, pager and `location.hash =` that used to build a
  `#/…` string itself (about 47 sites across 16 files) now calls `href` or
  `go`. The three separate show-openers in `app.js` are one function,
  `openShow`, now. The format itself is unchanged — every address the app
  accepted before still parses to the same page, an already-bookmarked link
  still opens where it always did — this only gives the format one owner.
  `docs/web-player.md`'s address table was also wrong in three places (search
  took a query string rather than a path segment; a list's own route was
  listed twice, once wrongly; a season's route was described as an episode's)
  and missing four real pages (`#/documentaries`, `#/continue`, `#/watchlist`,
  `#/system`); corrected, and `web/test/address.test.ts` now parses every row
  in it, so the table cannot drift from the code again. Its two Movies rows
  were wrong too: `#/movies` is the department's front page, and the paged
  shelf is always numbered from `#/movies/page/1`.
- One address opens something different: a section named after a built-in
  object property (`#/constructor`, `#/toString`) used to pass for a real
  section and then fail to draw, leaving a blank page. It now opens Movies,
  as every other unknown section does.
- `pager.js` lost `parsePage`, which `address.js` now does alone, and the
  `section` argument its links never used.

## 0.68.9 — a conversion no longer pulls the whole film at once

**Fixed**

- A title converted in copy mode ran ffmpeg at 7.4x real time, reading its
  input through the player's own stream route as fast as the Telegram link
  allowed: about 700 `upload.getFile` requests in 73s on one measured title,
  enough to trip 9 flood waits. Playback itself was unaffected — the decoder
  stayed far ahead — but a seek meanwhile queued behind those flood-slept
  requests, and the conversion fetched the whole film for a viewer who might
  stop after ten minutes. Conversions now read at up to twice real time after
  a 30-second burst (so start-up and a seek's restart are as quick as
  before), on ffmpeg 6.1 or newer; an older ffmpeg is detected once at
  startup and left unpaced rather than have every conversion fail on an
  option it does not recognise.

## 0.68.8 — the System page counts real reconnects only

**Fixed**

- The System page's Reconnects counter climbed by about one every 9 seconds
  while the player sat idle, with nothing actually reconnecting — the main
  connection's socket never closed or redialed the whole time. Cause:
  `teleproto`'s keepalive loop treats any gap since the last pong of 5s or
  more as "just woke from sleep" and announces a fresh connection on success,
  but the loop itself only ever pings every 9s, so that gap was always past
  the threshold and the "woke from sleep" branch fired on every ordinary
  ping. Patched the vendored dependency (`web/patches/teleproto@1.229.0.patch`)
  to raise that threshold above the ping interval, so it only fires on an
  actual gap — a suspended laptop, a backgrounded tab. No connection was ever
  dropped; only the count was wrong.

## 0.68.7 — an uploaded title arrives with its cast

**Fixed**

- Uploading a film or a show recorded its description but not its cast or
  a film's franchise; those came only with the next `mediagram metadata` or
  `sync-index`, so titles uploaded since the last run showed no Cast tab
  (nine series added one evening, for instance). The upload now records
  cast and franchise with the description, once per title, the way
  `metadata` does; a provider that will not answer costs the tab, never the
  upload. Titles already uploaded without cast get it from the next
  `mediagram metadata`.

## 0.68.6 — finishing a title is one write, on the web and on Android

Architecture review candidate E.

**Fixed**

- Finishing a title (the credits rolling, or "mark watched") was two writes:
  the position deleted, then the completion recorded. A second write that
  never landed — a dropped request on the web, the Android app killed in
  between — left the position gone with no completion, and the completion is
  the only thing that beats another device's older copy of that position, so
  the next sync brought the finished title back onto Continue. Marking a
  title watched now clears its position in the same transaction, on the web
  player's server as in the Android core (which gains an explicit
  transaction), and both players send the one write. Taking the mark back
  still leaves a position alone.

## 0.68.5 — the web player's library session has one home

Architecture review candidate D.

**Internal**

- The catalog a profile sees, and keeping it current, moved out of
  `web/public/app.js` into `web/public/lib/library-session.js`: the fetch and
  diff of `/api/sets`, the kids filter, grouping into shelves, the coalesced
  `/api/events` stream (open only while the tab is visible), and holding a
  redraw back while the player or a list picker is open. `app.js` keeps
  rendering, DOM counts, the colophon and routing, reached through the new
  module's `onData`/`onRedraw` notifications and a `hold()`/`release()` pair
  the player and list editing each take one of. The ordering bugs of the last
  week (coalescing, the wait-until-close redraw, one event stream per visible
  tab) all lived in `app.js`'s shared state between unrelated concerns, which
  is what this module now contains on its own. A few behaviours did change
  along the way: becoming visible again now also refreshes the editor's
  choice, not just positions; a title finishing while it plays updates its
  shelf's count at once instead of waiting for the shelf itself; and startup
  no longer asks `/api/player` twice. A `drawn()` on the module settles a
  redraw the player or list-editing hold owed the moment `app.js` draws it
  anyway, so a hold releasing afterwards does not draw the page a second time.
  Behind a small browser port (`library-session-port.js`), so the module's own
  tests (`web/test/library-session.test.ts`) run without a DOM.

## 0.68.4 — course lessons named with an outline number

**Fixed**

- `add-course` read `6.10 – Deep stage` as number 6, so every lesson in a
  chapter named `6.1`, `6.2`, … `6.10` collided, was renumbered in text order
  (`6.1, 6.10, 6.2`) and kept "10 –" in its title. A dotted prefix now counts
  by its last segment (lesson 10, titled "Deep stage"), and a dash or colon
  after the number is dropped from the title (`media/file_names.rs`).
  Courses already uploaded under such names (Wall Street Story) have their
  lessons stored under the old numbers: re-running `add-course` on them
  would compute different identities, so re-running is not safe for them.
- `add-show` filed a double episode (`S09E19E20`) as E19 alone, so `status`
  reported E20 missing. It passes each episode's number explicitly, and an
  explicit number dropped the range the file name gave. A number equal to
  the name's own start episode now keeps the range
  (`metadata/episode_value.rs`).
- `prepare --mp4` failed on every file carrying a Blu-ray (PGS) or DVD
  subtitle: an mp4 holds subtitles only as text, and ffmpeg refused the
  whole file ("Error opening output files: Invalid argument"). Picture-based
  subtitle tracks are now left out of an mp4; text ones are still converted
  (`media/prepare/plan.rs`).
- `prepare` rejected a correct result as `MissingLanguage("eng")` when the
  video track was tagged `eng` beside German-only audio: the languages the
  result must keep were read from every kept track, picture included. They
  now come from the kept audio alone (`PreparePlan::expected_audio_languages`).
- `prepare --mp4` also failed on a Matroska attachment — an embedded font,
  or a release's `.nfo` — or a data stream: an mp4 cannot carry them and
  ffmpeg refused the whole file. They are now left out of an mp4 too;
  chapters are not streams and still travel (`media/prepare/plan.rs`).

## 0.68.3 — a set completes in one transaction

Architecture review candidate C. Review:
`plans/reports/code-reviewer-260927-0345-set-lifecycle-review-report.md`.

**Fixed**

- Completing a set was three writes with three failure policies: the set
  marked complete, then its remux forgotten (a failure ignored), then its
  source forgotten (a failure fatal, after the set was already complete).
  It is now one transaction that also records the publish the set is owed,
  so a set is either pending with a source to resume from, or complete with
  nothing left behind and a publish owed; a failed completion leaves it
  pending and resumable.
- `rescan` completing a set it finds whole in the channel now forgets the
  source an interrupted upload recorded, so no stale path stays in the
  index (and in every snapshot pushed from it).
- A set removed while it was uploading is no longer reported "added" when
  its last part lands, and its source file is not deleted as if it were.
- A remux that cannot be deleted is named in the warning, to delete by hand:
  it sits beside the original when no temp directory is configured.

**Internal**

- `index::lifecycle` is the one module that spells a set's `source:` and
  `tmp:` meta keys (spellings unchanged, and pinned by a test, since
  existing indexes resume through them); planning, uploading, rescan, the
  upload session and `remove` go through it. `run_set` reports whether the
  set completed, so the upload session no longer re-reads the status, and
  the `finish_from` pass-through is gone.

## 0.68.2 — the series preload stops tripping Telegram's flood limit

What the viewer saw: `[INFO] Sleeping for Ns on flood wait (Caused by
upload.GetFile)` every few seconds while a show or tutorial episode played,
with the background preload of the next two episodes as the likely cause of
occasional stalls (`plans/reports/debugger-260927-0310-web-getfile-flood-wait-report.md`).
The preload's whole-episode download shared the same 4-slot `DownloadGate`
as playback but held a slot continuously and issued requests back-to-back,
fast enough on its own to trip the limit even with no other reader active.

What changed: the gate now has a `background` lane (`telegram/download-gate.ts`)
that never starts fresh, and never holds a freed slot, while any foreground
read (playback, readahead, the audio-track probe, transcode) is running or
queued — the series preload (`cache/series-preload.ts`) runs in that lane
(`telegram/part-fetch.ts`'s `backgroundFetcher`). The preload also paces
itself to one 512 KiB request per second, regardless of the gate, so it
cannot flood Telegram by itself either.

## 0.68.1 — a completed set is owed a publish the moment it lands

Review follow-up to 0.68.0
(`plans/reports/code-reviewer-260927-0325-upload-session-review-report.md`);
the entries below under 0.68.0 describe the result.

## 0.68.0 — one upload session behind every uploading command

Plan: `plans/260927-0302-upload-session-module/` (architecture review
candidate A). Terms: `CONTEXT.md` (Upload session).

**Changed**

- `add-show`, `add-course`, `add-docu`, `finish-set` (behind `add`) and
  `resume` run through one upload session. Each item takes the upload lock
  on its own and re-reads what the index holds once it has it, so a file
  added meanwhile goes between two episodes, and a background `add` whose
  set `resume` finished first finds it complete (and deletes its file when
  asked) instead of failing.
- A failure while sending, after the transport's own retries, stops the
  session: the rest of the walk is not tried (each would fail the same way),
  what completed is published, and the command says how many items were not
  reached. A missing or changed source still blocks only its own set.
- An item counts as uploaded only when its set completed; `add-docu` on a
  single file no longer publishes when its set did not complete.
- A session publishes once at its end, over the connection it uploaded with.
  Every set it completes is owed a publish the moment it lands, recorded in
  the local index, so a walk interrupted after that (Ctrl-C mid-show) still
  leaves the publish owed, and the next session pays it even with nothing of
  its own to upload. It skips the publish while another upload is running
  (one pin instead of two); the debt stays until a publish settles it.
- Output: `resume` says "set X added" for each set it completes, as every
  other upload does, and "already finished by another upload" for one it
  finds done; `finish-set` says "set X added" only once the set completed;
  `add-docu FILE` names the file before planning it rather than the resolved
  title after. `resume` also fails when a set could not be resumed at all.

**Internal**

- `upload/session/` replaces `Uploader`, `finish_with`, `finish_one` and
  `upload::resume::pending`; `course::upload` is the one walk `add-course`
  and `add-docu` share. Tests: `tests/upload_session.rs`, and the source
  checks in `tests/upload_finish.rs`, through the session with a fake link.

## 0.67.1 — re-running `add-docu` on a folder no longer uploads it again

**Fixed**

- `add-docu` on a folder records its episodes as `docu` but looked them up as
  course lessons (`tut`), so a re-run never saw what it had uploaded and sent
  the whole collection again as duplicate sets. The lookup now takes the kind
  the walk records (`set_lookup::lesson_status`).

## 0.67.0 — one module pulls and publishes the channel index

Plan: `plans/260927-0146-channel-index-module/` (architecture review
candidate B). Terms: `CONTEXT.md`.

**Changed (breaking)**

- `push-index` always pulls the channel index first, as every publish after
  an upload already did. `--merge` is gone (it is the default now), and so is
  `--check`: `pull-index --dry-run` reports what the channel holds that this
  index lacks, naming the first few sets. `--force` still replaces the channel index without pulling.

**Fixed**

- The uploader chose "the channel index" differently from the players: it
  read only the pins, so a snapshot an interrupted publish left unpinned was
  invisible to it though every player showed it, and it took a member's
  pinned post and a snapshot dated in the future at face value. It now reads
  the pins and the marker search like the players, and chooses with the rule
  that now lives in `mlib-spec` (`index_caption::newest`), which core
  delegates to and the web player's fixtures check.
- A publish landing from another machine while this one was under way was
  refused; it is now pulled in and the publish goes ahead. One that keeps
  landing (three times) fails the publish, sending nothing.
- Two background uploads on one machine could publish at the same moment.
  Publishing now takes a `publish.lock` beside `upload.lock`.
- A publish made two Telegram connections and downloaded the channel index
  twice. It now makes one, and downloads nothing when the channel index is
  the one this machine last pulled or published. A pull that fails, or that
  leaves a conflict unresolved, does not count, so the next publish pulls
  again.

**Internal**

- `crates/mediagram/src/channel_index/` replaces `commands/pull_index`'s
  helpers and `telegram/{index_publish,index_guard,download_index,unpin}`.
  The channel sits behind a `ChannelRemote` port with a Telegram adapter and
  an in-memory one; `tests/channel_index.rs` covers the round trip, including
  the refused and the silently ignored unpin.

## 0.66.4 — transcoding fits pictures larger than UHD

**Fixed**

- A title larger than UHD (screen recordings at sizes like 4784x2464) could
  not be converted for the browser: VAAPI refuses anything over 4096 wide,
  and a frame that size is past every H.264 level. The transcode now scales
  such a picture down to fit inside 3840x2160, keeping its shape, before
  encoding (and before the VAAPI upload); anything smaller passes through
  untouched (`web/src/transcode/args.ts`).

## 0.66.1 — the web player turns its pages cleanly

**Fixed**

- Going to another page from partway down one could blank the screen for a
  moment before the new page snapped in. The page turn was a view transition,
  and the scroll offset moving under it (clamped to a shorter page) drew its
  snapshots out of place. It also lifted the page above the masthead and rail
  while it ran. The new page now rises in on a plain CSS animation of `main`
  (`web/public/lib/page-turn.js`).
- A page gone to opened at the offset of the page left, clamped to its
  length. It now opens at its top, and Back or Forward returns to where the
  page was left.
- A vertical stripe crossed the backdrop of a film page and a department
  front page while its art faded in: the art's entrance zoom reached past its
  box, outside the paper gradient over it. The art box now clips it.

## 0.66.0 — the editorial departments on Android, phone and television

Pays what 0.62.0 left "Owed to Android". Plan:
`plans/260926-1330-android-editorial-departments-parity/`; TV review and device walk:
`plans/reports/code-reviewer-260926-1835-tv-editorial-parity-review-report.md`.

**Added**

- Core read API for credits, people, franchises and lazily fetched portraits (a person's
  portrait is fetched the first time a Cast row or person page shows them, then cached).
- Phone and television: department pages (Movies, Series, Tutorials) with a hero, film pages
  with Overview/Cast/Similar/Details tabs and "Part of <franchise>", series pages with
  Episodes/About/Cast/Similar, person and franchise pages, Collections with franchises and
  lists, grouped search (Films, Series, Tutorials, People, Collections, with filters), Latest
  and Genres. The television's Home takes the web's magazine layout.
- Settings › Appearance: theme and the seven accents on the phone; the television stays dark
  and takes the accent only (user decision).

**Fixed (television, found in review and on the real box)**

- Every build crashed at launch: a view model declared in `ui-tv`, which runs no Hilt
  processor. The television now uses `feature:catalog`'s own.
- Back returns to what was opened — a search result below the fold, a show, person or
  collection from search, a cast member or similar title (with its tab) — and department
  pages no longer take the remote from Search or the Menu.
- Rows show every title instead of six; the cast row scrolls; Home, Movies and Series arrive
  on their hero inside the overscan margin; tab labels stay readable when the row has focus;
  Collections insets its lists once; long rows compose lazily for the box's CPU.

## 0.65.1 — sync-index no longer stops before its push

**Fixed**

- `sync-index` failed at step 4 with "…library.before-channel-merge-….db
  already exists; not overwriting a backup". It pulls twice in one process,
  usually within one minute, and both pulls chose the same backup name. A
  second backup now takes the next free `-2`, `-3`… name, and the first is
  still never overwritten (`pull_index/backup_path.rs`).

## 0.65.0 — sync-index, merge-first publishing, progress lines

**Changed**

- Every publish after an upload (`add`, `add-show`, `add-course`, `add-docu`,
  `resume`) now pulls the channel's index in first, then pushes
  (`pull_index::merge_and_publish`). Before, a push from the other machine
  in the meantime got the publish refused ("the channel's index holds N set(s)
  this index does not"), which is why uploads ran on one machine at a time. Two
  machines on 0.65+ can now upload at once. A push landing between the pull and
  the publish is still refused by the guard, never dropped. Keep the two
  machines on different folders, since nothing detects the same file uploaded
  on both.
- The refusal message now suggests `push-index --merge` first, then `--force`.
  The hint after a failed publish says `sync-index`.

**Added**

- `mediagram sync-index` pulls the channel's index, runs `metadata` and
  `posters`, then pushes, so one command does what took four. Takes `metadata`'s
  `--refresh-older-than`. A failed artwork fetch is reported and does not stop
  the push, since that art never leaves this machine.
- `metadata` and `posters` keep a progress line on the terminal: count,
  percentage and time left (`describing 451/908 (50%) · eta 2m10s`,
  `fetching 5200/8718 (60%) · eta 2s`). They draw nothing when piped. The line
  is `term::count_line`, shared by both.

## Unreleased — 0.64.0

The television surface, from `feat/android-tv-ui`.

**Added**

- The Android TV surface: `:ui-tv` renders the same `feature:*` ViewModels as the
  phone with `androidx.tv:tv-material` — setup and sign-in, "Who's watching?", the
  masthead and Home shelves, walls, title/series/season pages, the full-screen player
  on remote keys, search and genres, and the Menu's System, Settings, TMDB key and
  Start over. Back always lands on the row or card that opened a screen. See
  `docs/system-architecture.md`, "The television surface".
- TV Settings: the cache location picker ("Where"). A USB drive shows up only when
  set up as *removable* storage; Android never lists adopted (internal-format)
  storage in `getExternalCacheDirs`. Checked on the real box with a 512 GB stick.
- TV Settings: the home cache server block — status, on/off, and the address and
  pairing token each asked as a text question. `lanCacheStatusLine` moved into
  `feature:system` so the phone and the television share one sentence.
- TV Settings: active sessions, as the phone has them — this device marked, a
  second press on another session's row to revoke it.
- TV TMDB key: a blank answer is ignored rather than clearing the stored key
  (the keyboard's action key also just closes the keyboard on a remote);
  "Clear stored key" is its own row behind a confirmation.
- A `benchmark` build type: minified and not debuggable like a release, but
  debug-signed so it installs over a signed-in debug install. A debug build felt
  slow on the TV box.

## 0.63.0 — documentaries and custom artwork

Schema v10, the `artwork` table, `mediagram artwork`, `add-docu`, and the new
`Kind::Docu`. **Web:** a Documentaries department in the top bar (between
Series and Tutorials), artwork-table images served before TMDB files, tutorial
cards with their own art, and a Documentaries group in search. Unnumbered lesson
and part names sort naturally (`Teil 2` before `Teil 10`).

**Schema**

- Schema version 10 (`mlib-spec`): new `artwork` table `(key, mime, bytes)`,
  additive over v9. `READABLE_SCHEMAS=[6,7,8,9,10]`; `OLDEST_READABLE_SCHEMA`
  stays 6. Readers tolerate v9 and earlier (the table is simply absent). A
  channel merge carries missing keys the same way it already carries missing
  credits and franchises (`index::merge_artwork`).

**Added**

- **`Kind::Docu`**: a documentary recorded from a TV station, never looked up
  at any provider (a TMDB film with the documentary genre stays `Movie`). A
  standalone file is titled from its name, exactly like a movie; a file inside
  a collection folder is grouped and numbered exactly like a course lesson
  (`Kind::Tut`), sharing `add-course`'s walk, identity and dry-run machinery.
  Gains its own display code (`C02E03`), `edit --kind` target, and label.
- **`mediagram add-docu <file|dir>`**: a file uploads one documentary; a
  folder uploads a collection (e.g. "Terra X"), grouped by the folder name the
  way `add-course` groups by course title. Summaries and subtitles via the
  same sidecars a course lesson reads. `poster.*`/`backdrop.*` at a
  collection's root become its artwork. Flags: `--title`, `--cid`,
  `--dry-run`, `--no-push`, `--no-remux`, `--variant`.
- **`mediagram artwork <set-id|title> --poster <file> --backdrop <file>
  [--clear]`**: custom poster/backdrop bytes, stored in the index and
  overriding TMDB's own art when both exist. Resolves to the existing
  `tmdb-…` key when the target has a provider id, else `title-{slug}` (the
  same slug `add-course` derives a default collection id from). 1 MB cap per
  image; the uploader asks for a resize rather than storing a larger one.
  `add-show` and `add-course` pick up `poster.*`/`backdrop.*` from a folder's
  root the same way.
- `mlib_spec::package::title_art_key`: the one place a title-with-no-provider-id
  art key is derived, called by the uploader and by `mediagram-core`'s
  `poster_key_for`. `poster_key_is_valid` accepts `title-{slug}[-bg]` beside
  the existing `tmdb-…` shapes.
- Android/core `poster_path` checks the `artwork` table before falling back to
  a TMDB fetch, writing a hit into the artwork directory once.

## Unreleased — 0.62.1

- **Navigation**: every link appears once. The departments (Home, Movies, Series,
  Tutorials, Collections) live only in the top bar, which now carries the Collections
  count; the side rail keeps the viewer's shelves and utilities (My List, Continue
  watching, Latest, Genres, Settings, System).

## Unreleased — 0.62.0

Pending merge on feat/editorial-departments branch: web player department pages,
feature pages with tabs, Cast via schema v9 credits, franchises, search paging
and grouping, Settings shell, dark-first theme system.

**Schema**

- Schema version 9 (`mlib-spec`): `shows` gains `collection_id`, `collection_name`,
  `series_type`; new `credits` table (908 titles, 11,706 cast/crew/creator rows,
  portraits at 185px); new `franchises` table (202 franchises, 363 shows grouped).
  `READABLE_SCHEMAS=[6,7,8,9]`; `OLDEST_READABLE_SCHEMA` stays 6. Readers tolerate
  v8 (tables and columns optional). Both uploaders and all Android installs must
  run ≥0.62.0 before any v9 push/export; installed Android builds refuse v9 packages.

**Added**

- **Department pages** (`#/movies`, `#/series`, `#/tutorials`): headline, tagline,
  genre pills, and shelves grouped by popularity/newness. Movies shelf paged
  (`#/movies/page/N`; page 1 is plain `#/movies`), showing 48 films. Series and
  Tutorials list every held show/course at the foot. No Popular/New rows when
  count ≤ 12.
- **Feature pages** (film, series): full-bleed TMDB backdrop, tagline over
  artwork, title, runtime/network, rating, description. Tabbed interface:
  Overview (description), Cast (credits), Similar (recommendations), Details
  (metadata). Tabs keep selection and focus on every redraw. Cast tab only when
  credits exist (schema v9 required).
- **Cast** from v9 credits: cast tab lists top 12 by billing order with character
  names, circular 185px TMDB portraits (`tmdb-person-<id>.jpg`). People search
  returns cast and crew, circular cards, filtered to titles the profile can see,
  link only when the person has a detail page.
- **Person pages** (`#/person/<id>`): portrait, name, filmography split into
  Films and Shows, both filtered to profile visibility.
- **Franchises** (via `belongs_to_collection`): Collections page lists TMDB
  franchises (≥2 films held) and user-created lists. Franchise detail shows
  large cards per film with watch state. Link renders only when franchise has ≥1
  viewable film.
- **Search** grouped by type (Movies, Series, Episodes, Lessons, People,
  Collections), with type filter pills in memory (not in hash).
- **Settings page** (`#/settings`, in the rail for everyone): Appearance (theme
  Dark/Light/Auto, 7 accents, artwork mode) and Profile (who is watching, Switch
  profile); plus **Library & Telegram**, the 0.61.0 admin-gated settings page as a
  tab, shown only when `/api/settings` answers (own network). Its separate rail link
  is gone. Appearance is stored per browser, not per profile.
- **Theme system**: dark-first with light variant via `data-theme` (Dark/Light/Auto)
  set by `lib/appearance-boot.js` before first paint. Accent system: 7 contrast-tested
  swatches (coral, blue, violet, teal, green, amber, rose), each pair 4.5:1 in both
  themes. Artwork-backed blocks (cover, features) read the same in both via fixed
  on-image colours.
- **Pager**: Movies shelf and department pages use sequential page links
  (`1 · 2 · 3`); back, reload and shared links land on the page.

**Changed**

- The home page now reads as a magazine front: rotating cover story on a TMDB
  backdrop, three single-title features (Editor's choice, Trending, Staff pick),
  Continue beside a pull-quote, Recently added beside "This month". Every label
  and line comes from catalog; none invented. Layout is fixed height, never
  horizontal overflow at 375/768/1024/1440px.
- Rail changed: utilities (My List, Continue, Latest, Genres, Settings) stay
  full-height; departments (Home, Movies, Series, Tutorials, Collections) moved
  to a two-row header on phone (no bottom tab bar).
- Series seasons: `<select>` replaces season poster wall; season URLs
  (`#/series/<show>/<division.title>`) unchanged.
- Film button keeps "Resume from 2:20"; series button reads Resume / Continue /
  Play SxEy.
- Settings (Appearance/Profile/admin tabs) merged with legacy settings-menu
  (Telegram/cache tabs admin-only; conflict resolved as single page).
- Versions bumped: `Cargo.toml` (workspace root), `web/package.json`, `android/app/build.gradle.kts`.

**Fixed**

- High: kids profile no longer sees credits for adult-film leads in people
  search; people search returns only titles visible to the profile, counted
  server-side; person page empty state shown instead of name/portrait when no
  visible films.
- High: franchise link renders only when ≥1 film of that franchise is in the
  viewable library (not dead-end on single-film franchises or kids-filtered
  franchises).
- High: title-page tabs now keep selection and focus across redraws triggered by
  watch-state changes (My List toggle, pin, SSE position update).
- Medium: `credits::upsert` now transactional (DELETE + INSERTs in one
  `unchecked_transaction`, fixing potential partial-credits on interrupted
  metadata run).
- Medium: async pages (person, franchise detail) cache by id and render
  synchronously when cached, eliminating blank-page and scroll-reset on redraw.

**Owed to Android**

Department pages, feature pages with Cast, person pages, franchise pages, and
search grouping. Plan: `plans/260926-1330-android-editorial-departments-parity/`.
Android must accept v9 before any push. Existing Android builds refuse v9
packages until updated to ≥0.62.0.

**Older versions 0.61–0.58:** merged into `main` on 2026-09-26. See
[`project-changelog-2026-09-24-to-26.md`](project-changelog-2026-09-24-to-26.md).

## 0.57.0

**Added**

- The Android app gets the web player's magazine home page (Surface Parity):
  - a cover story on TMDB backdrops, with a pause control;
  - Editor's choice, Trending on TMDB and Staff pick features;
  - a Continue Watching strip of landscape cards with progress bars
    (Continue and Next up merged, as on the web);
  - a pull-quote tagline and a Recently Added row.

  Title pages open on a backdrop band, with "Make editor's choice" (hidden on
  kids profiles). The picks are a Kotlin port of `editorial-picks.js`, pinned to
  the web by shared JSON fixtures with exact seeded outputs
  (`web/test/fixtures/editorial-picks/`). Verified on a tablet: 855 backdrops
  fetched on the device.
- The phone fetches backdrops too: w780 on phones, w1280 on tablets
  (`resolve_backdrops` now takes a width). `SetSummary` carries `backdrop_key`,
  `tagline`, `rating` and `popularity`.
- The editor's choice syncs through the phone's watch state as well
  (`editorsChoice` in the core's sync record, same one-pick rule as the web).
  Shared watch-state fixtures cover it.

**Known difference:** a pinned episode's feature card opens its title page on
Android, where the web opens the show. This is written down in the code.

## 0.56.0

**Added**

- `push-index` and every command that publishes (`add`, `add-show`, `add-course`,
  `resume`, `finish-set`) first read the channel's newest index. They refuse
  when it holds sets this index lacks, since pushing would remove them from
  every player and phone. `push-index --force` replaces it anyway;
  `push-index --check` runs only the check and sends nothing. On 2026-09-25 the
  check reported 265 sets this machine lacks.
- `mediagram pull-index [--dry-run]` merges the channel's newest index into
  this machine's, so either uploading machine can publish the whole library.
  The rules:
  - It adds channel-only complete sets, but only those whose part messages
    still exist in the channel (a removed set is not brought back).
  - It re-reads sets that differ between the machines from their Telegram
    captions, in part order.
  - It adds missing shows and fills empty show fields; text is filled only
    from a row in the same language.
  - It never touches machine-local `meta`.
  - It is one transaction, preceded by a backup that is never overwritten:
    `library.before-channel-merge-<time>-<pid>.db`.

  `push-index --merge` pulls first, then pushes. Its guard then allows the
  sets the merge proved removed. The guard now counts only complete sets, as
  another machine's unfinished uploads are no titles.
- `mediagram metadata --refresh-older-than <DAYS>` asks TMDB again for cached
  answers older than that, so popularity (Trending), ratings and taglines stop
  being frozen at first lookup. A refresh that cannot reach TMDB keeps the old
  answer. It needs a TMDB key; without the flag the cache keeps everything, as
  before.
- `bun run preview` in `web/` (`scripts/preview.ts`): the real player pages over
  copies of this machine's channel snapshot and watch state, with real
  artwork and no Telegram, for UI work without touching the running player.
- A line-limit check for `web/` (`test/code-standards.test.ts`): new files stay
  under 200 lines, and the 28 files already over it are capped at their
  current size, so they can shrink but not grow.
- `bun run typecheck` (`tsc --noEmit`) in `web/`; TypeScript is a dev
  dependency. The one standing error (a JSON fixture typed as plain strings) is
  fixed.

**Changed**

- Package readers accept any index schema at or above the oldest they read,
  not only those listed. Schema changes only add optional columns; a breaking
  change moves `format`, which stays exact (`docs/mlib-package-v1.md` §7).
  Installed players and phones no longer stop updating at each bump.
- The home pull-quote prefers taglines of 90 characters or fewer.

**Fixed**

- Redrawing the page already showing no longer flickers. That happens when
  another device's watch state arrives, a pin changes, or the catalog
  refreshes. `lib/redraw.js` hands each loaded image to the new node showing
  the same picture, and marks the page `settled` so entrance animations don't
  replay; a turn of the cover still fades. Measured on the preview: 21 of 21
  images kept, no new poster requests.
- The phone's description store no longer records a lower schema when an
  older app opens a file a newer one wrote. After a downgrade and upgrade, the
  newer app used to replay a migration and fail on every open.

**Changed** (docs)

- The web player's architecture moved to `docs/web-player.md`;
  `system-architecture.md` §7 points there and is 528 lines. Changelog entries
  from 2026-09-14 to 2026-09-23 moved to two archive files. Every doc is now
  within the 800-line budget.

**Removed**

- A React Doctor CI workflow and `doctor` script under `web/` (not a React app;
  `web/.github` is never read by GitHub). `web/.claude/` and `skills-lock.json`
  are ignored.

## 0.55.6

**Changed**

- The artwork path `/api/posters/<key>.jpg` is built in one place,
  `artworkUrl` in `lib/catalog/plate.js`. Seven hand-written copies across the
  plate, film page, series header, title band, Featured reel and home modules
  now call it. Module-internal constants and helpers in `editorial-picks.js` and
  `home-features.js` are no longer exported, and the dead `.page-title` selector
  is gone. No visible change.

## 0.55.5

**Fixed**

- Images flickered just after opening the player at its bare address. Startup
  assigned `location.hash = "#/home"`, which fired `hashchange`, so the page was
  built twice about 100 ms apart. The second build replaced every image inside
  a view-transition cross-fade. The address is now set with
  `history.replaceState`, so the page is drawn once and the bare address leaves
  no history entry.

## 0.55.4

**Changed**

- Cleanup of the home page code, with no visible change:
  - The poster rows are a `strip` option of the shelf grids, and Recently Added
    passes `captions: false` instead of hiding captions with CSS.
  - The override block at the end of `home.css` is merged into the rules it
    overrode.
  - The feature facts line that was built and then hidden is gone.
  - The shared `.sr-only`, `initialOf`, and `--progress`, `--tint-active` and
    `--icon-search` tokens replace inline copies.
  - The poster rows hold 8 cards; wide cards and lists keep 6.

## 0.55.3

**Changed**

- The home cover story grows again: 650px at a 1024px-tall window
  (`--cover-height` clamp(620px, 63.5vh, 705px)).

## 0.55.2

**Changed**

- The home page's cover story is 20% taller (`--cover-height` clamp(528px, 54vh,
  600px), 84vh on a phone); the rail beside it follows.

## 0.55.1

**Changed**

- The web home page follows the magazine reference more closely. The cover is
  one band (about 45% of the viewport) beside a rail that runs only as deep as
  the cover; everything below takes the full width. The rail carries line
  icons and Home. Search is a magnifier that opens into a field, and the
  profile is an initial in a circle. Continue Watching cards carry their title,
  episode and progress bar over the picture. Recently Added is one row of eight
  posters. Section headings are sans; feature and cover standfirsts are upright
  serif. The cover's eyebrow reads "Featured today", which is true: its films
  are chosen by the day.

## 0.55.0

**Added**

- The web player redesigned as a digital entertainment magazine, dark-first
  with a light "paper" variant. Home is a front section: a rotating cover
  story on the film's TMDB backdrop (its title, tagline, year, rating), three
  single-title features (Editor's choice, Trending on TMDB, Staff pick),
  Continue watching beside a pull-quote of a real tagline, then Recently added
  beside a numbered "This month". A library rail holds the reader's own
  shelves; a sticky department bar holds Home, Movies, Series and Tutorials,
  dark glass over the cover that settles as it scrolls away. Film and series
  pages open on a backdrop band with a serif title, italic tagline and a
  drop-capped overview. Every route, element id and label the page code
  reads is unchanged. Newsreader Italic is newly self-hosted.
- "Make editor's choice" on film and series pages: one household pick that
  leads the home features, synced between devices like the Kids mark
  (`/api/editors-choice`, watch-state schema v8). Kids profiles are not
  offered it: the pick is the household's. Unpinning means no pick, even after
  a merge brought another device's. Android does not have it yet; see the
  plan's parity note.
- Backdrops: `mediagram posters` now also fetches each film's and series'
  wide TMDB artwork at w1280, stored beside its poster as `<key>-bg.jpg`
  (`tmdb-movie-550-bg`), from the details payload already cached, so it makes
  no new metadata requests. Catalog rows carry `backdrop`. The export package
  and the phone's on-device fetch leave backdrops out, by using the
  posters-only `resolve_posters`: the package has a 64 MB cap, and the phone
  has no hero to show one in yet. They serve the web player's magazine home
  (`plans/260925-2014-web-player-magazine-redesign`).
- Index schema **v8**: `shows.popularity`, TMDB's popularity as of the cached
  payload, which ranks the "Trending on TMDB" pick. It is optional to
  every reader, as `certification` is. `mediagram metadata` backfills it from
  the cache. Web catalog rows also carry `tagline`, `rating` and `popularity`.

**Fixed**

- The home page's empty-library check read `length` off the row totals, an
  object, so a library with nothing in it never showed its empty state.
- Package readers accepted only the oldest and the newest index schema, not
  those between. `SUPPORTED_SCHEMA` (Rust) and the web's `supportedSchema`
  were `[oldest, current]` checked by membership, so the v8 bump would have
  refused every v7 package. Both now use the full range,
  `mlib_spec::schema::READABLE_SCHEMAS` and `READABLE_SCHEMAS` in
  `web/src/catalog.ts`, and a test holds each to it.
- The player's startup poster count no longer counts backdrops, which sit in
  the same directory.

## 0.54.0

**Added**

- The Android web-parity work, merged: search and genre pages, audio and
  subtitle choice, the player's settings sheet, up next and queues,
  fullscreen gestures, picture-in-picture and a media session, series
  preload with offline badges, notes, profile removal, List/Grid shelves and
  "Mark finished" on the phone. Detail is in the dated entries for
  2026-09-24 and 2026-09-25 below. A state file an earlier pre-release build
  left at version 3 without the `kids` column gains it on open.
- "Mark finished" on the web player's Continue shelf. Each title there has a
  quiet word beside it that does what reaching the credits does: the resume
  position goes and the title counts as watched, synced like any other watch
  state. For a film finished on another device, or one given up on, that
  would otherwise sit on the shelf until played to the end. The player's own
  end-of-title path now calls the same function. The phone's Continue wall
  has it too, under each title (see the Android web-parity entries below).

**Changed**

- Redesigned the web library with a desktop sidebar, a separate search/profile
  toolbar, compact Continue and Next up cards, wider poster shelves, and
  responsive phone layouts. Interface text uses self-hosted Geist; the
  Mediagram wordmark is preserved. Light/dark appearance follows the device.
  Search now has a persistent label and keyboard users can skip to the library.
  Film actions appear before long descriptions. Routes, library data, saved
  List/Grid choices, and playback behavior remain the same.

**Removed**

- The Kids shelf, on the web and the phone. A kids profile shows the same
  titles, so the shelf only repeated it. The player's "Kids" mark stays on
  grown-up profiles, for letting an unrated title through.

**Fixed**

- A film or show page with no poster no longer shows a navy gradient block on
  the paper; it takes the flat sunk paper every other missing poster uses. The
  title page's Play button and the profile picker's Create button now turn
  paper-coloured on hover instead of pure white. All three were colours from
  outside the player's palette.

## 0.43.0

**Added**

- Kids profiles. Tick "Kids profile" when creating a profile, on the web or
  the phone, and that profile sees only titles rated FSK 12 or under plus
  unrated titles marked for Kids by hand — on every shelf, in search, in
  Featured and in Play next. The flag syncs between devices and cannot be
  switched off by a sync. It is a filter, not a lock. The web header's
  profile name now opens "Who's watching?" to switch profile without a reload.
  On a kids profile, the player (web and phone) doesn't offer the "Kids"
  mark, so a child can't approve titles for themselves.

- A Featured reel on the web player's Movies shelf. The Featured button opens
  a dark, full-window run of up to twelve films this profile has not watched,
  shuffled: each poster drifts slowly over a blurred copy of itself, fades into
  the next after seven seconds, and carries its title, year, genres, score and
  tagline. Play and Details act on the film shown; arrows, the dots, Space
  (pause), Esc and the back button steer it. Reduced motion gets still posters.
  Android gained its own reel once the phone fetched posters.

- The web player's Movies shelf is paged, 48 films at a time, with a row of
  page links under the grid. The page is in the address (`#/movies/page/3`),
  so back, reload and shared links return to it; `#/movies` is still page one.
  The Android Movies shelf pages the same way.

**Fixed**

- Catalog updates validate downloaded libraries before publication and reject
  stale concurrent completions. Failed state uploads retain successfully imported
  changes and leave retries possible.
- Upload resumption continues past unavailable source files, and repeated series
  imports direct pending episodes to `resume` instead of creating duplicate work.
- Browser playback and library navigation discard obsolete asynchronous replies,
  release cancelled playback resources, and follow the displayed episode order.
- Web storage and filesystem failures retain their causes; HLS session deletion
  follows the same browser-origin checks as other writes. Login diagnostics no
  longer redirect unrelated output during authentication.
- Android sync, refresh, login and playback operations now respect their owning
  lifetimes and report persistence failures without discarding retry state.
- Browser profile and list controls report failed saves, and shelf choices remain
  usable when browser storage is blocked. Switching audio no longer treats a
  partial conversion's duration as a completed title.
- Delayed transcode cleanup preserves replacement sessions. Audio probes are
  cancelled and reaped before the web server finishes shutting down.
- Upload surveys report files whose compatibility could not be checked; cancelled
  or failed CLI conversions stop their child processes.
- Web setup hides password input on Bun terminals while restoring normal echo
  for subsequent prompts. Failed profile discovery offers a retry, and the
  subtitle shortcut restores the selected language after toggling it off.
- Failed browser profile-state reads now offer retry before showing shelves and
  preserve the previously loaded profile. Disk measurements retain the last
  successful total when a scan fails, and sync counts newly imported profiles.
- Android account resets close local state before deleting it, and queued work
  from the old core cannot recreate the database. Profile choices reject stale
  completions; System diagnostics keep previous readings and offer retry.
- Malformed MP4 box sizes produce an error without overflowing the parser.
  Sign-out holds the session lock through stored-key removal, and private core
  diagnostics retain their nested causes while public errors stay sanitized.
- Web shutdown drains speculative cache reads before disconnecting Telegram.
  Failed metadata reads preserve stored identity and migration state, and a
  rejected browser Play request offers retry without disturbing newer playback.
- Android application changes restore watch-state ownership before reporting
  success, with a separate retry when reconciliation fails. Cache settings show
  recoverable failures even before the first reading; login, catalog and playback
  failures use controlled text while retaining their diagnostic causes.
  Initial provisioning refuses to overwrite an identity that is already installed.
- Session revocation and update listeners are bound to the connection that
  created them, so cleanup of a replaced login no longer disturbs its successor.
  Abandoned downloads stop polling Telegram once their reader closes.
- The channel index rejects provider identifiers outside SQLite bounds and keeps
  metadata unchanged on rejected writes; schema read and migration failures are
  reported instead of hidden. Upload plans with oversized part counts are refused
  before allocation, and mixed-case IMDb prefixes are normalized.
- CLI commands settle their work before disconnecting Telegram, and course
  imports report unreadable metadata sidecars instead of treating them as absent.
- Web thumbnail requests read only from disk and never fall back to Telegram.
  Cache inventory errors other than a missing file are surfaced, and idle
  transcode cleanup rechecks each session before stopping it, so a reused one
  survives. Concurrent audio probes for one title are coalesced, and cancelled
  Telegram reads finish before their stream closes.
- Library update hints keep arriving after a callback throws a value that cannot
  be printed.
## 2026-09-25

**Fixed**

- Android player: an up-next switch (autoplay or "Play now") now moves
  `LibraryPositions` before it reopens anything, through a new
  `LibraryPositions.replacePlayer(id, run)` and `UpNextController`'s own
  `pendingSwitch`, rather than calling back into the ViewModel directly.
  Previously a rotation or process restore right after the switch reopened
  the episode that had just finished, since the saved frame still named it.
  The autoplay gate also now treats a stopped loader with anything at all
  buffered as ready (`PlayerHandle.isLoading()`), on top of the ported 60s
  threshold: media3's default load control caps how far it will ever buffer
  ahead well under that figure, so a high-bitrate file previously waited
  out the full 45s patience ceiling every time. The gate is cancelled the
  moment playback starts by hand, matching the web's own
  `stopWaitingToStart`, so a poll landing after a viewer paused again can no
  longer call `play()` over it; the screen also now stays on through the
  countdown and the gate wait, both of which used to read as "not playing".
  Kids "Marked by hand" tiles play into that marked-by-hand run itself, the
  way `app.js`'s own `play(set, byHand)` does, in place of opening the
  tile's own title or show — its "Play all" button is removed to match, a
  deliberate difference recorded in phase 07's own notes since the web has
  none there either. The run a title opened with is now recomputed once the
  catalog finishes loading after it (a cold resume or process death could
  otherwise leave a title with no next at all), a seek while paused updates
  the up-next card the same way the web's `timeupdate` does, and a save
  landing against a title switched to less than a second in is now dropped
  rather than putting an unwatched episode onto Continue at 0s. The up-next
  card is measured clear of the transport bar and the system's own bottom
  inset the same way `SubtitleLayer` clears the picture, rather than a fixed
  padding that clipped under three-button navigation.
- Android player: after the picture-in-picture window's own ✕ pauses and
  drops the media session (`pauseForPipDismissal`, a user decision — the
  title stays open), pressing play again on that same still-open title
  never runs through `open()`, so nothing had restarted the session,
  foreground state or notification — a viewer could keep listening with
  the screen off and no lock-screen controls, unprotected from the process
  being killed for having no foreground service. `PlayerViewModel.onPlayingChanged`
  now restarts `PlaybackServiceController` on every transition into
  playing, matching a real player's own `onIsPlayingChanged(true)` —
  idempotent, since starting an already-running service is a no-op, so
  the ordinary case (opening a title) is unaffected.

**Added**

- Android profile removal, List/Grid shelves and "Mark finished", closing
  the web-parity plan. "Who's watching?" gains "Remove a profile…": tap a
  name, then the web's own confirmation; the profile and everything it
  watched go, and one another device still names comes back with the next
  sync, as on the web. Films and Series gain the web's List/Grid toggle,
  remembered per device (posters stay the phone's default); a shelf of
  courses is always a list, as on the web. The film shelf now carries the
  "offline" badge too. Continue gains "Mark finished" under each title,
  through the same `markFinished` the player's end-of-title path now calls.
  The deliberate differences left after parity are listed in the Android
  system-menu spec, §9.
- Android notes panel, matching the web player's: a title with a summary
  gets a "Notes" button in the player's top bar, and a lesson's notes open by
  themselves as the web's do. The markdown is parsed by a Kotlin port of
  `markdown.js` in `:core:model` (`model.markdown`), held to the web's by a
  shared fixture, `web/test/fixtures/markdown/cases.json`, that both
  `bun test` and `MarkdownFixtureTest` run; the fixture pins today's quirks
  too, such as emphasis not nesting inside emphasis. Links keep the web's
  scheme allow-list; of the allowed ones only `http`, `https` and `mailto`
  open (in another app), since `#` and `/` point into the web player's own
  page. The column sits beside the picture on a landscape window and below
  it in portrait; on a phone held sideways it is a sheet over the right of
  the picture instead, a deliberate difference since the web never runs in
  a window that short. A panel belongs to its title and resets on an
  up-next switch. `scripts/check.sh` now runs `:core:model:test`, which
  `testDebugUnitTest` never reached.
- Player framing — Fit, Fill, 16:9 and 4:3 — on both surfaces, matching
  what `framing.js`'s own comments always intended: 16:9/4:3 crop the
  picture into a centred window of that shape, never stretch it to fill
  one. The web's first cut didn't: `video { width: 100%; height: 100% }`
  in `style.css` makes CSS ignore `aspect-ratio` entirely, so "16:9"/"4:3"
  rendered identically to "fill" (a bug, not a decision) until
  `framing.js`'s new `framingBox` sized the video element itself to a
  `fitWithin`-computed window and `transport.js` applied it, kept in sync
  across a resize. Android's `core:playback` `Framing.kt` (`frame`, ported
  from the same `framing.js`) does the equivalent: a named ratio's window
  fits within the screen and the picture covers *that*, never the screen
  directly — `Video()`'s overlay slot (subtitles, and the up-next card
  while the transport bar is hidden) sizes to the window rather than to
  the picture's own box, which may be bigger. Fit and Fill are unchanged
  on both surfaces. On Android, a settings-sheet section and per-show
  memory alongside speed and subtitle style; a pinch over the picture sets
  Fill or Fit directly, the Android idiom standing in for the web's `z`
  key, which this app has no keyboard for.
- The player is now immersive: the system bars hide while it is on screen
  (`ImmersiveEffect`, `BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE`) and re-hide on
  resume and on this window regaining focus — covering both a return from
  the background and the settings sheet (its own dialog window) closing —
  restored only when the player itself is left. There is no fullscreen
  button, unlike the web — a phone's player is already fullscreen the
  moment it opens.
- A double tap over the picture seeks — left third back, right third
  forward, by whatever the transport buttons' own increment already is —
  and the middle toggles play/pause through the same buffering-aware
  `Util.handlePlayPauseButtonAction` the transport button uses, so it works
  mid-rebuffer too. A brief "-10 s"/"+10 s" label accumulates across
  repeated double-taps on the same side. A single tap still toggles the
  transport bar, delayed by the double-tap timeout; the gestures live in a
  new `PlayerGestureLayer` over the whole screen rather than carved to the
  video box, since the transport bar and sheet already consume their own
  taps first. A pinch consumes its own pointers so it never also reads as
  a tap, a double-tap, or a seek, and never fires from a finger already
  claimed by the scrubber. `Video()` measures its own size with
  `BoxWithConstraints` rather than after the fact, so neither the first
  frame nor the first frame after a rotation ever draws full-bleed before
  framing applies. The up-next card, previously clamped only to the
  transport bar, now clamps to the visible picture itself while the bar is
  hidden — otherwise, under a letterboxing framing, its scrim and buttons
  hung in the black band below the picture.
- Picture-in-picture and lock-screen controls. A button beside the back
  arrow and, on API 31+, `setAutoEnterEnabled` shrink the player into a
  floating window on the home gesture, while actually playing or
  buffering with the intent to (`playWhenReady`) — below 31, the same
  gesture is caught by hand in `MainActivity.onUserLeaveHint` through a
  small `PipEntryPoint` slot, since `ui-mobile` cannot import
  `MainActivity` the other way around. Neither runs on a device lacking
  `FEATURE_PICTURE_IN_PICTURE` (Android Go, some OEM builds), which
  `packageManager.hasSystemFeature` now gates before any of it. The
  window opens at the video's own aspect, clamped to what
  `PictureInPictureParams` accepts (1:2.39..2.39:1, built as exact
  fractions rather than a decimal that rounded past the true minimum),
  always `Fit` regardless of the show's own remembered framing (a
  remembered 4:3/16:9 crop otherwise letterboxed a second time inside a
  window already shaped to the video), and carries three `RemoteAction`s
  — skip back, play/pause, skip forward — answered by a
  `BroadcastReceiver` acting on the same `Player` the transport bar's own
  buttons use; leaving the player screen disarms auto-enter on the
  activity again, so the catalog itself never shrinks into a leftover
  window. Every other overlay (transport bar, marks, settings sheet,
  up-next card) is hidden while in the window; the up-next countdown keeps
  running regardless, since it lives in the ViewModel, not in the hidden
  composable. **Closing the window pauses and saves, keeping the title
  open** (a user decision) — reopening the app finds it exactly where it
  was, not back at the catalog — told apart from expanding back to full
  screen by whether the activity's own lifecycle has already dropped to
  `CREATED` by the time the system reports leaving picture-in-picture.
  `MainActivity` now declares `android:configChanges` for screen size and
  orientation, so neither a rotation nor a picture-in-picture resize
  recreates the activity any more — the existing stop-on-dispose path is
  now also guarded by `isInPictureInPictureMode`, in case an OEM still
  tears the activity down mid-window. A new `:feature:player`
  `MediaSessionService` (`PlaybackService`) wraps the app's singleton
  player in a `MediaSession`, added to the service (not merely built —
  the session notification, foreground state and lock-screen controls all
  depend on that) with a session activity so tapping the notification
  reopens the app; started and stopped alongside `PlayerViewModel.open`/
  `stop`. No notification-permission prompt: media-session notifications
  are exempt from `POST_NOTIFICATIONS` on API 33+ by Android's own
  documented behavior, so there was nothing to ask for. Playback still
  pauses only on actually leaving the player screen, never on the screen
  locking or on entering picture-in-picture, per the user decision the
  plan records. `MediaMetadata` (title line, poster) rides on the current
  `MediaItem`, updated through `Player.replaceMediaItem` and remembered
  so a cold start or a `retry()` reload reapplies it rather than losing it
  silently, so the lock screen and notification never show a stale or
  blank title. The button, its auto-enter and the lack of a web-side
  equivalent (the web has only the `p` key) are recorded as deliberate,
  phone-only touch equivalents, not owed to the web.
- Android series preload and offline badges, matching the web's own
  `series-preload.ts`/`held.ts`: opening an episode asks a new
  `:core:playback` `SeriesPreloader` for the next two episodes of the
  run `UpNextController` already resolves — the same `nextInQueue`, so
  nothing computes "next" a second way. One worker, one download at a
  time, over a media3 `CacheWriter` on the same `cacheDataSourceFactory`
  playback itself reads through (`CacheDataSourceWriter`), on its own
  dedicated thread and its own `PlaybackCounters` so a quiet preload never
  shows up as the playing title's own reads. A candidate is skipped when
  Wi-Fi is not the active network (`ConnectivityManager.isActiveNetworkMetered`)
  or when holding it would push held-plus-current-plus-candidate past 75%
  of the cache budget (`fitsInPreloadBudget`) — phone-only limits the web
  never needed, recorded as deliberate differences. `HeldSets` answers
  whether a set is fully on disk from the cache alone
  (`Cache.isCached(key, 0, totalBytes)`, no Telegram asked); `CatalogViewModel`
  scans it once when the shelves are built and folds in every
  `SeriesPreloader.heldEvents` id after, without a full rescan. An
  `offline` badge (`OfflineBadge.kt`, the web's own wording) now shows on
  Continue, Next up, Watchlist and Kids cards, on search rows, on
  Collections-tab list rows, and on the episode and lesson rows of a season
  or course (`course-view.js`'s `lessonRow`) — the place a viewer looks for
  what the preload took; the player's stats overlay says `cached`
  in place of an ahead-seconds reading once the open title is held,
  matching `preload-readout.js`.

## Earlier

- 0.58.0 to 0.61.0: [`project-changelog-2026-09-24-to-26.md`](project-changelog-2026-09-24-to-26.md)
- 2026-09-24: [`project-changelog-2026-09-24.md`](project-changelog-2026-09-24.md)
- 2026-09-19 to 2026-09-23: [`project-changelog-2026-09-19-to-23.md`](project-changelog-2026-09-19-to-23.md)
- 2026-09-14 to 2026-09-18: [`project-changelog-2026-09-14-to-18.md`](project-changelog-2026-09-14-to-18.md)
