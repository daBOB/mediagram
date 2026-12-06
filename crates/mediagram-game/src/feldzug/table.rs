//! The table: who holds which territory with how many armies, the armies still to place, the cards.
//! Setup (R6–R8) and new armies (R10–R12). The rules check a move; whose turn it is, the live game knows.

use std::sync::Arc;

use rand::rngs::StdRng;
use rand::seq::SliceRandom;

use super::cards::{deck, Card};
use super::numbers::Rules;
use super::world::World;
use super::{Illegal, Land, Seat};

/// A captured territory waiting for the armies that move in (R20).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Occupy {
    /// The territory the attack came from; one army stays there.
    pub from: Land,
    /// The captured territory.
    pub to: Land,
    /// The dice of the last roll: at least this many move in.
    pub min: u16,
}

#[derive(Debug, Clone)]
/// Everything on the table during a game; the rules check every change.
pub struct Table {
    /// The map played on.
    pub world: Arc<World>,
    /// The rulebook's numbers.
    pub rules: Rules,
    /// Per territory, who holds it; `None` only before it is claimed.
    pub owner: Vec<Option<Seat>>,
    /// Per territory, its armies; at least 1 once claimed (R20).
    pub armies: Vec<u16>,
    /// Per seat, armies not yet placed.
    pub reserve: Vec<u16>,
    /// Per seat, the cards in hand; only its own phone may show them.
    pub hands: Vec<Vec<Card>>,
    /// The draw pile; the top card is the last.
    pub deck: Vec<Card>,
    /// Cards of the sets traded so far.
    pub traded: Vec<Card>,
    /// Sets traded by anyone so far: the next set's value (R15).
    pub sets_traded: u16,
    /// The neutral army's seat in a two-player game (R25).
    pub neutral: Option<Seat>,
    // What happened this turn; `begin_turn` clears it.
    /// A territory was captured: one card at the end of the turn (R21).
    pub captured: bool,
    /// The 2 extra armies of a traded territory card were paid (R16).
    pub land_bonus_used: bool,
    /// Cards won from a beaten player must be traded at once (R22).
    pub trading_down: bool,
    /// A captured territory still waiting for its armies (R20).
    pub occupying: Option<Occupy>,
    /// The one fortify move was made (R23).
    pub fortified: bool,
    /// An army was placed: from then on sets wait for the next turn (R14).
    pub placed: bool,
}

/// New armies for holding `lands` territories: a third, fraction dropped, never fewer than the minimum (R10).
pub fn land_income(rules: &Rules, lands: usize) -> u16 {
    (lands as u16 / rules.lands_per_army).max(rules.min_income)
}

impl Table {
    /// A table for `players` (2–6) with every reserve at its starting armies (R6, R25) and the deck shuffled
    /// (R8). With 3–6 nothing is claimed yet (R7); with 2 a neutral army is seated last and the territories are
    /// dealt (R26).
    pub fn new(world: Arc<World>, players: usize, rules: Rules, rng: &mut StdRng) -> Table {
        assert!((2..=6).contains(&players), "Feldzug is played by 2 to 6, not {players}");
        let lands = world.lands.len();
        let mut cards = deck(&world);
        cards.shuffle(rng);
        let start = rules.start_armies[players - 2];
        let two = players == 2;
        let seats = if two { 3 } else { players };
        let mut table = Table {
            world,
            rules,
            owner: vec![None; lands],
            armies: vec![0; lands],
            reserve: vec![start; seats],
            hands: vec![Vec::new(); seats],
            deck: cards,
            traded: Vec::new(),
            sets_traded: 0,
            neutral: two.then_some(2),
            captured: false,
            land_bonus_used: false,
            trading_down: false,
            occupying: None,
            fortified: false,
            placed: false,
        };
        if two {
            table.deal_lands(rng);
        }
        table
    }

    pub(crate) fn check_land(&self, land: Land) -> Result<usize, Illegal> {
        let i = usize::from(land);
        if i < self.owner.len() { Ok(i) } else { Err(Illegal::NoSuchLand) }
    }

    /// One army from the reserve onto a territory nobody holds yet (R7).
    pub fn claim(&mut self, seat: Seat, land: Land) -> Result<(), Illegal> {
        let i = self.check_land(land)?;
        if self.owner[i].is_some() {
            return Err(Illegal::Taken);
        }
        if self.reserve[usize::from(seat)] == 0 {
            return Err(Illegal::TooFew);
        }
        self.reserve[usize::from(seat)] -= 1;
        self.owner[i] = Some(seat);
        self.armies[i] = 1;
        Ok(())
    }

    /// Every territory has an owner, so setup turns go on to placing (R7).
    pub fn all_claimed(&self) -> bool {
        self.owner.iter().all(Option::is_some)
    }

    /// `count` armies from the reserve onto a territory of the seat's own, as many as it likes (R7, R12), once
    /// any set that must be traded is traded (R14, R22).
    pub fn place(&mut self, seat: Seat, land: Land, count: u16) -> Result<(), Illegal> {
        let i = self.check_land(land)?;
        if self.owner[i] != Some(seat) {
            return Err(Illegal::NotYours);
        }
        if self.must_trade(seat) {
            return Err(Illegal::MustTrade);
        }
        if count > self.reserve[usize::from(seat)] {
            return Err(Illegal::TooFew);
        }
        self.reserve[usize::from(seat)] -= count;
        self.armies[i] += count;
        self.placed = true;
        Ok(())
    }

    /// How many territories the seat holds.
    pub fn lands_of(&self, seat: Seat) -> usize {
        self.owner.iter().filter(|&&o| o == Some(seat)).count()
    }

    /// The seat holds every territory of `region` (R11).
    pub fn holds(&self, seat: Seat, region: u8) -> bool {
        self.world.lands_in(region).all(|l| self.owner[usize::from(l)] == Some(seat))
    }

    /// New armies at the start of the seat's turn: for its territories (R10) and its whole regions (R11).
    pub fn income(&self, seat: Seat) -> u16 {
        let regions = (0..self.world.regions.len())
            .filter(|&r| self.holds(seat, r as u8))
            .map(|r| u16::from(self.world.regions[r].bonus))
            .sum::<u16>();
        land_income(&self.rules, self.lands_of(seat)) + regions
    }

    /// The seat's turn begins: its new armies go into the reserve (R10–R11), and last turn's marks are cleared.
    /// A captured territory left without armies gets the least that may move in (R20), never 0.
    pub fn begin_turn(&mut self, seat: Seat) {
        if let Some(o) = self.occupying {
            // always legal: a capturing roll costs the attacker nothing, so `min` armies plus one are there
            let _ = self.occupy(o.min);
        }
        self.reserve[usize::from(seat)] += self.income(seat);
        self.captured = false;
        self.land_bonus_used = false;
        self.trading_down = false;
        self.fortified = false;
        self.placed = false;
    }
}
