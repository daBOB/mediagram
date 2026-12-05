# Phase 3 — Territories and cards

Status: outline · Depends on phase 2 (the map the user said yes to)

Lesson (`tasks/lessons.md`, Lebensweg): a board game's concept is its fields, cards and event animations, each
shown and approved, before any mockup or view.

## What gets decided here

- **Names.** 6 region names and 42 territory names: German, invented, grown from each region's terrain. None
  from the original, none of a real place. Delivered as a list and on the flat map sheet.
- **Terrain.** Which region is the mountains, the forest, the wheat land, the meadows and the two islands, and
  what marks each territory inside it (a pass, a lake, a village), so a name can be found on the board.
- **Where names show.** The landscape carries no lettering today. Two or three rendered options, for example:
  small engraved plates on the board; names only in the TV's caption and on the phone; names fading in on the
  board while a player picks.
- **Spots.** A place for the count disc and three figures in every territory, set by hand in
  `tools/feldzug-map/world-source.json`. Checked from the TV camera: no disc hidden behind a neighbour's
  tallest figures, worst case a cannon on every spot.
- **Cards.** 44 cards: the face (the territory's outline, its name, one of the three tin figures), the wild
  card, the back, and where a card shows (phone hand, TV when a set is traded). Two rendered looks.
- **Sixth colour.** Orange or the second pink, on a rendered row of six lacquered soldiers.

## Steps

- [ ] Names list and terrain per region as a proposal; the user corrects it.
- [ ] Spots set by hand; the covered-disc check as a script beside `make_map.py`; its picture from the TV camera.
- [ ] Name options and card looks rendered at the chosen look, checked at full size, opened, copied to the share.
- [ ] The user's picks written into `concept/territories-and-cards.md`; the names into `world-source.json`
      and, through `make_map.py`, into `maps/feldzug-world.json`.

## Success

The user has approved the names, how names show, the card look and the sixth colour; the map file carries
the final names and spots; phase 2's shape tests still pass.
