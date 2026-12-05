# Feldzug balance: the original's graph against our map

## Result (2026-11-28): the original's network, our drawing — the same game

The user chose option A on 2026-11-28 ("yes A"): every territory links to the same territories as its
counterpart on the original's board. Our map (`crates/mediagram-game/maps/feldzug-world.json`, from
`tools/feldzug-map/world-source.json`) now has exactly that network: `make_map.py --check` and the test
`our_map_links_like_the_original_territory_to_territory` compare it link for link.

Bots, 2,000 games per player count, same seeds as below: **every number of both tables is equal to the original
graph's; largest gap 0 points.** Our territories are numbered in the order of their counterparts, so the bots play
the very same games. Game length, seat and style balance, and every region's share are the original's.

How the map is drawn: the network is laid out without crossing links in our arrangement, and every territory grows
from its point and along its links to their middle, so linked territories meet. 82 links are land borders, the
island's one link is a sea route; no border had to be cut into water. Territories 166–452 cm².

The arrangement follows from the network: around the 12-region the neighbours must come in the original's order
(the 9, the island, the 6, the 7), so the regions lie roughly where the original has them. Ours differs in that
the 9 and the 12 meet across the top of the board (the original links them around its edge), the land is a ring
around an inner sea, and the shapes, coasts and names are our own.

