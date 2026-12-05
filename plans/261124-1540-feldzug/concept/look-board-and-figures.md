# Feldzug: look of the board and the figures

Feldzug is the territory-conquest game of the board-games plan (`plans/261106-1830-board-games/plan.md`, game 9).
This is what it looks like on the TV. The user decided it on 2026-11-24 from rendered pictures and approved
this document on 2026-11-25 ("document looks right").
Nothing here is built in the game yet, and the map in every picture is a generated stand-in.

## Decisions (user, 2026-11-24 and 25)

| What | The user's words | Meaning |
|---|---|---|
| First study rejected | "wow is that ugly. for board figures use tin figures with a realistic metalic looks", then "Board is out too" | No chalk map on patio slabs, no chestnut men (the poster's world). Pieces are tin figures that look like real metal. |
| How the figures are made | "Meshy sculpts" | Sculpted models from Meshy, the metal made by us. |
| Board | "Board 1 the landscape model but slighty reduced.", then "use step 2 clearly reduced" | A landscape model, at the calmer of the two reduced steps shown. |
| Finish | "B: coloured lacquer" | The whole figure is tin under a lacquer in the player's colour. |
| Map structure (2026-11-25) | "our needs structured like" a picture of the original's board | The real map has the original's structure: six regions of 12, 9, 7, 6, 4 and 4 territories, the same links between regions and the same number of ways into each. Numbers: `../research/original-rules-and-board-structure.md`. |
| Map network (2026-11-28) | "yes A" | Every territory links to the same territories as its counterpart on the original's board, so the game plays the same. Shapes, coasts, terrain and names are ours. |

The picture of exactly this combination: `../reports/feldzug-look4-chosen-landscape-step-2-lacquered-figures.jpg`.

## Why it looks like this

- The user wants real materials: cast metal, a model landscape, resin water. Not drawn, not a toy from the garden.
- From the sofa you must see at once whose armies stand where. Bare tin armies all look alike; lacquer fixes that
  and still reads as metal.
- The landscape is reduced so that figures and counts stand out and the board does not compete with them.

## The board

A landscape model in an oak tray, 1.6 m by 0.9 m, on a dark table. Step 2 means open country:

- about 1,400 small trees (the forest region still reads as forest), 18 houses in 7 villages;
- fields almost one colour, in large soft patches; meadows nearly one green;
- mountains up to 32 mm with rock and a little snow, flat where pieces stand;
- the sea is tinted casting resin, pale over the shore and dark where it is deep.

Regions are told apart by terrain alone: mountains, forest, wheat land, meadows, and two islands. No colour blocks.
A border is a pale line with a dark edge, wider between regions (4 mm) than between territories (2 mm); trees keep
5 mm clear of it. A sea route is a row of white studs from shore to shore.

## The figures

| Piece | Counts as | Size on the board | Sculpt |
|---|---|---|---|
| Foot soldier, musket shouldered | 1 army | 76 mm tall | `soldier.glb` |
| Hussar on a walking horse | 5 armies | 92 mm tall, 85 mm long | `rider.glb` |
| Field cannon | 10 armies | 94 mm long | `cannon.glb` |

- Cast tin: bright on raised edges, a dark wash left in every fold. Over it a lacquer in the player's colour; the
  base plate is enamel in the same colour.
- At most three figures stand in a territory. They are 1.15 times their true scale so they read from the sofa.
- Tin figures are moved, not animated. No painted uniforms.

## Owner and count

Next to the figures lies a satin enamel disc, 40 mm across, in the owner's colour, with the army count as a raised
white numeral. It lies on the side towards the viewer, so a territory's own figures never cover it.

## Camera and light

- TV view: from the south, 54° down, 50 mm lens, 2.78 m from the board's centre. The whole tray fills the picture.
- Close-up for an attack: low over a border, about 40 cm away, shallow focus.
- Light: a window from the back left, a warm lamp from the front right, a room reflected in the metal.

## What would make it a failure

- It looks like the original: its world map, its territory names, its colour blocks, its piece shapes.
- The landscape is so busy that pieces and counts get lost in it (the reason for step 2).
- The metal reads as grey plastic. Without a room to reflect, it will.

## How it gets into the game (my calls, not yet the user's)

Three ways were weighed:

1. **A set built in Blender and baked** (picked). A builder script makes the terrain, trees and houses from the
   map data and bakes the light into textures the TV draws as they are, as the Kopfnuss stages are made
   (`crates/mediagram-game/tools/kopfnuss-arena`). Figures and discs are drawn live: light versions of the three
   sculpts with their detail baked in, a metal material and one small room picture for reflections.
2. Terrain made at run time from a height picture. Smaller download and no re-bake after a map change, but it
   looks plainer and needs its own shading code.
3. One still picture of the board with figures drawn on top. The best board picture, but no close-up camera,
   and the figures would not sit in the board's light.

Way 1 because the repo already works this way for two games and because metal needs a real 3D scene around it.

## Stand-ins and open points

- **The map.** The pictures use a generated map with the original's totals (42 territories in six regions of
  12, 9, 7, 6, 4 and 4) but not its structure: the regions were cut from one blob. The real map, an invented
  world with its own names, gets that structure and is drawn and balanced first (plan, phase 2); the board
  builder then reads the same map data as the rules. Which region is the island and which the mountains is
  decided with the real map, so "two islands" above describes the stand-in only.
- **Covered counts.** A tall piece can hide the disc of the territory behind it. The real map gives every
  territory hand-placed spots for its disc and figures.
- **Two pinks.** A player's colour comes from the seat (`room_seats.rs`, `PLAYER_COLORS`); seats 1 and 6 are
  `#ef476f` and `#f15bb5`, which look alike as lacquer. The pictures use orange `#fb8500` for the sixth player.
  To decide with the user.
- **Light figures.** The sculpts have about a million triangles each (cut to 300,000 for the pictures). The game
  needs versions of a few thousand triangles with baked detail. Not made.
- **Not designed yet:** dice, the attack scene, where the players' avatars are, how a conquered territory changes hands.
- **Not measured:** everything here is a Blender render. Frame rate and look on the funstation are unknown.

## Where things are

- Sheets: `../reports/` (figures in both finishes, both boards, the three reduction steps, the chosen look).
- Study scripts, renders and the three sculpts: `~/.cache/feldzug-board/look-study-2/` and
  `~/.cache/feldzug-board/tin-figures/` on the development PC. `FZ_REDUCE=2 FZ_LACQUER=1` gives the chosen look.
  They move into `crates/mediagram-game/tools/feldzug-board/` when the board is built.
- Sculpts: Meshy image-to-3D, model meshy-7.1, mesh only, from design pictures made with nano-banana-pro.
  3D tasks `01a20d61-a653-73de-b809-c43ac37b4c34` (soldier; the file holds two soldiers, one is used),
  `01a20d61-ac1a-726f-9c66-1d387abf59e9` (rider), `01a20d62-9e58-7671-a436-276d56deff8a` (cannon). 96 credits.
- Textures and room light: Poly Haven, CC0 (`aerial_rocks_02`, `coast_sand_01`, `oak_veneer_01`,
  `smoked_walnut_veneer`, `old_room`).

## Order from here

The plan: `../plan.md` (eight phases, from the rules to the play test).
