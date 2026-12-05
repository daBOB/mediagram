# Phase 1 — Rules and numbers

Status: done 2026-11-25, uncommitted · Depends on nothing · Spec: `research/original-rules-and-board-structure.md` (rules R1–R29)

## Context

- Template: `crates/mediagram-game/src/grand_allee/` (rules beside the live game, tests as `*_tests.rs` named in
  `mod.rs`). Random numbers: `rand::rngs::StdRng`, passed in, never created inside the rules.
- This phase is pure rules: no clocks, no views, no real map. Tests run on a six-land map built in the tests.
- Run: `cargo test -p mediagram-game feldzug::` · lint: `cargo clippy -p mediagram-game --all-targets -- -D warnings`.

## Files

All new, in `crates/mediagram-game/src/feldzug/`; `src/lib.rs` gains `pub mod feldzug;`.

| File | Holds |
|---|---|
| `mod.rs` | module doc, the declarations, `Land`, `Seat`, `Illegal` |
| `world.rs` | the map as data: regions, lands, links |
| `numbers.rs` | `Rules`: every number of the rulebook in one place |
| `cards.rs` | the deck, what a set is, what a set pays |
| `table.rs` | `Table`: who holds what; setup; new armies |
| `trade.rs` | trading sets, drawing a card |
| `battle.rs` | dice, attack, moving in, taking a beaten player's cards |
| `turn.rs` | fortify, end of turn, turn order, winner |
| `neutral.rs` | the two-player game |

Shared types (`mod.rs`):

```rust
pub type Land = u8;   // index into World::lands
pub type Seat = u8;   // index into Table::reserve; the neutral army is a seat too
#[derive(Debug, PartialEq, Eq)]
pub enum Illegal { NoSuchLand, Taken, NotYours, OwnLand, NotLinked, TooFew, TooMany, NotASet, MustTrade, MustOccupy, NotNow }
```

Every task: write the named tests with the values given → run, see them fail → implement the signatures → run,
see them pass → clippy clean. A task is done when its tests pass alone.

## Task 0: the rulebook again

- [x] Read pages 3–12 of the rulebook against R1–R29 and correct the research file where it differs.
- [x] Find a list of the printed deck and confirm 14 cards of each piece; else ask the user.

## Task 1: the map as data (`world.rs`, `world_tests.rs`)

```rust
pub struct Region { pub name: String, pub bonus: u8 }
pub struct Territory { pub name: String, pub region: u8 }
pub struct World { pub regions: Vec<Region>, pub lands: Vec<Territory>, pub links: Vec<(Land, Land)>, /* neighbours, private */ }
impl World {
    pub fn new(regions: Vec<Region>, lands: Vec<Territory>, links: Vec<(Land, Land)>) -> Result<World, String>;
    pub fn from_json(text: &str) -> Result<World, String>;   // {"regions":[{"name","bonus"}],"lands":[{"name","region"}],"links":[[a,b]]}; other fields ignored
    pub fn neighbours(&self, land: Land) -> &[Land];          // sorted
    pub fn linked(&self, a: Land, b: Land) -> bool;
    pub fn lands_in(&self, region: u8) -> impl Iterator<Item = Land> + '_;
}
#[cfg(test)] pub(crate) fn small_world() -> std::sync::Arc<World>;
```

`small_world()`: region 0 "West" bonus 2 with lands 0, 1, 2; region 1 "Ost" bonus 3 with lands 3, 4, 5;
links 0-1, 0-2, 1-2, 2-3, 3-4, 3-5, 4-5.

- [x] `neighbours_go_both_ways`: `neighbours(2) == [0, 1, 3]`, `linked(3, 2)`, `!linked(0, 3)`.
- [x] `a_broken_map_is_refused`: `new` is `Err` for a link to land 9, a link 2-2, the link 0-1 twice, a land in
      region 5, a land with no link, and two halves with no link between them.
