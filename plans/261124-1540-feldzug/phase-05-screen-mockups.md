# Phase 5 — Screen mockups

Status: outline · Depends on phases 3 and 4

Standing rule: renders before views. Nothing in `client/src/` for Feldzug is written before the user has
picked from pictures of the finished screens.

## TV

One picture per step of a turn, on the approved board and storyboards:

- the strip of players: avatar head, colour, lands, armies, cards in hand, who is out;
- whose turn and which step (new armies, attack, fortify), the clock;
- what the next traded set pays (R15), the regions' values (R11);
- the caption of an event ("… greift … an"), in German.

Lettering is HTML over the 3D picture, as in the Kopfnuss stages.

## Phone

Every screen a player sees: claim, place armies, trade a set, pick an attack (from, to, dice), again or stop,
move in, fortify, end the turn; waiting while others play; the hand of cards; out of the game.

Picking a territory on a phone is the open question. Three options, each as a rendered phone screen:

1. a small map of the board, tapped (zoomable, the player's lands in their colour);
2. two short lists: first the own land, then its enemy neighbours, grouped by region;
3. numbers on the TV's discs and number keys on the phone (the existing `Choice` with `numbered`).

Mine: option 1 with option 2's list underneath for a fat thumb. Only what this player may see goes to a
phone: every hand of cards is private.

## Steps

- [ ] TV pictures per step and the three phone options rendered at phone size, checked at full size, opened,
      copied to the share.
- [ ] The user picks; the picks go into `concept/screens.md` with the pictures in `reports/`.

## Success

The user has picked the TV layout and the phone's way of choosing a territory.
