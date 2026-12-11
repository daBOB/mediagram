# Lessons

Corrections worth not repeating. One entry per lesson: what happened, the rule
it produced. Written after a correction, per CLAUDE.md §3; when the same lesson
shows up in a second project, §4 says propose it as a CLAUDE.md rule.

Newest first.

---

## 2026-09-29 — Decouple media preparation from the upload queue to prevent idle upload bandwidth

**What happened.** When ingesting bulk TV series with `mediagram`, preparation (`mediagram prepare --mp4`) was coupled in lockstep with uploading per show (`prepare show A -> upload show A -> prepare show B -> upload show B`). Preparing 4K or multi-season shows with ffmpeg on network mounts took hours during which upload network bandwidth sat completely idle and nothing moved to Telegram. Furthermore, `--delete-source` was missing from `add-show`, leaving prepared files on disk after upload.

**Rule.** Decouple heavy local media preprocessing (remuxing, transcoding, container conversion) from upload queues. Run bulk preparation across the catalog upfront (with `prepare --delete-source` to prune original containers), and always pass `--delete-source` to `add-show` so uploaded files are purged incrementally as each part reaches the channel.

---

## 2026-09-23 — A schema bump checked the web reader and missed the CLI one

**What happened.** Moving the index to v7, the web player was kept reading v6
so a not-yet-upgraded uploader's channel snapshots still played. But
`mediagram posters --index <snapshot>`, which the web player runs after every
new snapshot, went through the uploader's strict opener and refused every v6
snapshot. New titles silently stopped getting covers; the user found it in
the player's log.

**Rule.** When the schema moves, list every reader of a snapshot *someone else
wrote* — web catalog, package refresh, channel install, and any CLI handed
`--index` — and hold each to `OLDEST_READABLE_SCHEMA`, not `SCHEMA_VERSION`.
Only the uploader's own index is held to the current schema, because only
that one can be migrated. Run the new code against a real older snapshot
before calling the bump done.

---

## 2026-09-18 — A fix applied to one of two parallel implementations

**What happened.** RFC 9110 §14.2 says a server must ignore a `Range` header in
a unit it does not understand. The player was fixed (1858b32); `mediagram serve`,
which decides the same thing in `serve/response.rs`, was not, and kept answering
400 for another day. Two tests asserted the wrong behaviour, so nothing failed.

**Rule.** The Rust `serve/` and the TypeScript `web/src/` implement the same
decisions twice, on purpose (`docs/system-architecture.md` §7). When a change
lands in one, grep the other for the same decision before calling it done — and
where the answer must match, pin it with a test that reads both, the way
`shared_playable_sql.rs` does for `PLAYABLE_SQL`.

---

## 2026-09-22 — A safety check that printed a live client and was run past anyway

**What happened.** Before a real-Telegram check, a `pgrep` listed the dev player
(`bun --watch run src/index.ts`) holding the `web/.env` key. The same command
went on to start a listener on that key, so two clients shared one auth key for
~30 s. The player survived (fresh fetch OK, 0 failed reads), but the measured
failure mode for a shared key is permanent until restart.

**Rule.** A pre-flight check must be able to stop the run: `pgrep … && exit 1`,
never a `pgrep` whose output is only read afterwards. And `bun --watch` means the
player is live and reloads on every edit under `web/src/`, so editing the player
while it runs already changes what the viewer is using.

## 2026-09-25 — Keep a reference design's labels meaning what they say
Mapped the reference's "Editor's Choice / Trending / Staff Pick" strip onto three genre
shelves because genres were the easiest real data to hand. The user rejected it: those
labels are *kinds of curation*, each spotlighting one title. Rule: when translating a
reference, keep each label's meaning and find a real signal that honestly backs it
(a user pin, TMDB popularity, rating). Don't swap in a different concept because the
data is convenient. If no honest signal exists, ask.

## 2026-10-09 — "The TV UI is ugly" asks for parity, not a redesign

I answered "the tv ui is still crazy ugly" by offering three new design directions and
building mockups. The user stopped it: they want the gaps between the current design
(web player, tablet) and the TV filled, not a new look. Rule: a look complaint about one
surface is a parity defect in that surface (CLAUDE.md § Surface Parity). Audit it screen by
screen against the reference surface and fix within the existing tokens, fonts and layouts,
adapting only for 10-foot/D-pad needs. Offer new directions only when asked for a redesign.

