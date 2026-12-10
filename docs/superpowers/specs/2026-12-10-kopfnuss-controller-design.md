# Kopfnuss controller: design

Date: 2026-12-10. Decided with the user; their words are quoted where they set something. *My call* marks a
proposal they have not ruled on. It amends `2026-12-09-kopfnuss-power-plays-design.md` where the two differ.

## Intent

"the Controller design is ugly. first we need to use a fixed landsape mode. on the controller we use a simple
cute nintendo switch looks in a some graphic style". The phone in a player's hands becomes a small toy handheld,
held sideways, the same on every screen. On it the power plays are drawn as real things (fire, rope, slime, ice,
darkness) instead of flat covers, and they become rare: "power play items should be preciouis".

## Goals

- One frame in fixed landscape around every phone screen of every Spieltisch game.
- The look "toy plastic" ("yes toy plastic"): row A of the three styles shown.
- The Kopfnuss question screen in the layout approved with "yes go opn": the player on the left, the question
  and clock in the middle, the four answers as moulded keys on the right.
- The five power plays drawn on exactly that screen, with the rules settled this evening.
- One power play a player per quiz round, kept by kind in a bag of three.

## Non-goals

- New designs for what the other screens show (keypads, drawing pad, card desks, sorting screens). They keep
  their parts, rearranged to fit beside the grip. The user picked "1" over redesigning everything at once.
- The TV. It stays as it is, except where it shows who threw what at a vote.
- Gipfelsturm's rules. Only what feeds it changes (the bag).
- The iPad as drawing board (`use-board-mode.ts`): already landscape, untouched.

## Anti-goals

- Nintendo's name, logo or artwork. The Switch is a style reference only.
- An answer without its text on the phone: "WE SHOW THE SOLOTIONS AS CLICKABLE BUTTONS".
- The same control twice on one screen ("why do we have duplicate button ?").
- A power play drawn as a flat stand-in, or one that redraws the controller in another look ("power plays in
  the toy plastic is crazy ugly", "where is the toy plasctic look ?"). Each is one layer on the approved screen.
- A cover that arrives with an entrance: "dont fade in ropes", "the goo starts fullcovered".
- A phone that turns between upright and landscape during an evening, the two upright motion pads apart.

## The frame, on every screen

Reference size 820 × 378 (a phone held sideways); everything scales from it. Picture:
`controller-answers-as-buttons.png`.

- **Left grip**, 150 wide, in the player's colour (`PlayerInfo.color`): avatar head, name, points, a pill naming
  the power plays working on this phone right now, and the bag as three slots.
- **Beside it**, the screen's content. On the question screen that is two parts: a dark screen (round and
  question number, seconds left, a bar, the question) and the answer block, 366 wide.
- Type: Bricolage Grotesque 800, as in the pictures. Colours: keys `#2c6bed`, `#f2862e`, `#f6c731`, `#e5487f`,
  ink `#1b2440`.
- *My call:* points on the grip follow the screen: where the show hides points, the grip hides them too.
- *My call:* before a player has joined, the join screen sits in the same frame with an empty grip.
- **Landscape.** The apps hold it with the call they already answer: `startMotion` with
  `orientation: "landscape"` and rate 0, as the stick pad does today (`pad/StickPad.tsx`). So the apps installed
  now are enough; no new build is needed for it. A browser cannot be held. *My call:* in a browser the page lays
  itself out sideways whenever the window is upright, so a guest turns the phone and plays, whatever its rotation
  lock says.
- **The two motion pads held upright stay upright.** Krähenschreck's aim ("upright like a remote") and
  Hufeisen's throw ("upright in one hand") were decided on 2026-11-21 and lock the phone upright
  (`pad/AimPad.tsx`, `pad/ThrowPad.tsx`, `pad/AimCalibration.tsx`). *My call:* "fixed landscape mode" does not
  overrule that. While one of them is up, the landscape hold gives way, and it returns afterwards. Turning them
  sideways would be its own piece of work: a new hold, the sensors, the calibration, tuning on real phones.

## The question screen

- Four answers as keys in two rows of two, each 163 × 162 with corners of 24. The answer's text sits in the
  middle of its key ("put the text in the center"); its mark (● ▲ ■ ◆) in the upper left corner.
- The key is moulded: a light line along its top, a shade along its bottom, a hard drop below it (the CSS is in
  the reference page).
- Votes use the same keys. A buzz round has one round BUZZ button in place of the four keys.
- Answering stays as decided on 2026-12-09: one tap; on a phone with a power play, a double tap on a freed key.

## The five power plays

Each is drawn live as one layer over the answer block and is there in full from the first moment the answers
open. Only the fire grows, because growing is its rule. The reference pages draw every frame from the time
alone; `?t=3.2` gives a still, `?hits=2` the second hit.

| Power play | Rule | Reference | Their word |
|---|---|---|---|
| Lauffeuer | Every key burns from its own lower edge, all at one pace (6, 4, 3 s by hits). Burnt is gone. | `controller-fire-live.html` | "yes thats more fair" |
| Verschnürt | Three ropes a key, each from its top to its bottom; five and six on a second and third hit. A swipe cuts a rope. | `controller-ropes-live.html` | "okay that good" |
| Glibber | Slime over the whole block. Rubbing clears it; a key is free at 60 % clear; it closes again 1.5 s after the finger lifts. | `controller-slime-live.html` | no word on the look yet |
| Eiszeit | A layer of ice on every key for every hit. Eight taps crack a layer and it breaks off. Two layers make the answer hard to read. | `controller-frost-live.html` | "yes looks good" |
| Lichtkegel | The block is dark; the answers sit in four of nine places, not in the TV's order; the finger carries a light a quarter of the block across. | `controller-dark-live.html` | "light looks good" |