- [x] `reads_the_json_format`: the small world written as JSON, with an extra `"spot"` field on a land, loads with 6 lands and 7 links.

## Task 2: numbers and cards (`numbers.rs`, `cards.rs`, `cards_tests.rs`)

```rust
pub struct Rules { pub start_armies: [u16; 5], pub min_income: u16, pub lands_per_army: u16, pub set_values: [u16; 6],
                   pub set_step: u16, pub land_card_armies: u16, pub must_trade_at: usize, pub trade_down_from: usize, pub trade_down_to: usize }
pub enum Design { Soldier, Rider, Cannon }
pub enum Card { Land { land: Land, design: Design }, Wild }
pub fn deck(world: &World) -> Vec<Card>;             // one card per land, designs in turn by land index, plus 2 wild (R4)
pub fn is_set(cards: [Card; 3]) -> bool;             // R13
pub fn set_value(rules: &Rules, sets_traded: u16) -> u16;   // R15
```

`Rules::default()`: `start_armies [40, 35, 30, 25, 20]` for 2–6 players (R6, R25), `min_income 3`,
`lands_per_army 3` (R10), `set_values [4, 6, 8, 10, 12, 15]`, `set_step 5` (R15), `land_card_armies 2` (R16),
`must_trade_at 5` (R14), `trade_down_from 6`, `trade_down_to 4` (R22).

- [x] `the_deck_is_one_card_a_land_and_two_wilds`: small world → 8 cards, 2 of each design, 2 wild.
- [x] `sets_as_the_rulebook_draws_them`: three soldiers ✓ · soldier, rider, cannon ✓ · two soldiers and a wild ✓ ·
      soldier, rider, wild ✓ · two wilds and a soldier ✓ · two soldiers and a rider ✗ · two riders and a cannon ✗.
- [x] `set_values_rise_as_printed`: `sets_traded` 0…8 → 4, 6, 8, 10, 12, 15, 20, 25, 30.

## Task 3: the table, setup, new armies (`table.rs`, `table_tests.rs`)

```rust
pub struct Table { pub world: Arc<World>, pub rules: Rules, pub owner: Vec<Option<Seat>>, pub armies: Vec<u16>,
    pub reserve: Vec<u16>, pub hands: Vec<Vec<Card>>, pub deck: Vec<Card>, pub traded: Vec<Card>, pub sets_traded: u16,
    pub neutral: Option<Seat>, pub captured: bool, pub land_bonus_used: bool, pub trading_down: bool,
    pub occupying: Option<Occupy>, pub fortified: bool }
pub struct Occupy { pub from: Land, pub to: Land, pub min: u16 }   // a captured land waiting for its armies (R20)
impl Table {
    pub fn new(world: Arc<World>, players: usize, rules: Rules, rng: &mut StdRng) -> Table;   // 3–6 here, 2 in task 7
    pub fn claim(&mut self, seat: Seat, land: Land) -> Result<(), Illegal>;                   // R7
    pub fn all_claimed(&self) -> bool;
    pub fn place(&mut self, seat: Seat, land: Land, count: u16) -> Result<(), Illegal>;       // R7, R12
    pub fn lands_of(&self, seat: Seat) -> usize;
    pub fn holds(&self, seat: Seat, region: u8) -> bool;
    pub fn income(&self, seat: Seat) -> u16;                                                  // R10 + R11
    pub fn begin_turn(&mut self, seat: Seat);   // income into the reserve; clears captured, land_bonus_used, fortified
}
pub fn land_income(rules: &Rules, lands: usize) -> u16;                                       // R10
```

- [x] `starting_armies_by_player_count`: 3, 4, 5, 6 players → every reserve 35, 30, 25, 20.
- [x] `claiming_takes_one_army_and_an_empty_land`: `claim(0, 2)` → owner `Some(0)`, 1 army, reserve 34;
      `claim(1, 2)` → `Taken`; `claim(0, 9)` → `NoSuchLand`.
