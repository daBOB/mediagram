//! Lebensweg's table: who has what (cash, loans, career, houses, pegs, the
//! investment) and the money rules of the 2021 edition. The turn itself is
//! `turn.rs`.

use std::collections::VecDeque;

use rand::rngs::StdRng;
use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};

use super::board::{Board, FORKS};
use super::cards::CARDS;
pub use super::numbers::Rules;

/// A Geldanlage card under a spinner number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Invest {
    pub number: u8,
    /// Times it paid since it was put there: the next pay-out is level + 1's.
    pub level: u8,
}

#[derive(Debug, Clone, Default)]
pub struct Seat {
    pub field: usize,
    pub cash: i64,
    pub loans: u32,
    /// Passed the Hochschule's exam: careers "Nur mit Studium" are open.
    pub degree: bool,
    pub career: Option<usize>,
    pub houses: Vec<usize>,
    pub partner: bool,
    pub children: u8,
    pub pets: u8,
    pub friends: u8,
    pub invest: Option<Invest>,
    /// The branch picked at the STOP the car stands on, for its next move.
    pub way: Option<u8>,
    /// The branch taken at each fork (`FORKS`), for the record.
    pub ways: [Option<u8>; FORKS.len()],
    /// Order of arrival at Ruhestand, 0 first.
    pub retired: Option<usize>,
    /// Fields driven, for the simulator's clock.
    pub driven: u32,
}

impl Seat {
    /// Pegs in the car besides the driver.
    pub fn pegs(&self) -> i64 {
        i64::from(self.partner) + i64::from(self.children) + i64::from(self.pets) + i64::from(self.friends)
    }
}

pub struct Table {
    pub rules: Rules,
    pub board: Board,
    pub seats: Vec<Seat>,
    /// Draw piles, top first; cards come back under them.
    pub careers: VecDeque<usize>,
    pub houses: VecDeque<usize>,
    pub actions: VecDeque<usize>,
    pub rng: StdRng,
    /// Spins to use before the spinner's own (tests, replays).
    pub queued: VecDeque<u8>,
    /// What happened, for the TV and the log: (player, text).
    pub news: Vec<(usize, String)>,
    pub arrived: usize,
    /// Spins so far, every kind (for the simulator's clock).
    pub spins: u32,
}

/// The spinner's red numbers (the user's spinner: odd red, even black).
pub fn red(n: u8) -> bool {
    n % 2 == 1
}

impl Table {
    pub fn new(players: usize, rules: Rules, seed: u64) -> Self {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut pile = |n: usize| {
            let mut v: Vec<usize> = (0..n).collect();
            v.shuffle(&mut rng);
            VecDeque::from(v)
        };
        let (careers, houses, actions) = (pile(CARDS.careers.len()), pile(CARDS.houses.len()), pile(CARDS.actions.len()));
        let seat = Seat { cash: rules.once(rules.start_cash), ..Seat::default() };
        Self {
            board: Board::new(rules.more),
            seats: vec![seat; players],
            careers, houses, actions, rng, rules,
            queued: VecDeque::new(),
            news: Vec::new(),
            arrived: 0,
            spins: 0,
        }
    }

    pub fn say(&mut self, p: usize, text: impl Into<String>) {
        self.news.push((p, text.into()));
    }

    /// Pays the bank, borrowing in whole loans when the cash runs out.
    pub fn pay(&mut self, p: usize, amount: i64) {
        let s = &mut self.seats[p];
        s.cash -= amount;
        while s.cash < 0 {
            s.cash += self.rules.loan;
            s.loans += 1;
        }
    }

    /// Pays another player (borrowing if needed), or the bank when `to` is None.
    pub fn pay_to(&mut self, p: usize, to: Option<usize>, amount: i64) {
        if to == Some(p) {
            return;
        }
        self.pay(p, amount);
        if let Some(t) = to {
            self.seats[t].cash += amount;
        }
    }

    /// Between two players: `q` pays `p` when `amount` is positive, `p` pays `q` when negative.
    pub fn transfer(&mut self, p: usize, q: usize, amount: i64) {
        if amount >= 0 {
            self.pay_to(q, Some(p), amount);
        } else {
            self.pay_to(p, Some(q), -amount);
        }
    }

    /// Receives `amount` from the bank, or pays it when negative.
    pub fn bank(&mut self, p: usize, amount: i64) {
        if amount >= 0 {
            self.seats[p].cash += amount;
        } else {
            self.pay(p, -amount);
        }
    }

    /// The spinner's number, 1 to 10 (no pay-outs: `Game::spin_for` pays them).
    pub fn spin(&mut self) -> u8 {
        self.spins += 1;
        self.queued.pop_front().unwrap_or_else(|| self.rng.random_range(1..=10))
    }

    /// Draws `n` career cards from the top. Without a degree, cards "Nur mit
    /// Studium" cannot be taken and go back under the pile; if none of the `n`
    /// can be taken, more are drawn until one can (the booklet's start draw).
    pub fn draw_careers(&mut self, n: usize, degree: bool) -> Vec<usize> {
        let mut got = Vec::new();
        for drawn in 0..self.careers.len() {
            if drawn >= n && !got.is_empty() {
                break;
            }
            let Some(c) = self.careers.pop_front() else { break };
            if degree || !CARDS.careers[c].degree {
                got.push(c);
            } else {
                self.careers.push_back(c);
            }
        }
        got
    }

    pub fn draw_houses(&mut self, n: usize) -> Vec<usize> {
        (0..n).map_while(|_| self.houses.pop_front()).collect()
    }

    /// Spinner numbers no investment stands on.
    pub fn free_numbers(&self) -> Vec<u8> {
        (1..=10).filter(|&n| self.seats.iter().all(|s| s.invest.is_none_or(|i| i.number != n))).collect()
    }

    /// The final count once everyone retired, else the cash so far.
    pub fn worth(&self, p: usize) -> i64 {
        self.seats[p].cash
    }
}
