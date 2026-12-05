# The original's rules and board structure

Feldzug's rules are coded from this file, and every rule here carries its rulebook page so it can be checked
against the text again (lesson: read the rulebook, not a summary of it).

- Rulebook: Parker Brothers, "RISK", rules © 1959–1993, 16 pages. `https://www.hasbro.com/common/instruct/risk.pdf`,
  fetched 2026-11-25; copy at `~/.cache/feldzug-board/rulebook/risk.pdf` on the development PC.
- Board: the picture of the original's board the user sent on 2026-11-25 ("our needs structured like" it).

## Rules of the main game (World Domination)

| # | Rule | Page |
|---|---|---|
| R1 | The board has 6 continents and 42 territories; a continent has 4 to 12 territories. | 3 |
| R2 | 5 dice: 3 for the attacker, 2 for the defender. | 3 |
| R3 | Army pieces: infantry counts 1, cavalry 5, artillery 10; they are exchanged freely at any time. | 4, 6 |
| R4 | 44 cards: 42 show one territory and one of the three pieces; 2 wild cards show all three and no territory. | 4 |
| R5 | Object: occupy every territory, so that every opponent is eliminated. | 5 |
| R6 | Starting armies each: 3 players 35, 4 players 30, 5 players 25, 6 players 20. | 5 |
| R7 | Setup: everyone rolls one die; the highest places one army on any territory and so claims it. Then in turn, to the left, each places one army on an unclaimed territory until all 42 are claimed. Then each in turn places one more army on a territory of their own until all are placed. No limit per territory. | 5 |
| R8 | The deck is shuffled. Whoever placed the first army takes the first turn. | 5 |
| R9 | A turn has three steps in this order: get and place new armies, attack (optional), fortify (optional). | 6 |
| R10 | New armies for territories: territories ÷ 3, fraction dropped, but never fewer than 3. (11 → 3, 14 → 4, 17 → 5.) | 6 |
| R11 | New armies for continents: for each continent wholly occupied at the start of the turn, its value on the board's chart. | 6 |
| R12 | New armies go on any territories the player occupies. | 6 |
| R13 | A set is three cards with the same piece, or one of each piece, or any two plus a wild card. | 7 |
| R14 | Sets are traded at the beginning of a turn. With a set it is a choice; with 5 or 6 cards at the beginning of the turn at least one set must be traded, and a second may be. | 7 |
| R15 | A set's value counts the sets traded by anyone so far: 4, 6, 8, 10, 12, 15, then 5 more each time (20, 25, …). | 7–8 |
| R16 | If a traded card shows a territory the player occupies: 2 extra armies, both placed on that territory. At most 2 such extra armies per turn. | 8 |
| R17 | Attack only a territory that touches one of yours or is joined to it by a drawn line. The attacking territory needs at least 2 armies. Any number of attacks per turn, from and against any territories; stop whenever you like. | 8 |
| R18 | The attacker rolls 1, 2 or 3 dice and needs at least one more army in the territory than dice. The defender rolls 1 or 2 dice, 2 only with at least 2 armies there. Both say how many before rolling. | 9 |
| R19 | Compare the highest dice: attacker higher, the defender loses one army; otherwise (tie or lower) the attacker loses one. If both rolled more than one die, compare the next-highest the same way. The attacker never loses more than 2 per roll. | 9–10 |
| R20 | When the last defending army falls, the attacker occupies at once with at least as many armies as dice in the last roll, and leaves at least one behind. Every territory always holds at least one army. | 10 |
| R21 | One card, and only one, at the end of a turn in which the player captured at least one territory. | 7, 10 |
| R22 | Eliminating an opponent wins their cards. With 6 or more cards after that: trade at once until 4 or fewer, and stop at 4, 3 or 2. With fewer than 6: wait for the next turn. A card drawn at the end of the turn never forces a trade in that turn. | 10 |
| R23 | Fortify, at the end of the turn, whether or not the player attacked: any number of armies from one territory to one adjacent territory of their own, leaving at least one. | 10 |
| R24 | The winner is the first to eliminate every opponent by capturing all 42 territories. | 10 |

### Two players (pages 11–12)

