//! The end of a turn: the one fortify move (R23), the card for a capture (R21), whose turn is next, and the
//! winner (R24, R29).

use rand::rngs::StdRng;

use super::cards::Card;
use super::table::Table;
use super::{Illegal, Land, Seat};

impl Table {
    /// Moves `armies` from one territory of the seat's own to a linked one of its own, leaving at least one;
    /// once a turn, after the armies are placed, and it ends the attacks (R9, R23).
    pub fn fortify(&mut self, seat: Seat, from: Land, to: Land, armies: u16) -> Result<(), Illegal> {
        let (f, t) = (self.check_land(from)?, self.check_land(to)?);
        if self.occupying.is_some() {
            return Err(Illegal::MustOccupy);
        }
        if self.must_trade(seat) {
            return Err(Illegal::MustTrade);
        }
        if self.fortified || self.reserve[usize::from(seat)] > 0 {
            return Err(Illegal::NotNow);
        }
        if self.owner[f] != Some(seat) {
            return Err(Illegal::NotYours);
        }
        if !self.world.linked(from, to) {
            return Err(Illegal::NotLinked);
        }
        if self.owner[t] != Some(seat) {
            return Err(Illegal::NotYours);
        }
        if armies == 0 {
            return Err(Illegal::TooFew);
        }
        if armies >= self.armies[f] {
            return Err(Illegal::TooMany);
        }
        self.armies[f] -= armies;
        self.armies[t] += armies;
        self.fortified = true;
        Ok(())
    }

    /// Ends the seat's turn once every army is placed and every forced set traded (R9, R12, R14, R22): with a
    /// capture this turn it draws one card, and only one (R21). A sixth card drawn here waits for the next turn.
    pub fn end_turn(&mut self, seat: Seat, rng: &mut StdRng) -> Result<Option<Card>, Illegal> {
        if self.occupying.is_some() {
            return Err(Illegal::MustOccupy);
        }
        if self.must_trade(seat) {
            return Err(Illegal::MustTrade);
        }
        if self.reserve[usize::from(seat)] > 0 {
            return Err(Illegal::NotNow);
        }
        if !std::mem::take(&mut self.captured) {
            return Ok(None);
        }
        let card = self.draw(rng);
        self.hands[usize::from(seat)].extend(card);
        Ok(card)
    }

    /// The seat still holds a territory.
    pub fn alive(&self, seat: Seat) -> bool {
        self.lands_of(seat) > 0
    }

    /// Who plays after `after`: the next seat round the table that is still in, never the neutral army (R28).
    pub fn next_seat(&self, after: Seat) -> Seat {
        let seats = self.reserve.len();
        (1..=seats)
            .map(|step| ((usize::from(after) + step) % seats) as Seat)
            .find(|&s| Some(s) != self.neutral && self.alive(s))
            .unwrap_or(after)
    }

    /// The last player still in; the neutral army need not be beaten (R24, R29).
    pub fn winner(&self) -> Option<Seat> {
        let mut alive = (0..self.reserve.len() as Seat).filter(|&s| Some(s) != self.neutral && self.alive(s));
        match (alive.next(), alive.next()) {
            (Some(last), None) => Some(last),
            _ => None,
        }
    }
}
