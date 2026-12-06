# Phase 4 — Event animations

Status: outline · Depends on phase 3

The look document leaves these open: dice, the attack scene, where the players' avatars are, how a conquered
territory changes hands. Tin figures are moved, not animated (look document), so every event is told with
moves, the camera and the dice.

## Events, one storyboard each

| Event | Rule | What has to be seen |
|---|---|---|
| Claim and first armies | R7, R26–R27 | whose turn, which land, the figure set down |
| New armies | R10–R12, R16 | how many and why (lands, regions, a set), where they go |
| Set traded | R13–R15 | the three cards, what they pay, the next set's value |
| Attack declared | R17 | from where to where; the close-up camera over the border |
| Dice | R18–R19 | up to 3 against up to 2, which pairs are compared, who loses what |
| Losses | R19 | figures taken off, the disc's number changing |
| Conquest | R20 | the land changes colour: figures and disc swapped; armies moving in |
| A player is out | R22 | the last land falls, the cards change hands |
| Card earned | R21 | one card at the end of the turn |
| Region held | R11 | the whole region in one colour, its value |
| Fortify | R23 | armies marching to the neighbour |
| Victory | R24 | the board in one colour, the winner's avatar |

Also decided here: what the dice look like and where they roll (on the table beside the tray, in a tray of
their own), and where the lobby avatars are (around the tray, or only as heads in the TV's strip).

## Steps

- [ ] A storyboard per event: three to five key frames rendered in Blender at the chosen look, with the time
      each takes. Two options where the staging is open (dice, conquest, avatars).
- [ ] Every sheet checked at full size, opened, copied to the share; the user picks per event.
- [ ] The times go into `play.rs` (`THINK`) and the game length is measured again; the report gets the new table.
- [ ] The picks written into `concept/event-animations.md`.

## Success

Every event has an approved storyboard with times; the game length with those times is known.