## 2026-10-18 — Kotlin regex passes JVM tests and crashes on Android

0.126.0's `ReportText.kt` used `Regex("(?U)\\s+")` to match JavaScript's Unicode `\s`. The
shared-fixture tests passed on the desktop JVM; on the tablet the first Send crashed the app,
because Android's regex is ICU, which rejects the `(?U)` flag, and a top-level `val` failing
takes the whole file down at first use. Rule: in Android code, write character classes out
(`[\s\x0B\p{Z}﻿]` is exactly JavaScript's `\s`) and avoid embedded flags other than
`(?i)`/`(?m)`/`(?s)`; JVM unit tests do not exercise Android's regex engine, so a device walk
is the check for any new pattern.

## 2026-10-23 — A look the user approved is not mine to extend

In Ambient the glow stopped at a dark box around each backdrop. I offered to make the art's
fade see-through so the glow ran under it; the user said yes, then saw blobs drifting over
the pictures: "the blobs should be over the backdrops? i dont think so". A softer variant
(glow only in the faded edge) still put glow inside the art, and the user chose "Never
inside the art" — and on seeing the box back: "now looks the same shit as before ?". Both
complaints stood together: no glow over the picture *and* no box; I had offered them as a
trade-off. Rule: an effect the user designed (the glow sits *behind* the page) keeps its
layering; when two of the user's complaints seem to conflict, look for the fix that meets
both (here: cut the glow away around the art) before asking them to pick one, and show it on
the device before calling it done.

## 2026-11-04 — Clipping seen in 4 frames is clipping, not "brushing"

I checked the fox avatar's clips at 20/40/60/80 % and reported the cheer's paws as
"brushing the ear tips". The user played it: "cheers with both hands .. here the hands
get inside the head". Twelve moments per clip, from front, side and back, showed it
plainly, and showed the wave rubbing the head too, which the four frames had missed.
Rule: check an animation at a dozen or more moments and from more than one side before
calling it clean, and report any overlap as the defect it is. Softening the wording only
hands the finding back to the user to discover.

## 2026-11-04 — A clip left out of a fix still needs the check

I left Head_Hold_in_Pain out of the arm fix, because its hands are meant to touch the head.
I then left it out of the dense checks as well. The user's screenshot showed the paws 16 cm
inside the cheeks for the whole clip. Rule: deciding that a fix does not apply to something
is not a reason to stop checking it. Every clip gets the same dense, multi-side check before
I call an avatar clean, and the clips a fix skips get it first.

## 2026-11-04 — A computed fix is judged by the motion, not by the number it optimises

For the avatar clips I wrote a measure of how far the arms reach into the head and a search that
moves the arm until the measure says "clear". I showed the user the result. Their screenshots then
showed two things. The sleeves were still in the cheeks, because the measure only counted vertices
weighted 90 % to the head, and Meshy weights the lower cheeks 50–90 %. And the whole arm bent and
twisted, because the search swung the elbow up to 60° and held the paw at a fixed angle.
Rule: before showing a computed correction, test the measure against rendered frames where the
answer is known, at the places it could be wrong (here: the lower cheeks), and watch the corrected
motion at full size for distortion. A fix that only satisfies its own number is not a fix.

## 2026-11-10 — A game after a known one starts from that game's size, and its balance is measured

Flüchtig follows a known hidden-move board game. I built it with 48 fields and 18 rounds, my own
smaller numbers, and never said so. The user asked whether our board was the same and meant its
balance: "at least use the same number of field and lines". Matching the totals was still not
enough. A first 199-field city with identical totals gave the fugitive 26 % of bot games where the
classic board gives 42 %; a compact street grid and many bridges brought it level.
Rule: when a game is modelled on a known one, take that game's totals (fields, links per line,
tickets, rounds, pieces) as the starting point and say where ours differ. Do not claim equal
balance from equal totals: play the same bots on both boards (`tools/fluechtig-city/balance_sim.py`)
and quote the numbers. The layout, names and art stay our own.

## 2026-11-10 — A network of fields and lines is not a graphical design