- [x] `placing_needs_your_own_land_and_enough_armies`: another seat's land → `NotYours`; more than the reserve → `TooFew`.
- [x] `a_third_of_the_lands_but_never_under_three`: `land_income` for 1, 8, 9, 11, 12, 14, 17, 42 → 3, 3, 3, 3, 4, 4, 5, 14.
- [x] `a_whole_region_pays_its_value`: seat 0 holds lands 0–3 → income 5; land 2 goes to seat 1 → income 3.

## Task 4: trading sets (`trade.rs`, `trade_tests.rs`)

```rust
pub struct Traded { pub armies: u16, pub bonus_land: Option<Land> }
impl Table {
    pub fn must_trade(&self, seat: Seat) -> bool;                                         // R14, R22
    pub fn trade(&mut self, seat: Seat, picks: [usize; 3]) -> Result<Traded, Illegal>;    // R15, R16
    pub(crate) fn draw(&mut self, rng: &mut StdRng) -> Option<Card>;
}
```

A trade is legal before the first army of the turn is placed, or while `trading_down`; else `NotNow`.

- [x] `a_set_pays_by_how_many_were_traded_before`: `sets_traded` 2 → 8 armies into the reserve, `sets_traded` 3,
      the three cards in `traded`.
- [x] `not_a_set_is_refused`: `NotASet`, hand unchanged.
- [x] `a_card_of_your_own_land_adds_two_there_once_a_turn`: card of own land 1 → 2 more armies on land 1,
      `bonus_land Some(1)`; a second set in the same turn with another own land's card → `bonus_land None`.
- [x] `two_matching_cards_pay_the_first_picked` (mine; the rulebook is silent).
- [x] `five_cards_must_trade`: 5 cards → `must_trade`; 4 → not. Placing with `must_trade` → `MustTrade`.
- [x] `an_empty_deck_is_refilled_from_the_traded_sets` (mine): empty deck, 3 cards in `traded` → `draw` is
      `Some`, `traded` empty, 2 left in the deck; both empty → `None`.

## Task 5: battle (`battle.rs`, `battle_tests.rs`)

```rust
pub fn losses(attack: &[u8], defend: &[u8]) -> (u8, u8);    // (the attacker loses, the defender loses), R19
pub struct Battle { pub attack: Vec<u8>, pub defend: Vec<u8>, pub lost: (u8, u8), pub captured: bool, pub eliminated: Option<Seat> }
impl Table {
    pub fn attack_dice(&self, from: Land) -> u8;      // 0–3: armies − 1, at most 3 (R18)
    pub fn defend_dice(&self, to: Land) -> u8;        // 1–2 (R18)
    pub fn can_attack(&self, seat: Seat, from: Land, to: Land) -> Result<(), Illegal>;    // R17
    pub fn attack(&mut self, seat: Seat, from: Land, to: Land, dice: u8, rng: &mut StdRng) -> Result<Battle, Illegal>;
    pub fn attack_with(&mut self, seat: Seat, from: Land, to: Land, attack: &[u8], defend: &[u8]) -> Result<Battle, Illegal>;
    pub fn occupy(&mut self, armies: u16) -> Result<(), Illegal>;                          // R20
}
```

`attack` rolls `dice` for the attacker and `defend_dice(to)` for the defender (mine: always the most allowed),
then calls `attack_with`.

- [x] `highest_first_and_ties_go_to_the_defender`: `losses` of `[6,3,2]` v `[5,3]` → (1, 1) · `[5]` v `[5]` → (1, 0) ·
      `[1,6,4]` v `[2,3]` → (0, 2) · `[2,1,1]` v `[6,5]` → (2, 0) · `[6]` v `[5,1]` → (0, 1) · `[4,4,4]` v `[4]` → (1, 0).
