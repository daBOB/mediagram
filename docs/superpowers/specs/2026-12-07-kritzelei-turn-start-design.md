# Kritzelei: five seconds with the word, five to say who got it

Approved by the user on 2026-12-07 ("yes build it"), from his own description of the turn:

> the drawer click start on the tablet and gets 5 seconds with subject before the drawing timer starts. when
> someone answer it correct the drawing click and solved button and click on the player who solved it. when the
> timer is up give the drawer few seconds to still click the drawing as solved if someone solved it in the last
> second.

## What exists and what changes

| His point | Before | After |
|---|---|---|
| Start, then 5 s with the subject | "Ich bin dran" shows the word and starts the 90 s at once | The word shows for 5 s with a countdown; drawing and the 90 s start when it ends |
| Solved button, then the player | "Erraten!" stops the clock and opens the list; a tap on a name scores | unchanged |
| A few seconds after time is up | The list opens at 0 and waits without limit | The list closes after 5 s as "Niemand" |

## Goals

- The drawer knows the word before the clock runs, and cannot draw during those 5 seconds.
- A game cannot hang on a drawer who walks away once the time is up.
- The word still reaches nobody but the drawer before the reveal.

## Not part of this

- The label "Ich bin dran" stays: the tap also hands the tablet to the next drawer.
- While time is left, the list opened with "Erraten!" waits as long as the drawer needs, and they may go back.
- The 5 s with the word are not stretched by the lobby's tempo; he named the number.

## Decisions

- **5 s with the word** (his number), **5 s after time is up** (mine; he said "a few").
- Both countdowns show on the TV in the clock that is already there. During the 5 s the TV says who is up and
  "Gleich geht's los".
- A board that is away does not lose the drawer their seconds: the 90 s do not start without it, and the 5 s
  after time is up start again when it is back.
- Applies to Kritzelei as its own game and as a guest round in Kopfnuss; it is the same game.

## Approaches

1. **The page draws the 5-second screen (chosen).** The board protocol gets a `look` screen that the game page
   inside the iPad app draws itself, like the waits and the reveal. The installed iPad app keeps working as it
   is; only the countdown in the native who-got-it list needs the next app build.
2. A native screen in the iPad app. Same result on the tablet, but nothing of the change would work until every
   iPad has a new build, which with a free Apple ID means a cable and a re-sign.
3. Reusing the drawing screen with a paused clock. No new screen, but the drawer could draw strokes the box
   refuses, and the tablet and the TV would disagree for 5 seconds.

## Left to the builder

Names of stages and fields, the German wording of the two hints, and how the look screen is laid out on the page.