I showed the 199-field city as circles and lines and asked whether "this look" was acceptable. The
user: "the graphical design ?". Then a corner panel listing the hunters' fields needed explaining,
and went: "its not needed use the avatar head on the board".
Rule: a board shown for a look decision is drawn as the finished thing (ground, blocks, water,
pieces as the players' avatars), in two or three directions. Anything on the TV that needs a
caption to be understood is a candidate for putting the fact on the board itself.

## A board game's concept is fields, cards and event animations, not only rules and balance
Lebensweg (2026-11-14): after the rules and the bot balance were done, the next step offered was screen
mockups. User: "We are still a long way from finishing the concept phase. We still need to define the
fields and cards, as well as the event animations."
Rule: before mockups or views of a board game, the concept defines every field (text, look, staging),
every card (text, look, where it shows) and a storyboard per event animation, each shown and approved.
Rules and balance fix what things do; the concept fixes what players see and read.

## 2026-11-15 — Take a game's rules as the user states them; don't add to them

The user described Letztes Wort in two sentences (one question with 5–10 correct answers; a correct
answer takes the stick; whoever holds it when the hidden time is up wins). I played it back with the TV
listing every given answer and a multi-option question about used answers. The user: "NO the TV is not
showing the correct answers", then "AGAIN. We have ONE Question …".
Rule: build the stated rules literally. Anything I add (what the TV shows, tie rules, edge cases) goes
in as a one-line proposal marked as mine, never as a menu that reopens the rule.

## 2026-11-21 — A one-line wish about a board is a picture of the user's own game: get the picture first

Lebensweg: "at the top we can decide early retirement or still working". I read it as a fork of two lanes,
kept two retirement homes behind it, and a day later built an Abfindung of 45,000 for the short lane into
the rules, tested and bot-balanced. The user: "no, the finish line is the retirement house", with a photo of
their board: a STOP "Vorruhestand?", a short cut to the one finish or an extra round. Their board was also
a newer edition (2021, F0800) than the one the plan followed (2013), which nobody had noticed.
Rule: when a wish names a part of a board the user owns, ask for a photo of that part before designing
it, and check the photo's edition against the plan's. What the wish does not say (what a branch gives)
is asked as one question; it is not built as a proposal first.

## 2026-11-21 — Two layouts in play: show both as pictures, do not pick one on paper

Lebensweg's top: I had told the user "short cut straight up, round around the summit", then worked out on paper that a
ramp would be awkward, built a flat round on the summit instead and showed only that. The user: "i like more the idea
at the retirement branch it goes a ramp with strong inclination to the house or player drives outside to the house".
The ramp took one more pass and was fine.
Rule: when I have named a layout to the user and then prefer another, the named one is still theirs to see. Build the
quick version of both (prototype shots are minutes) and show them side by side; "dropped on paper" is not a reason
the user has seen.

## 2026-11-21 — A shape the user names is built whole; the numbers bend to it

Lebensweg's top, third pass: the user had said "player drives outside to the house". I made the long way a third of a
turn and a cut across the summit, because the original's 17 fields at the road's spacing are only that long. The user:
"no if we work longer use the full circle".
Rule: when the user names a shape (a circle, a round, a ramp), build that shape complete and let the count or spacing
adapt (here: the same 17 fields, spread over the whole turn). Say what was bent to fit; do not cut the shape to keep
a number the user never asked about.

## 2026-11-22 — Don't swap the original's naming scheme for a reason of my own without saying so

Lebensweg's career cards: I named them by the place of work (Bergklinik, Skischule) so no German job title would name
a gender. The user: "name the card to the job itself not to the place". The reason was mine and never shown to them.
Rule: when the original names a thing one way (a job, a field), keep that scheme. If I see a reason to change it, put
both versions side by side and ask, rather than building the change in.

## 2026-11-25 — A clone's board keeps the original's structure, not only its totals

Feldzug: the stand-in map of the look study had the original's totals (42 territories, six regions of
12, 9, 7, 6, 4 and 4) but its regions were cut from one generated blob. The user sent a picture of the
original's board: "our needs structured like" it.
Rule: before a board of a clone is drawn, even as a stand-in, write down the original's structure as numbers
(per region: size, value, links inside, ways in, links to which other regions) and build to them; totals alone
are not the board. Keep shapes, names and the arrangement inside a region our own, and say that this is the reading.

## 2026-11-29 — Right links are not a good-looking map

Feldzug: the map had the original's network link for link and identical bot numbers, and I called it done.
The user: "ugly map structure", then picked "Territory shapes" (slivers, arms reaching into the next region,
stair-step borders from growing each land along its links).
Rule: a map is done when it passes the checks and also looks like a map. Before showing one, judge the territory
shapes on their own, as a player would: compact, no slivers or arms, borders that wind but do not zigzag. Measure
it too (roundness, elongation, smallest and largest area), and compare with the original's board side by side.