- [x] `dice_allowed_by_the_armies_there`: attacking land with 1, 2, 3, 4, 9 armies → 0, 1, 2, 3, 3 dice;
      defending land with 1, 2, 7 → 1, 2, 2. More dice than allowed → `TooMany`; a land with 1 army attacking → `TooFew`.
- [x] `attack_needs_a_link_and_an_enemy`: lands 0 and 3 → `NotLinked`; from a land of another seat → `NotYours`;
      against the attacker's own land → `OwnLand`.
- [x] `new_armies_are_placed_before_the_first_attack` (R9): armies left in the reserve → `NotNow`.
- [x] `the_last_army_falls_and_the_attacker_moves_in`: 4 armies against 1, dice `[6,5,4]` v `[1]` → `captured`,
      the land is the attacker's, `occupying` with `min 3`; `occupy(2)` → `TooFew`; `occupy(4)` → `TooMany`;
      `occupy(3)` → 1 left behind, 3 moved in. Before that, `attack`, `fortify` and `end_turn` → `MustOccupy`.
- [x] `taking_the_last_land_wins_the_cards`: the beaten seat's 4 cards join the attacker's 2 → `eliminated`
      names the seat, `trading_down`, `must_trade` until 4 or fewer are left; 3 cards joining 1 → no forced
      trade and `trade` → `NotNow`.

## Task 6: fortify, end of turn, winner (`turn.rs`, `turn_tests.rs`)

```rust
impl Table {
    pub fn fortify(&mut self, seat: Seat, from: Land, to: Land, armies: u16) -> Result<(), Illegal>;   // R23
    pub fn end_turn(&mut self, seat: Seat, rng: &mut StdRng) -> Option<Card>;                          // R21
    pub fn alive(&self, seat: Seat) -> bool;
    pub fn next_seat(&self, after: Seat) -> Seat;
    pub fn winner(&self) -> Option<Seat>;                                                              // R24, R29
}
```

- [x] `fortify_moves_once_between_two_linked_lands_of_your_own`: 3 of 4 armies from land 0 to 1 → 1 left;
      all 4 → `TooMany`; land 0 to 3 → `NotLinked`; to another seat's land → `NotYours`; a second move → `NotNow`;
      an attack after the move → `NotNow` (R9: fortifying is the last step).
- [x] `one_card_for_a_turn_with_a_capture`: two captures in a turn → one card; none → `None`.
- [x] `a_sixth_card_at_the_end_waits_for_the_next_turn`: 5 cards and a capture → 6, `trading_down` false;
      after `begin_turn`, `must_trade`.
- [x] `turn_order_skips_who_is_out`: seat 1 holds no land → `next_seat(0) == 2`; the neutral seat is never next.
- [x] `the_last_one_standing_wins`: two seats hold land → `None`; one holds every land → `Some`.

## Task 7: two players (`neutral.rs`, `neutral_tests.rs`)

`Table::new` with 2 players seats a third, neutral army (R25), deals the lands in turn from the shuffled land
cards with one army each (R26) and leaves the wild cards in the deck (R27).

```rust
impl Table { pub fn place_neutral(&mut self, by: Seat, land: Land) -> Result<(), Illegal>; }   // R27
```

- [x] `two_players_get_a_neutral_third_army`: `neutral == Some(2)`; small world → 2 lands each with 1 army,
      every reserve 38, `all_claimed()`, all hands empty.
- [x] `a_setup_turn_adds_one_to_a_neutral_land`: on a neutral land → +1 there, −1 in the neutral reserve; on
      another land → `NotYours`.
- [x] `the_neutral_army_only_defends`: an attack on a neutral land rolls its defence dice (R28); `next_seat`
      never returns it; `begin_turn` is never called for it.
- [x] `beating_the_opponent_wins_with_neutral_lands_left` (R29).

## Success

`cargo test -p mediagram-game feldzug::` green, clippy clean, every public item documented with its R-number,
no file over 200 lines.