| # | Rule |
|---|---|
| R25 | A third, neutral army. 40 armies for each of the three. |
| R26 | The 42 territory cards (no wild cards) are dealt into three piles of 14. Each player puts one army on each territory of their pile; the neutral army gets the other 14. |
| R27 | Then in turns: 2 of your own armies on any 1 or 2 of your territories, then 1 neutral army on any neutral territory. The wild cards go back in the deck. |
| R28 | A neutral territory is defended with dice like any other. Neutral armies never attack and get no new armies. |
| R29 | The winner captures all of the opponent's territories; the neutral army need not be eliminated. |

### Values that are on the board or in the box, not in the rulebook text

- Continent values (R11), from the board's chart: 12 territories → 7, 9 → 5, 7 → 5, 6 → 3, 4 → 2, 4 → 2.
- Pieces on the 42 territory cards (R4): 14 of each. Confirmed by the long-standing Risk FAQ
  (`https://www.kent.ac.uk/ims/personal/odl/riskfaq.htm`, §2.5): "The pack includes 14 of each symbol plus 2
  jokers … any 5 cards must contain a set."
- Rulebook pages 3–12 read again on 2026-11-25 against R1–R29: no difference found.

### The rulebook is silent on

- The deck running out. (Every traded set leaves play, so 44 cards can run out in a long game.)
- Which territory gets the 2 extra armies of R16 when two traded cards show territories the player occupies.

### In the rulebook, not used

Capital (page 12), Secret Mission (pages 13–14; it deals the territories instead of R7), and the expert
variations of page 15 (sets rising by 1, fortifying along a chain, re-rolls, commanders).

## Structure of the original's board

Read from the user's picture: 42 territories, 83 links, 14 of them between continents.

| Continent (size) | Value | Links inside | Territories with a link out | Links out | To |
|---|---|---|---|---|---|
| 12 | 7 | 22 | 5 | 8 | the 9: 1 · the 7: 4 · the 6: 2 · the island 4: 1 |
| 9 | 5 | 16 | 3 | 3 | the 12: 1 · the 7: 1 · the mainland 4: 1 |
| 7 | 5 | 12 | 4 | 8 | the 9: 1 · the 6: 3 · the 12: 4 |
| 6 | 3 | 9 | 3 | 6 | the mainland 4: 1 · the 7: 3 · the 12: 2 |
| 4, mainland | 2 | 5 | 2 | 2 | the 9: 1 · the 6: 1 |
| 4, island | 2 | 5 | 1 | 1 | the 12: 1 |

What that structure does in play: the island 4 has one way in, the mainland 4 two, the 9 three; the 7 and
the 12 are open on many sides and hard to hold; the 12 pays most.

### The links, for the balance comparison only

Codes are the continent's letter and the number printed on the territory in the user's picture
(N = the 9, S = the mainland 4, E = the 7, F = the 6, A = the 12, U = the island 4). My reading of the picture;
phase 2 counts it again line by line before using it.

```
N inside  N1-N2 N1-N6 N2-N6 N2-N7 N2-N9 N3-N4 N3-N9 N4-N7 N4-N8 N4-N9 N5-N6 N5-N7 N5-N8 N6-N7 N7-N8 N7-N9
S inside  S1-S2 S1-S4 S2-S3 S2-S4 S3-S4
E inside  E1-E2 E1-E3 E1-E4 E1-E7 E2-E4 E3-E4 E3-E5 E3-E6 E3-E7 E4-E6 E5-E6 E5-E7
F inside  F1-F2 F1-F5 F1-F6 F2-F3 F2-F4 F2-F5 F2-F6 F3-F5 F4-F6
A inside  A1-A2 A1-A3 A1-A7 A1-A11 A2-A3 A2-A8 A2-A9 A2-A10 A2-A11 A3-A7 A3-A9 A4-A6 A4-A8 A4-A10 A4-A12
          A5-A6 A5-A8 A6-A8 A6-A12 A8-A10 A10-A11 A10-A12
U inside  U1-U2 U1-U4 U2-U3 U2-U4 U3-U4
between   N1-A6 N5-E2 N3-S3 S2-F5 E7-F5 E5-F5 E5-F3 E5-A7 E6-A7 E6-A1 E6-A11 F3-A7 F2-A7 A9-U3
```
