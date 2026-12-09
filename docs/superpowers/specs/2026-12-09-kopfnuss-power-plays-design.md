# Kopfnuss power plays: design

Date: 2026-12-09. Decided with the user in one conversation; his words are quoted where they set a rule. Everything
marked *my call* is a proposal he has heard and not objected to, and may still change.

## Intent

Power plays are what players throw at each other in Kopfnuss's question rounds (Qual der Wahl, Stammpublikum). Today
there are four mild screen tricks (Wechselbad, Schneckenpost, Spiegel, Kleber). The user wants power plays that get
physically in the way of the target's finger, each with its own move, so a hit is felt and is funny to watch, and he
wants players taught how each one works before it counts.

The TV already shows every answer with its colour and mark. So a power play that only hides text on the phone costs
nothing: the target reads the TV. Every power play here blocks the *button*, and an answer counts only through it.

## Goals

- Five new power plays for the question rounds, replacing the four tricks.
- Rules for two power plays on one phone: some cancel, the same one twice is stronger.
- One power play by lot at each vote instead of a choice of two.
- A practice round at the start of the show that teaches all five.
- The TV keeps presenting who throws which power play at whom.

## Non-goals (this build)

- **"Behalten", the bag, and the two Gipfelsturm power plays (Ausrutscher, Bremsklotz).** The user chose "Power
  plays first": they come with the Gipfelsturm rework, which is designed next. In this build a power play is thrown
  at the vote or not at all.
- **The looks on the hit avatar in the 3D arena** (ice block, ropes, flames, funnel of light; decided 2026-11-19, his
  verdict on the looks still open since 2026-11-23). Today's presentation stays: the hit list on the TV and the
  light arc in the arena, with the new names. *My call*, flagged to him.
- Power plays outside Qual der Wahl and Stammpublikum (guest rounds, Gipfelsturm) — "Only before category questions"
  (2026-12-07).

## Anti-goals

- The TV must not announce effects or cancels: "TV announces nothing. only the player see the effect on their phone".
- A power play the target can beat by reading the TV and tapping blind.
- Rubbing, wiping or cutting that presses an answer by accident.
- Copying code from takuma-hmng8/frozen: its repository has no licence. Its look is the reference, the code is ours.

## The five power plays

Names on screen are German; the user used Eiszeit, Verschnürt, Lauffeuer and Lichtkegel, so those stand. *Glibber*
is my proposal for his "Goo".

| Power play | On the target's phone | The move |
|---|---|---|
| **Eiszeit** (his "frozen") | "buttons are cover with ice frost", in the look of https://github.com/takuma-hmng8/frozen (demo https://frozen-phi.vercel.app/): one sheet of frost over all four buttons (his pick "B") | rubbing wipes the frost; wiped stays clear |
| **Glibber** (his "Goo") | "the buttons all covers with green slime" | "with a rub you free it but it flows back" |
| **Verschnürt** (his "tied up") | "ropes are knotted around each button but the ropes are not covering the complete button. player can see parts of the button label" | "player wipes are knife cuts that cuts the ropes" |
| **Lauffeuer** (his "on fire") | "all buttons are one fire. start with a small fire but it grows" | answer in time: "when player waits to long the buttons are burnt down and not clickable" |
| **Lichtkegel** (his "funnel of light") | "player screen is black" and the buttons "sit somewhere else in the dark" (not where the TV shows them) | "the tap finger is a flash light to see the buttons" |

Rules for all five:

- "a double tap locks the answer" on a phone with a power play. A touch on frost, slime or ropes only wipes or cuts.
- *My call:* a double tap counts only on a freed button — frost or slime wiped off most of it, all of its ropes cut.
  Otherwise the target reads the TV and double-taps the right spot blind. Under Lauffeuer and Lichtkegel there is
  nothing to free: a double tap on a button that is not burnt down counts.
- *My call:* players without a power play answer with one tap, as today; so does a phone whose pair cancelled.
- *My call:* the effects start when the answers open, not during the question's intro.
- *My call:* a player whose buttons burnt down counts as done, so the question can end early.

Numbers, all *my calls*, at normal lobby tempo (the tempo stretches the times like every other clock):

- Glibber flows back about 1.5 s after the finger lifts.
- Verschnürt: two crossed ropes per button; one swipe cuts every rope it crosses, also across two buttons; cut stays cut.
- Lauffeuer: the buttons are burnt down 6 s after the answers open (the answer window is 12 s).
- Lichtkegel: the buttons take new places every question; the light is a soft circle about a quarter of the screen
  wide around the finger.