## 2026-12-08 — A new topic under my own label reads as the old topic

Kopfnuss, defining the rounds one by one. Gleich und Gleich (his "Linking") had just been settled; in the same
reply I went on to the next round under the name I had proposed for it ("Der Reihe nach") and asked how a player
gives "the order". He answered "what order ?" and described Gleich und Gleich again: he had not noticed the
change of round, and he did not know my name for it. The same happened on 2026-11-24 with "the Sag's doch einfach
step".
Rule: when I move to another round or feature, say so in the first line and call it by his name for it (here
"Sorting"), with his own sentence quoted. A name I proposed is mine until he has used or accepted it. One reply
closes one topic; the next topic gets its own opening, not a paragraph at the end.

## 2026-12-09 — Finished work waited on a branch for a go nobody owed me

The Kritzelei turn start was built, tested and reviewed on 2026-12-07 and then sat on its branch for a day
while I listed "your go to merge" among the things I waited for. The next build (Gleich und Gleich and Der Reihe
nach) ended the same way, with a menu asking whether to merge. He answered "Merge back to main locally" and then
"merge everything". He has said this many times; the standing note was in my memory and I asked anyway.
Rule: finished, tested work is merged into local main at the end of the same session, without asking. Before
ending any session on this repo, run `git branch --no-merged main` and merge what it lists. Only a push, a
release and an install wait for his word. When a branch's version number has been overtaken, it takes the next
free number at the merge.

## 2026-12-09 — My code word "climb" reached him instead of his name "Gipfelsturm"

Stammpublikum's design. My reply said "Then the climb" and he asked "what climb ?". "Climb" is the code's word
for Kopfnuss's endgame (`Stage::Climb`, `kopfnuss_climb.rs`); his name for it is Gipfelsturm. The same day he
also asked "i dont get it 4. The second-placed category" about a call I had written in one terse line.
Rule: the rule of 2026-12-08 covers code words too. Before sending, read every name of a game part in the reply
and the design against his names (Gipfelsturm, Qual der Wahl, Stammpublikum, Kritzelei …), never the code's
(climb, pick, resolve, round). A rule he has not seen before gets a small example the first time.

## 2026-12-09 — "Replace X with Y" means Y is built now

Kopfnuss's order of events. He said "lets replace vorlaut with the new eulenspiegel". Vorlaut had been left out of
the build because it did not exist yet, and I carried that over: Eulenspiegel "gets its place once it exists". He
answered in capitals: "I SAID REPLACE VORLAUT WITH EULENSPIEGEL !!!!".
Rule: a part he names into the plan goes into what is being built now. Moving it to "later" is a change of
scope and needs his word first, asked as a question, not written as a call.

## Don't slip old mechanics into a new design's options (2026-12-09)

Defining Kopfnuss power plays, I carried today's "trick bounces off" rule into an option ("both at once, capped at
two, a third goes back to its thrower") and later treated the cap and the return as decided because the user picked
the option. He called it "nonsense". Rule: an option offers one choice. A rule taken over from today's code is named
as such ("today a trick past three bounces off; keep that?") and asked on its own, never bundled into a label the
user picks for another reason.

## 2026-12-10 — A round's theme is a set piece in the studio, not a place to go

Kopfnuss worlds: I turned each guest round's theme into a literal location (a glasshouse, a road at dusk, a depot
hall, a darkroom) built from plain boxes, and showed eleven of them at once. The user: "the stages are mostly ugly
as hell. we are in a TV studio arena. for example the hot seat stage is awesome."
Rule: before designing a new look, open what the user has already called good and write down what it is made of
(the Hot Seat stage: a dark floor that takes light, one big prop on a plate with a glowing ring, one hard spot,
footlights, the dark beyond); build the new thing in that language. For a show, a theme is staged in the studio.
And when a batch of looks rests on one style choice nobody has seen yet, show one or two before building the batch.

## 2026-12-10 — A look test drawn with stand-ins is judged as the look

Controller: the user had chosen the toy plastic style for the phone controller and asked to see the power plays
in it. I drew all five as flat vector shapes laid over the handheld (a green blob for slime, zigzag flames,
striped lines for ropes, emoji for the avatar) and called them stand-ins. The user: "power plays in the toy
plastic is crazy ugly".
Rule: a look test is finished to the look it is testing, or it is not shown. When the style is a material (toy
plastic), whatever lies on it is drawn as a material too, with thickness, light and shadow, and it keeps the
object under it readable. Draw one piece to that finish first and show it, before the other four. A caption
that says "stand-in" does not make a rough picture a fair test.

