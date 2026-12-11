//! The Hot Seat's place in the show: how Kopfnuss opens the round, hands it taps and time, and what the
//! standings card says after it.

use crate::game::ActionError;
use crate::kopfnuss::{KopfnussGame, Stage};
use crate::kopfnuss_hot_seat::{HotSeat, Moment};
use crate::protocol::{PlayerId, ServerTime, ShowRow};
use crate::room_seats::Player;

/// A seat's category has to hold at least this many questions, or a good run would empty it.
const QUESTIONS_A_SEAT: usize = 10;

impl KopfnussGame {
    /// Opens the round with one category a seat. The bets are placed on the points as they stand, so earlier
    /// questions can no longer be corrected. Without a single category left the round falls out.
    pub(crate) fn enter_hot_seat(&mut self, players: &mut [Player], now: ServerTime) {
        let seats = players.iter().filter(|p| p.connected()).count();
        let offered = self.supply.offer(&mut self.rng, seats, QUESTIONS_A_SEAT);
        if offered.is_empty() {
            self.skip_reason = "Heute Abend sind die Fragen aus.".into();
            self.stage = Stage::Skipped { ends_at: now + self.cfg.skipped_ms };
            return;
        }
        self.booked.push(crate::points_book::Booked::Close);
        // fewer categories than seats: they go round again, since a category holds more than one seat's worth
        let categories = offered.iter().cycle().take(seats).cloned().collect();
        self.hot_seat = Some(HotSeat::new(self.cfg.hot_seat.clone(), players, categories, now));
        self.stage = Stage::HotSeat;
    }

    /// A number typed on a phone: the stake of a Hot Seat bet, or an estimate on the hill.
    pub(crate) fn typed(&mut self, player: PlayerId, hundredths: u32, now: ServerTime) -> Result<(), ActionError> {
        match self.stage {
            Stage::Hill => self.hill.as_mut().map_or(Err(ActionError::Ignored), |h| h.estimate(player, hundredths, now)),
            Stage::HotSeat => self.hot_seat.as_mut().map_or(Err(ActionError::Ignored), |h| h.stake(player, hundredths, now)),
            _ => Err(ActionError::Ignored),
        }
    }

    pub(crate) fn hot_seat_tap(&mut self, player: PlayerId, index: u8, now: ServerTime) -> Result<(), ActionError> {
        let hot = self.hot_seat.as_mut().ok_or(ActionError::Ignored)?;
        hot.tap(player, index, now, &mut self.supply, &mut self.rng)
    }

    /// The round's clock. After the last seat the standings say what the round brought or cost everyone.
    pub(crate) fn hot_seat_tick(&mut self, players: &mut [Player], now: ServerTime) {
        let Some(hot) = self.hot_seat.as_mut() else { return self.next_step(players, now) };
        hot.tick(players, now, &mut self.supply, &mut self.rng);
        if hot.moment != Moment::Done {
            return;
        }
        let mut rows: Vec<ShowRow> = players
            .iter()
            .filter(|p| p.connected() || hot.gained.contains_key(&p.id))
            .map(|p| ShowRow { player: p.id, place: None, gained: hot.gained.get(&p.id).copied().unwrap_or(0), total: p.score })
            .collect();
        rows.sort_by_key(|r| std::cmp::Reverse(r.total));
        self.rows = rows;
        self.hot_seat = None;
        self.stage = Stage::Standings { ends_at: now + self.cfg.standings_ms };
    }
}

#[cfg(test)]
#[path = "kopfnuss_hot_seat_show_tests.rs"]
mod tests;