How it plays on our map (bots, assumed think times; identical to the original graph's):

| Players | Minutes p10 / p50 / p90 | Setup min | Rounds p50 | No end | First player wins (fair) | After 1st out, min p50 | Win vs fair: cautious/balanced/bold | Sets | Most armies p90 |
|---|---|---|---|---|---|---|---|---|---|
| 2 | 18 / 30 / 70 | 5 | 15 | 0 % | 50 % (50 %) | 0 | 0.72/1.10/1.18 | 9.6 | 104 |
| 3 | 24 / 40 / 127 | 7 | 15 | 0 % | 26 % (33 %) | 6 | 0.96/1.03/1.01 | 14.2 | 159 |
| 4 | 26 / 34 / 95 | 8 | 10 | 0 % | 4 % (25 %) | 7 | 0.88/1.05/1.07 | 11.9 | 121 |
| 5 | 39 / 80 / 176 | 8 | 18 | 0 % | 14 % (20 %) | 44 | 0.83/1.03/1.14 | 21.3 | 240 |
| 6 | 53 / 93 / 187 | 8 | 19 | 0 % | 16 % (17 %) | 56 | 0.92/0.96/1.12 | 24.2 | 267 |

In plain words:

- **Game length:** half the games take up to 30 minutes with 2 players, 40 with 3, 34 with 4, 80 with 5 and 93
  with 6; one game in ten runs past 70, 127, 95, 176 and 187 minutes.
- **Out early:** the first player knocked out then waits a median of 6 (3 players), 7 (4), 44 (5) and 56 (6)
  minutes until the game ends.
- **First player wins 4 % at 4 players:** this comes from the bots (they claim regions in lockstep and stack their
  whole reserve on one territory), not from the game; it is the same on the original's graph. Who moves first is
  fair in the 2-player game, where territories are dealt.
- With 5 or 6 players this is an evening's game: 1.5 hours in the middle, 3 hours for one game in ten. The plan
  brings the rulebook's shorter variants back to the user at this point (asked 2026-11-28).

Pictures: `feldzug-map-2-network-board.jpg` (TV view and close-up, chosen look), `feldzug-map-2-network-structure.jpg`.

Room: on a mixed game position no pieces clash. With two cannons and a rider on every territory, 18 pieces in 12
territories stand 2–15 mm closer than their room; phase 3 sets each territory's spots by hand.

---

## Earlier: the first map (structure counts only, 2026-11-25)

Bots: three styles (cautious, balanced, bold), the same on both maps, 2,000 games per player count, same seeds.
Original: `../research/reference-graph.json` (the original board's 42 territories and 83 links, codes for names).
Ours: `crates/mediagram-game/maps/feldzug-world.json` from `tools/feldzug-map/world-source.json`.
Minutes from assumed think times (`play.rs`, `THINK`), not from a real evening. Noise: about ±1–2 points.

## What our map matches

- The structure table exactly: per region its territories, value, links inside, gates and links out; the links
  between each pair of regions (shape tests in `world_tests.rs`).
- Which regions each gate territory faces, per region (e.g. the 12's hub faces the 7 twice and the 6 twice).
- Not matched: how the territories connect inside a region (4 neighbour counts differ), and the geometry is ours.

## How it plays

Per player count, original first, ours second:

| Map | Players | Minutes p10 / p50 / p90 | Setup min | Rounds p50 | No end | First player wins (fair) | After 1st out, min p50 | Win vs fair: cautious/balanced/bold | Sets | Most armies p90 |
|---|---|---|---|---|---|---|---|---|---|---|
| original | 2 | 18 / 30 / 70 | 5 | 15 | 0 % | 50 % (50 %) | 0 | 0.72/1.10/1.18 | 9.6 | 104 |
| ours | 2 | 19 / 33 / 81 | 5 | 16 | 0 % | 53 % (50 %) | 0 | 0.72/1.12/1.16 | 10.4 | 123 |
| original | 3 | 24 / 40 / 127 | 7 | 15 | 0 % | 26 % (33 %) | 6 | 0.96/1.03/1.01 | 14.2 | 159 |
| ours | 3 | 26 / 53 / 148 | 7 | 20 | 0 % | 25 % (33 %) | 9 | 0.92/1.03/1.05 | 16.9 | 203 |
| original | 4 | 26 / 34 / 95 | 8 | 10 | 0 % | 4 % (25 %) | 7 | 0.88/1.05/1.07 | 11.9 | 121 |
| ours | 4 | 27 / 34 / 105 | 8 | 11 | 0 % | 4 % (25 %) | 7 | 0.88/1.02/1.11 | 12.3 | 139 |
| original | 5 | 39 / 80 / 176 | 8 | 18 | 0 % | 14 % (20 %) | 44 | 0.83/1.03/1.14 | 21.3 | 240 |
| ours | 5 | 41 / 86 / 188 | 8 | 20 | 0 % | 13 % (20 %) | 48 | 0.84/1.00/1.15 | 22.4 | 277 |
| original | 6 | 53 / 93 / 187 | 8 | 19 | 0 % | 16 % (17 %) | 56 | 0.92/0.96/1.12 | 24.2 | 267 |
| ours | 6 | 52 / 96 / 195 | 8 | 20 | 0 % | 15 % (17 %) | 59 | 0.83/1.04/1.12 | 25.0 | 291 |

Per region (in the order of the structure table: the 12, 9, 7, 6, mainland 4, island 4), original / ours:

| Players | Region (lands) | First region held | Rounds held | First holder wins | Largest gap |
|---|---|---|---|---|---|
| 2 | 1 (12) | 5 / 3 % | 23 / 20 % | 91 / 91 % | 3 |
| 2 | 2 (9) | 7 / 3 % | 34 / 31 % | 81 / 78 % | 4 |
| 2 | 3 (7) | 8 / 7 % | 35 / 34 % | 86 / 83 % | 3 |
| 2 | 4 (6) | 9 / 12 % | 38 / 40 % | 78 / 77 % | 3 |
| 2 | 5 (4) | 32 / 30 % | 51 / 50 % | 65 / 66 % | 2 |
| 2 | 6 (4) | 63 / 67 % | 54 / 56 % | 70 / 69 % | 4 |
| 3 | 1 (12) | 12 / 4 % | 23 / 17 % | 85 / 82 % | 8 |
| 3 | 2 (9) | 10 / 6 % | 37 / 33 % | 78 / 72 % | 6 |
| 3 | 3 (7) | 18 / 12 % | 36 / 34 % | 78 / 72 % | 6 |
| 3 | 4 (6) | 13 / 18 % | 40 / 44 % | 73 / 69 % | 5 |
| 3 | 5 (4) | 40 / 48 % | 53 / 56 % | 66 / 61 % | 8 |
| 3 | 6 (4) | 27 / 38 % | 43 / 47 % | 57 / 49 % | 11 |
| 4 | 1 (12) | 0 / 0 % | 20 / 19 % | 90 / 92 % | 2 |
| 4 | 2 (9) | 14 / 2 % | 51 / 42 % | 88 / 88 % | 12 |
| 4 | 3 (7) | 2 / 1 % | 45 / 45 % | 89 / 88 % | 1 |
| 4 | 4 (6) | 1 / 17 % | 51 / 63 % | 84 / 87 % | 16 |
| 4 | 5 (4) | 95 / 93 % | 86 / 85 % | 87 / 88 % | 2 |
| 4 | 6 (4) | 3 / 3 % | 35 / 34 % | 50 / 51 % | 1 |
| 5 | 1 (12) | 0 / 0 % | 18 / 16 % | 71 / 73 % | 2 |
| 5 | 2 (9) | 4 / 1 % | 40 / 38 % | 54 / 55 % | 3 |
| 5 | 3 (7) | 1 / 1 % | 34 / 35 % | 53 / 50 % | 3 |
| 5 | 4 (6) | 39 / 51 % | 52 / 52 % | 35 / 36 % | 12 |
| 5 | 5 (4) | 87 / 81 % | 76 / 77 % | 43 / 45 % | 6 |
| 5 | 6 (4) | 3 / 4 % | 53 / 52 % | 39 / 37 % | 2 |
| 6 | 1 (12) | 0 / 1 % | 17 / 15 % | 66 / 70 % | 4 |
| 6 | 2 (9) | 4 / 5 % | 34 / 33 % | 43 / 45 % | 2 |
| 6 | 3 (7) | 3 / 3 % | 31 / 32 % | 41 / 40 % | 1 |
| 6 | 4 (6) | 70 / 68 % | 49 / 50 % | 30 / 31 % | 2 |
| 6 | 5 (4) | 24 / 24 % | 54 / 55 % | 29 / 31 % | 2 |
| 6 | 6 (4) | 10 / 12 % | 56 / 54 % | 35 / 35 % | 2 |


## Reading

- Game length matches within about 10 % at 2, 4, 5 and 6 players; at 3 players ours runs longer (53 against 40
  minutes median).
- Who wins does not depend on seat or style more on ours than on the original's.
- 20 of 30 region rows are within 3 points; the rest differ in "first region held" by up to 16 points (4 players:
  the 6-region is held first in 17 % of our games against 1 %). That share depends on how territories connect
  inside a region, which our map draws its own way.
- Equal counts alone (first try) gave gaps up to 28 points; matching what each gate faces brought it to 16.
- Getting every row within 3 points would need the original's network inside the regions too: the same
  territory-to-territory links, drawn with our shapes, coasts and names. That is the user's decision.

## Room on the board

With two cannons and a rider on every territory (the late game: the bots' biggest stacks reach 100–300), the
look-study placement leaves 3 pieces closer than their room (territories 9 and 28); 12 on the first map.
Smallest territory 159 cm², median 223.

## Open

- Shorter games for 5–6 players? The rulebook's variants: Capital (each player picks a headquarters; capture the
  others' while holding yours; with 4 players any 2, with 5–6 any 3) and Secret Mission (each player a mission
  card). Asked 2026-11-28.
- Resolved: the network inside the regions (user, 2026-11-28: "yes A"); the first map's look problems (rectangle of
  land, canals, lakes in the island) are gone with the network map.