- "Mostly wiped": about 60 % of a button's area.

## Two power plays on one phone

- Different ones play "Both at once" (his pick): Ben rubs the frost while the fire under it grows; in the dark the
  flashlight also shows the frost, slime or ropes.
- Cancels (his words): "Lauffeuer + Eiszeit cancel each other, Lauffeuer + Verschnürt, cancel each other,
  Lauffeuer + Lichtkegel: both still work but trought the fire you can see all the buttons". Every other pair adds up.
- The same one more than once: "Twice is stronger", and for three his numbers "fire: 6,4,3 ropes: 2,3,4". His
  pattern is strength ×1, ×1.5, ×2; the rows for Eiszeit, Glibber and Lichtkegel follow it ("yes looks right"):

  | Same one on a phone | once | twice | three times |
  |---|---|---|---|
  | Lauffeuer: burnt down after | 6 s | 4 s | 3 s |
  | Verschnürt: ropes per button | 2 | 3 | 4 |
  | Eiszeit: rubbing needed | 1× | 1.5× | 2× |
  | Glibber: flows back after | 1.5 s | 1 s | 0.75 s |
  | Lichtkegel: circle of light | full | two thirds | half |

  *My call:* four or more count as three.

- No power play bounces or goes back to its thrower: "where do you get this nonsense a power play bounce back"
  (2026-12-09). Bouncing was today's code (`resolve_tricks`: a trick past three on a phone, or one it already
  carries, "prallt ab"), and I had carried it into the option he picked. Every throw lands. Today's bounce rule and
  its test `the_same_trick_twice_bounces` go.
- A cancel against a doubled one removes one copy.

## The vote

- "One by lot": at each vote every player gets one power play by lot from the five. The phone shows it; the player
  taps a player to throw it at. (No "Behalten" in this build.)
- The vote's other steps stay as built: category first, then the throw, on one 12 s clock.

## What the TV shows

- "we need still the presentation about who fires a power play on who !!": the TV keeps showing who threw which
  power play at whom, as the hit list does today, and the names beside the seats during the question.
- *My call:* the TV shows the throws as thrown — both halves of a cancelled pair still show hitting Ben; only Ben's
  phone shows that they cancelled. With no bounce, the TV's "– prallt ab!" line and its sound go.

## The practice round

- "A practice round at the start of the show", before question 1. It teaches all five.
- *My calls:* all phones get the same power play together, one after another, each on an easy question for no points
  ("Welche Farbe hat eine Banane?"); the TV names the power play, says the move in one line and shows it; about ten
  seconds each, a little over a minute in all. It also shows the double tap and, in one line, how throwing works at
  a vote. A second Kopfnuss show in the same night skips it (a mark on the night, not on the lobby).

## How it gets built (the user picked B)

Approaches considered:

- A. 2D drawing (canvas and CSS): light, runs anywhere; flat, frost cannot bend the buttons behind it. Not chosen.
- **B. One WebGL layer over the answer area with shaders of our own, no three.js on the phone (chosen):** frost that
  refracts the buttons like the demo, slime that visibly flows back, a fire that grows, a soft beam in the dark. Every
  phone and iPad in the household has WebGL. Most work to write and tune.
- C. WebGL for Eiszeit only, the rest 2D. Not chosen.

Split of duties:

- **The box decides:** the lot at each vote, landing order, cancels, doubling, the cap and returns, and Lauffeuer's
  burn-down — the box refuses an answer from a player whose buttons have burnt down, so a phone cannot cheat the fire.
- **The phone decides:** wiping, flowing back, cutting, the flashlight, the double tap and the freed-button gate.
  These are local; the phone sends an answer only when its rules allow it.
- The phone draws the effects from server time, as today's tricks do (`choice-tricks.ts`), so a redraw never jumps.

## Constraints

- Source files stay under 200 lines (repo test). Never `cargo fmt` the game crates.
- The phone page runs in the controller apps' web views (`GameWebView.kt`, `GameWebView.swift`; only the iPad's
  drawing board is native) and in phone browsers over plain http on the home network.
- The repository is public: no copied third-party code or images.

## Left to the builder

- The shaders, textures and tuning of all five looks, within the descriptions above.
- How the freed-button gate measures "mostly wiped".
- The practice round's screens and its five questions.
- What the phone shows when WebGL is missing (a plain cover that the same moves clear is enough).
