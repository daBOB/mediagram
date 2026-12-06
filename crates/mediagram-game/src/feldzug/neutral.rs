//! The two-player game: a third, neutral army takes a third of the map and only defends (R25–R29).

use rand::rngs::StdRng;
use rand::seq::SliceRandom;

use super::table::Table;
use super::{Illegal, Land, Seat};

impl Table {
    /// Deals the territories in turn to the two players and the neutral army, one army on each, as if from the
    /// shuffled territory cards without the wild cards (R26). The deck itself keeps every card (R27).
    pub(crate) fn deal_lands(&mut self, rng: &mut StdRng) {
        let mut lands: Vec<usize> = (0..self.owner.len()).collect();
        lands.shuffle(rng);
        let seats = self.reserve.len();
        for (i, land) in lands.into_iter().enumerate() {
            let seat = i % seats;
            self.owner[land] = Some(seat as Seat);
            self.armies[land] = 1;
            self.reserve[seat] -= 1;
        }
    }

    /// In a setup turn, the player `by` adds one neutral army to a neutral territory (R27).
    pub fn place_neutral(&mut self, by: Seat, land: Land) -> Result<(), Illegal> {
        let i = self.check_land(land)?;
        let Some(neutral) = self.neutral else { return Err(Illegal::NotNow) };
        if by == neutral || self.owner[i] != Some(neutral) {
            return Err(Illegal::NotYours);
        }
        let reserve = &mut self.reserve[usize::from(neutral)];
        if *reserve == 0 {
            return Err(Illegal::TooFew);
        }
        *reserve -= 1;
        self.armies[i] += 1;
        Ok(())
    }
}
