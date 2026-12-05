# Phase 2 — Map and balance with bots

Status: done 2026-11-28 except the worst-case room check (moved to phase 3's hand-set spots), uncommitted · Depends on phase 1 · Spec: `research/original-rules-and-board-structure.md` (structure table)

## Context

- User, 2026-11-25, with a picture of the original's board: "our needs structured like" it. The stand-in map of
  the look study had the totals (42 lands, regions of 12, 9, 7, 6, 4, 4) but not the structure: its regions
  were cut from one blob. Ours gets the structure table; shapes, coasts, names and the arrangement inside a
  region stay ours.
- User, 2026-11-28: "yes A": the original's network territory to territory, our drawing. Map v1 (structure counts
  and gate faces only) played up to 16 points off; see the report. Every land in `world-source.json` gets the code
  of its counterpart in `research/reference-graph.json` (`"ref"`), its links are that land's links, and the tuner
  moves seeds until every one of them is a border (or the island's sea route).
- Standing rule: equal totals do not give equal balance; measure the original's graph and ours with the same bots.
- Templates: `tools/fluechtig-city/` (map tools), `src/grand_allee/bots.rs`, `src/bin/grand-allee-sim.rs`.
- Study scripts that draw a map on the board: `~/.cache/feldzug-board/look-study-2/` (`fz2_maps.py` reads a
  folder with `ids.png` and `layout.json`; `FZ_REDUCE=2 FZ_LACQUER=1` is the chosen look).

## Files

| File | Holds |
|---|---|
| `plans/261124-1540-feldzug/research/reference-graph.json` | the original's graph in `World` JSON, codes for names; for the comparison only, never shipped |
| `crates/mediagram-game/src/feldzug/shape.rs` (+ `shape_tests.rs`) | a map's structure as numbers, and the target |
| `crates/mediagram-game/tools/feldzug-map/world-source.json` | written by hand: regions, lands with seed points, sea routes |
| `crates/mediagram-game/tools/feldzug-map/make_map.py` | draws the map from the source, derives the links, checks the shape |
| `crates/mediagram-game/maps/feldzug-world.json`, `tools/feldzug-map/ids.png` | the map the rules and the board builder read |
| `crates/mediagram-game/src/feldzug/world.rs` | gains `pub fn world() -> &'static Arc<World>` |
| `crates/mediagram-game/src/feldzug/bots.rs` (+ `bots_tests.rs`) | three styles and the house |
| `crates/mediagram-game/src/feldzug/play.rs`, `src/bin/feldzug-sim.rs` | one whole game with bots; many games as a table |
| `plans/261124-1540-feldzug/reports/feldzug-balance-original-graph-vs-ours-report.md` | the numbers |

## Task 1: the structure as numbers (`shape.rs`)

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegionShape { pub lands: u8, pub bonus: u8, pub inside: u8, pub gates: u8, pub out: u8 }
pub fn shape(world: &World) -> Vec<RegionShape>;          // sorted: most lands, then most links out, then highest bonus
pub fn region_links(world: &World) -> Vec<(u8, u8, u8)>;  // (index in `shape`, index in `shape`, links), first < second
pub const TARGET: [RegionShape; 6];
pub const TARGET_LINKS: [(u8, u8, u8); 8];
```

`gates` = lands with a link out of their region; `inside`, `out` = links inside, links out.
`TARGET` (lands, bonus, inside, gates, out): (12, 7, 22, 5, 8) · (9, 5, 16, 3, 3) · (7, 5, 12, 4, 8) ·
(6, 3, 9, 3, 6) · (4, 2, 5, 2, 2) · (4, 2, 5, 1, 1).
`TARGET_LINKS`: (0,1,1) · (0,2,4) · (0,3,2) · (0,5,1) · (1,2,1) · (1,4,1) · (2,3,3) · (3,4,1).

- [x] `the_small_world_has_this_shape`: `shape(small_world())` → (3, 3, 3, 1, 1) and (3, 2, 3, 1, 1);
      `region_links` → `[(0, 1, 1)]`.
- [x] `the_target_adds_up`: 42 lands, 69 links inside, 28 link ends out (14 links), `TARGET_LINKS` sums to 14.

## Task 2: the original's graph as a reference

- [x] Count the links in the user's picture again, line by line, against the list in the research file; fix the file if they differ.
- [x] Write `research/reference-graph.json`: regions named `12`, `9`, `7`, `6`, `4a`, `4b` with the values, lands
      named by their codes (`A1` …), the 83 links.
- [x] `a_reference_graph_has_the_target_shape` (a test that reads the file by path and is skipped when the
      plans folder is absent): `shape` == `TARGET`, `region_links` == `TARGET_LINKS`.

## Task 3: our map

`world-source.json`: the plan is 1600 × 900 (the board in mm). Per region: working name, bonus, terrain
(from the look document: mountains, forest, wheat land, meadows, two islands). Per land: working name, region,
seed point. `sea`: pairs of lands joined by a sea route. Final names come in phase 3.

`make_map.py` (system Python, numpy + Pillow): draws the coast, grows each land from its seed, writes `ids.png`,
takes a land link from every shared border of at least 12 px and adds the sea routes, writes
`maps/feldzug-world.json` (the `World` format plus `spot` per land and the `sea` list) and the `layout.json`
the study scripts read. Every run prints the shape table and exits 1, writing nothing, if it differs from the target.

- [x] Lay the six regions out on paper first: which is the island (one gate), which hangs on two gates, where
      the 12 touches the 7 four times. Not the original's geography: no region where the original has it.
- [x] Write the source, run `make_map.py --check`, move seeds until the shape is the target.
- [ ] Room on the board: run `fz2_maps.py` on the new layout with a cannon, a cannon and a rider on every land;
      it must report 0 pieces closer than their room allows and every piece inside its own land.
- [x] `world()` in `world.rs` (`include_str!` + `LazyLock`), and in `world_tests.rs`:
      `our_map_has_the_targets_shape` (`shape` == `TARGET`, `region_links` == `TARGET_LINKS`, 42 lands, 83 links),
      `the_deck_has_14_of_each_piece`, `two_players_are_dealt_14_lands_each`.

## Task 4: bots (`bots.rs`)

```rust
pub enum Style { Cautious, Balanced, Bold }
pub const STYLES: [Style; 3];
pub struct Bot { pub style: Style, pub house: bool }
impl Bot {
    pub fn claim(&self, t: &Table, seat: Seat, rng: &mut StdRng) -> Land;
    pub fn place(&self, t: &Table, seat: Seat) -> Land;
    pub fn trade(&self, t: &Table, seat: Seat) -> Option<[usize; 3]>;
    pub fn attack(&self, t: &Table, seat: Seat) -> Option<(Land, Land, u8)>;   // from, to, dice
    pub fn occupy(&self, t: &Table) -> u16;
    pub fn fortify(&self, t: &Table, seat: Seat) -> Option<(Land, Land, u16)>;
}
```

- Claim: a free land of the region where the seat holds the largest share, else of the smallest region.
- Place: the own land whose enemy neighbours hold the most armies.
- Trade: when it must; Bold as soon as it has a set.
- Attack: the pair with the best own-to-enemy army ratio, taken if the ratio is at least 3 / 2 / 1.5
  (Cautious / Balanced / Bold); first choice is an attack that completes a region or takes a seat's last land.
- Occupy: everything but one if the land left behind has no enemy neighbour, else the least allowed.
- Fortify: from the land with the most armies and no enemy neighbour to a linked land that has one.
- The house (`house: true`) plays Cautious and never attacks.

- [x] `a_bot_only_makes_legal_moves`: 200 seeded games on the small world, three seats, one style each; every
      move the bots return is accepted by the `Table`.
- [x] `the_house_never_attacks`: `attack` is `None` on a table where Bold attacks.

## Task 5: one game, many games (`play.rs`, `feldzug-sim.rs`)

```rust
pub struct Think { pub claim: f64, pub place: f64, pub attack: f64, pub roll: f64, pub occupy: f64, pub fortify: f64 }
pub const THINK: Think;   // seconds: 4, 4, 5, 2.5, 3, 5 — assumed until a test night measures them
pub struct Record { pub styles: Vec<Style>, pub rounds: u32, pub setup_minutes: f64, pub minutes: f64, pub winner: Option<Seat>,
    pub first_holder: Vec<Option<Seat>>, pub held_rounds: Vec<u32>, pub out_at_minute: Vec<Option<f64>>, pub sets_traded: u16, pub most_armies: u16 }
pub fn play(seed: u64, players: usize, world: Arc<World>, rules: Rules) -> Record;
```

A game that is not won after 300 rounds ends with `winner: None` and is counted as such.
`feldzug-sim -- [--games 2000] [--players 2,3,4,5,6] [--world <json>]` prints one row per player count:
minutes p10 / p50 / p90, setup minutes, rounds, games with no end, seat 1 wins, win share by style against
fair, and per region (in `shape` order) how often it is the first region held, the share of rounds it is
held, and how often its first holder wins; minutes from the first elimination to the end.

- [x] `a_game_ends_and_names_a_winner`: `play(1, 3, small_world(), default)` → `winner` is `Some`.
- [x] `the_same_seed_plays_the_same_game`: two calls, equal records.

## Task 6: original graph against ours

- [x] 2,000 games per player count on `reference-graph.json` and on our map; both tables into the report.
- [x] Target: every per-region share and seat 1's win share within 3 points of the reference. If not, change
      the arrangement inside a region (the shape stays) and measure again.
- [x] The report states game length and the wait of an eliminated player plainly: they decide whether the
      rulebook's shorter variants go to the user as a question.

## Task 7: show it

- [x] Render the map on the board in the chosen look (TV view and one close-up), and a flat sheet of the
      structure: regions, links, sea routes, the shape table beside the target.
- [x] Check both at full size, open them, copy them to `/media/DBI/Altmueller/temp/`.

## Success

The shape tests pass on our map; the report shows ours within 3 points of the reference; the user has seen
the map and the game length and said yes to the map.

## How the map was made, and what did not work (2026-11-28)

- **Made network-first.** The original's network is laid out without crossing links in our arrangement (each
  region's part of a flat drawing turned or mirrored into its frame), every territory grows from its point and
  from points along its links to their middle (`"skeleton": true`), and `tune_map.py` then only evens out room,
  coast and the island's sea route. All 82 land links were borders at once; one tuning round gave a clean map.
- **Ruled out:** one Voronoi seed per territory nudged by the tuner (also with annealing, swaps and weighted links)
  stalled at 2–8 missing links over five rounds; pairing an existing map's territories with the original's by
  overlap left 9–15 missing.
- **Forced by the network:** the regions' cyclic order of neighbours is the original's (around the 12: the 9, the
  island, the 6, the 7). A band layout with two neighbours swapped cannot be drawn without crossings. Free are
  the shapes, coasts, names and which sea is the outer one.

## Redrawn as countries (2026-11-29)

- **Why:** the user called the skeleton map's territory shapes ugly (slivers, arms reaching into the next region,
  stair-step borders). Old source, ids.png, layout.json and world file are backed up in
  `~/.cache/feldzug-board/map-skeleton-2026-11-28/`; the skeleton method is still in `map_grow.py`.
- **How (`"method": "dual"`):** the straight-line drawing of the network between the seeds had no crossings: 40
  triangles and three water faces (the sea, two lakes). `map_dual.py` gives every land the part of each triangle
  round it nearest its corner and a coast strip into the water faces, looked up through a warp, so linked lands
  meet by construction and unlinked ones never touch. `relax_map.py` then moved the seeds (start: the skeleton
  map's seeds) for compact lands of similar size, water between unlinked shores, short land bridges and a 60–110 mm
  island crossing, never letting a link cross another.
- **Result:** the same network and world file links (bot numbers identical, checked with `feldzug-sim`), lands
  122–332 cm² (were 166–452), sheets `reports/feldzug-map-3-*.jpg`.
- **Ruled out:** a size weight per land (moving where borders cross each triangle) to even out areas: the weights
  ran to their limits and bent the shapes; coastal lands get their extra area from the coast strip, not the
  triangles.
