//! The Hot Seat: every player sits once. The seat gets a category drawn by lot, the others bet a part of their
//! points on how many questions the seat will answer right, then the seat answers as many as its time allows.
//! Only when the time is up does anybody learn which answers were right, and after that who had bet what.
//! No power plays here.

use std::collections::BTreeMap;

use rand::rngs::StdRng;
use rand::seq::SliceRandom;

use crate::game::ActionError;
use crate::kopfnuss_supply::QuestionSupply;
use crate::protocol::{GameSpeed, PlayerId, ServerTime};
use crate::quiz_config::Question;
use crate::room_seats::Player;

#[derive(Debug, Clone)]
pub struct HotSeatConfig {
    /// How long the others have to bet.
    pub bet_ms: ServerTime,
    /// The seat's time, from its first question.
    pub run_ms: ServerTime,
    /// Before the first question opens, and before a bettor's second tap counts.
    pub lead_ms: ServerTime,
    /// From an answer to the next question: short after a right one, a moment's penalty after a wrong one.
    pub right_gap_ms: ServerTime,
    pub wrong_gap_ms: ServerTime,
    /// How long the answers stand on the TV, then the bets.
    pub resolve_ms: ServerTime,
    pub payout_ms: ServerTime,
    /// What the seat earns for each right answer.
    pub per_right: i32,
    /// The stakes on offer besides "everything".
    pub stakes: [i32; 3],
    /// A tap this much before its buttons open still counts.
    pub early_ms: ServerTime,
}

impl Default for HotSeatConfig {
    fn default() -> Self {
        Self {
            bet_ms: 20_000.0,
            run_ms: 30_000.0,
            lead_ms: 1500.0,
            right_gap_ms: 400.0,
            wrong_gap_ms: 1500.0,
            resolve_ms: 8000.0,
            payout_ms: 7000.0,
            per_right: 200,
            stakes: [100, 250, 500],
            early_ms: 150.0,
        }
    }
}

impl HotSeatConfig {
    /// At the lobby's tempo: the betting and the seat's time.
    pub fn at(mut self, speed: GameSpeed) -> Self {
        self.bet_ms = speed.stretch(self.bet_ms);
        self.run_ms = speed.stretch(self.run_ms);
        self
    }
}

/// The four bets on the number of right answers, lowest first; the last has no upper end.
pub(crate) const RANGES: [(u8, u8); 4] = [(0, 2), (3, 4), (5, 6), (7, u8::MAX)];

pub(crate) fn range_name(range: u8) -> String {
    match RANGES.get(usize::from(range)) {
        Some(&(from, u8::MAX)) => format!("{from} oder mehr"),
        Some(&(from, to)) => format!("{from} bis {to}"),
        None => String::new(),
    }
}

/// One bettor's sheet: first the range, then the stake.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Bet {
    pub range: Option<u8>,
    pub stake: Option<i32>,
    /// The stakes this player can pay; empty for a player without points, who sits the bet out.
    pub offers: Vec<i32>,
    /// From when the buttons now on the phone count.
    pub step_at: ServerTime,
}

impl Bet {
    pub(crate) fn done(&self) -> bool {
        self.offers.is_empty() || self.stake.is_some()
    }

    pub(crate) fn won(&self, right: u8) -> Option<bool> {
        let (from, to) = RANGES[usize::from(self.range?)];
        self.stake.map(|_| (from..=to).contains(&right))
    }
}

/// A question put to the seat, with its answers in the order the phone shows them.
#[derive(Debug, Clone)]
pub(crate) struct Asked {
    pub question: Question,
    pub options: Vec<String>,
    pub choice: Option<u8>,
}

impl Asked {
    pub(crate) fn right(&self) -> bool {
        self.choice.is_some_and(|c| self.options[usize::from(c)] == self.question.correct)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Moment {
    Bets { closes_at: ServerTime },
    /// The question on the seat's phone counts from `opens_at`.
    Run { opens_at: ServerTime, closes_at: ServerTime },
    Resolve { ends_at: ServerTime },
    Payout { ends_at: ServerTime },
    Done,
}

pub(crate) struct HotSeat {
    pub cfg: HotSeatConfig,
    /// Who sits when: the last place first, the leader last.
    pub order: Vec<PlayerId>,
    pub at: usize,
    /// One category a seat, in sitting order.
    pub categories: Vec<String>,
    pub moment: Moment,
    pub bets: BTreeMap<PlayerId, Bet>,
    pub asked: Vec<Asked>,
    /// What the round has brought or cost each player so far.
    pub gained: BTreeMap<PlayerId, i32>,
}

impl HotSeat {
    /// `categories` holds one for every player at the table, or the round has nothing to ask.
    pub(crate) fn new(cfg: HotSeatConfig, players: &[Player], categories: Vec<String>, now: ServerTime) -> Self {
        let mut seats: Vec<&Player> = players.iter().filter(|p| p.connected()).collect();
        seats.sort_by_key(|p| p.score); // stable: equal points sit in the order they joined
        let order = seats.into_iter().map(|p| p.id).collect();
        let mut hot = Self { cfg, order, at: 0, categories, moment: Moment::Done, bets: BTreeMap::new(), asked: Vec::new(), gained: BTreeMap::new() };
        hot.open_bets(players, now);
        hot
    }

    pub(crate) fn seat(&self) -> Option<PlayerId> {
        self.order.get(self.at).copied()
    }

    pub(crate) fn category(&self) -> &str {
        self.categories.get(self.at).map_or("", String::as_str)
    }

    pub(crate) fn right(&self) -> u8 {
        self.asked.iter().filter(|a| a.right()).count() as u8
    }

    /// What a player with `points` may stake: the fixed stakes they can pay, and everything they have.
    pub(crate) fn offers(&self, points: i32) -> Vec<i32> {
        let mut offers: Vec<i32> = self.cfg.stakes.iter().copied().filter(|&s| s < points).collect();
        if points > 0 {
            offers.push(points);
        }
        offers
    }

    /// The next seat's betting; a seat whose player has left, or without a category, is passed over.
    fn open_bets(&mut self, players: &[Player], now: ServerTime) {
        let here = |id: PlayerId| players.iter().any(|p| p.id == id && p.connected());
        while self.seat().is_some_and(|s| !here(s)) {
            self.at += 1;
        }
        let Some(seat) = self.seat().filter(|_| self.at < self.categories.len()) else {
            self.moment = Moment::Done;
            return;
        };
        self.asked.clear();
        self.bets = players
            .iter()
            .filter(|p| p.connected() && p.id != seat)
            .map(|p| (p.id, Bet { offers: self.offers(p.score), step_at: now, ..Bet::default() }))
            .collect();
        self.moment = Moment::Bets { closes_at: now + self.cfg.bet_ms };
    }
}

#[path = "kopfnuss_hot_seat_run.rs"]
mod run;

#[cfg(test)]
#[path = "kopfnuss_hot_seat_tests.rs"]
mod tests;