- Eiszeit's rule is new: "swipe to reveal is covered with goo. with freeze each button is covered with a layer
  of ice. you need to tap 8 times each layer to crack it." Rubbing belongs to Glibber alone. One layer for one
  hit is my reading of "why 16 times the ice layer ?"; they answered the pictures drawn that way with "looks
  correct".
- Verschnürt was two ropes corner to corner: "ropes are only top to bottom, start with 3 ropes".
- *My call:* a swipe cuts only the first rope it crosses. Today it cuts every rope it crosses, and with all
  ropes running one way a single stroke would free a key.
- *My call:* for 0.4 s after a key's last layer of ice breaks, taps on it do not count towards the answer, so
  fast tapping cannot lock an answer by accident.

## Two power plays on one phone

- Cancels stay: Lauffeuer against Eiszeit, Lauffeuer against Verschnürt, one for one.
- The same one again is stronger, three at most: Lauffeuer 6, 4, 3 s; Verschnürt 3, 5, 6 ropes; Eiszeit 1, 2, 3
  layers; Glibber closes in 1.5, 1.0, 0.75 s; Lichtkegel's light shrinks to two thirds and to half.
- **Eiszeit + Glibber:** "goo + freeze is the ice turns green and player can even harder the text read". No
  second cover: the ice itself is green. Reference `controller-frost-goo-live.html` and
  `controller-frost-goo-compare.png` ("looks correct"). *My call:* the key is free once the green ice is off;
  nothing is left to rub.
- **Lauffeuer + Lichtkegel:** the flames show in the dark but light next to nothing around them ("the fire emit
  too much light", "reduce the light of the fire more"). They tell where the answers are, not which is which.
  Reference `controller-fire-dark-live.html` ("looks correct"). Today's even 60 % glow goes.
- *My call* for the pairs not drawn: each keeps its own rule and its own gesture, and a key is free when
  everything on it is dealt with. Ropes lie over ice and slime; a rubbing stroke also cuts the first rope it
  crosses. The dark lies over everything, and what is under it shows in the finger's light.

## Power plays are precious

Their words: "the player should receive one power play item at each new quiz.", "power play items should be
preciouis", then "we go witch your proposal". Today every player is dealt one at every vote, eight in a show.

- A player gets one, by lot, when a quiz round starts: Qual der Wahl (twice) and Stammpublikum. Three in a show.
- The bag keeps each one's kind and shows it in the grip's three slots. Today the bag only counts.
- At any vote before a question a player may throw one from the bag: at most one a vote, and they pick which.
  Example: Qual der Wahl starts and Fuchs gets Eiszeit. Fuchs keeps it through the first two votes and throws
  it at Bär at the third.
- What is still in the bag at Gipfelsturm is thrown there as today: each one is a charge, thrown as Ausrutscher
  or Bremsklotz, whatever its kind.
- *My call:* at a vote the phone first asks for the category. Then, if the bag holds anything, it shows the
  bag's power plays and "Nicht werfen" as keys; a tap on one shows the other players as keys.
- *My call:* the TV still says nothing about effects. At a vote it shows who threw what, as today.

## How it gets built (they picked "1")

Three ways were laid out. **1, picked:** the frame on every screen, the Kopfnuss question screen in full, the
other screens' parts rearranged. **2:** every screen of every game redesigned at once: the best result, by far
the most work and many more pictures to judge first. **3:** Kopfnuss only: least work, but the phone would turn
between games, against "fixed landscape mode".

- The controller is one web client (`crates/mediagram-game/client/src/phone/`, fourteen screen kinds in
  `PhoneApp.tsx`). Browser guests open it; both apps show it in a web view. So the frame is made once, there.
- The power plays are drawn in two dimensions on exactly the approved screen. A pilot that rebuilt the
  controller in 3D lost the look and was dropped.
- The box decides who is dealt what, the bag, the throws, landing, cancels and counts. The phone decides
  rubbing, tapping, cutting, the light and when a key is free, as today.
- It builds on `feat/kopfnuss-worlds`, the top of the unmerged Kopfnuss stack, because the power plays live
  there.

## Constraints

- The repo is public: nothing of Nintendo's, no picture or font without a free licence (Bricolage Grotesque is
  under the Open Font License).
- A phone without WebGL must still play every power play.
- Thirty frames a second on a mid-range phone with any two power plays at once.
- Spieltisch's version line moves together (the five manifests and the iOS plist). Nothing here needs a new app
  build; releases stay the user's call.
- The whole-show simulation plays the new dealing: its bots are dealt one a quiz round and throw from the bag.
  *My call:* a bot throws at whoever leads at about one vote in three and keeps the rest for the hill. Its report
  goes to the user. This design sets no figures it has to reach.
- The practice round teaches the new gestures (tapping ice, three ropes).

## Left to the builder

- How each of the other thirteen screen kinds sits beside the grip, checked at 667 × 375 and with a notch.
- How the keys are laid out for other numbers of options (two, three, five to eight), all visible at once.
- How touches are mapped when the page has turned itself sideways in a browser (the power plays and the
  drawing pad read where the finger is).
- Canvas or shader for each power play, as long as it matches its reference page.
- Where the reference pages live in the repo. Today they are in
  `~/.cache/kopfnuss-arena/controller-mockups-2026-12-10/`.
- Vibration on the apps for a tap on ice and a cut rope.