## 2026-12-10 — Decide what every part of a screen is for before drawing it a second time

Controller, same day: after the flat power-play drawings failed I rendered the controller in 3D with slime on it.
The user: "where is the toy plasctic look ?", "why do we have duplicate button ?", "you havnet think that trough
at all". Both were true. The four answers stood on the controller twice, as bars on its screen and as four round
buttons, from the first mockup on, and I had never decided which of them is pressed. And the render was a new
look, not the one they had chosen.
Rule: before a design gets its second picture, write one line per element: what it is for, and what the player
does with it. Two elements with the same job, or one with none, means the design is not ready to draw; settle
it in words with the user first. And a look the user has chosen is fixed: when something else is tested on it
(an effect, a state), it is drawn into exactly that picture, same shapes, same proportions, same rendering.

## 2026-12-10 — Do not recommend away what the game does today

Controller: asked which of the two sets of answer buttons should stay, I recommended four round buttons with
marks only and the answers' texts on the TV alone. The user: "A is nonsense. WE SHOW THE SOLOTIONS AS CLICKABLE
BUTTONS". The phone has always shown each answer as a button with its text; my pick would have removed that.
Rule: when a redesign has to choose, first write down what the screen does today and treat that as kept unless
the user asked to change it. An option that takes a working thing away is at most an alternative, named as a
loss, never the recommendation.

## 2026-12-10 — A correction on one of a set goes to the whole set before the next one is shown

Controller power plays, shown one at a time. On the ropes the user said "dont fade in ropes". I changed the
ropes and then still showed the goo pouring in, and drew the ice creeping in, so the user had to say it again:
"the goo starts fullcovered". The game had the answer all along: its covers are there when the answers open.
Rule: when the user corrects one of several things of the same kind, check every sibling against the
correction at once, the ones already shown and the ones still to draw, and say which ones changed. Before
inventing how something arrives, read what the game does today.

## 2026-12-10 — A number worked out from the user's words is said back as a number

Eiszeit: the user wrote "tap 8 times each layer" and "1 time reeze has 2 layer". I multiplied that to 16 taps
a button, drew it, and named the 16 only two answers later, where the user stopped me: "you havent count
correctly. why 16 times the ice layer ?". Rule: when I work out a figure the user never said (a product, a
total, a length of time), I say that figure back in the same reply, in one line, before anything is drawn
from it. And when the user waves a question dialog away and answers in their own words, I go on with the
reading that fits all their words and say plainly which reading it is, instead of asking again.

## 2026-12-11 — A host anyone may look at is checked on its own port, with every file it has to serve

The user: "the eulenspiegel images are not shown". The test host I had left running was built in a worktree.
Eulenspiegel's 399 pictures are ignored by git and exist only in the main checkout, so that host answered
404 for each of them. I had not seen it, because my own looks went through a second server that fetched the
pictures from the main checkout. Rule: before I leave a host running, or name one to the user, I ask that
host itself, on its own port, for the files that are not in git (here: every picture the puzzles name) and
count the misses. A look through a helper server proves the helper, not the host. And a worktree gets the
ignored files linked in when it is made, not when someone misses them.

## 2026-12-11 — A show is checked against every definition before it is called done, and watched once from start to end

The user watched the first bot-played show and found four of their own definitions missing on the TV: "why its
not fullscreen ? We defined always 4 categories!", "We defined in Qual der Wahl a stage with the 4 soolutions on
the ground and the character placed on the chosen anwser", "the power play effects on TV missing totally", and
of four fixed bows in front of the doors: "what that supposed to mean ?". I had reported the stages and the
controller as done; I had looked at single moments, never at a whole show, and never held the screens against
what the user had defined for them. Rules: (1) before I call a screen of the show done, I list what the user
defined for it (the game's memory, the designs) and check each point on the picture; a definition I cannot find
in the build is named as missing, not left out. (2) I watch one whole show on the TV page before I hand it over.
(3) Anything on a stage must mean something: a shape that shows nothing is a defect, also when an older build
left it there. (4) While the user watches a host, I start no games on it: looks are taken from still scenes on
a page of my own ("stop playing").
