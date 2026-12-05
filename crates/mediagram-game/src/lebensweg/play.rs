//! Plays one whole game with a bot in every seat and records what the
//! simulator compares: each seat's ways and habits, its final worth, and how
//! long the game would take at the table.

use super::board::FORKS;
use super::bots::Bot;
use super::rules::Rules;
use super::turn::{Game, Question};

/// Seconds at the TV: a tap, the wheel, the car's walk per field, the field's
/// news; a decision on a phone. Assumed until a test night measures them.
pub const TAP: f64 = 1.5;
pub const WHEEL: f64 = 2.5;
pub const PER_FIELD: f64 = 0.4;
pub const NEWS: f64 = 3.0;
pub const DECIDE: f64 = 6.0;

#[derive(Debug, Clone, Default)]
pub struct Record {
    pub worth: Vec<i64>,
    pub winner: usize,
    /// Per seat, the branch taken at each fork (`FORKS`).
    pub ways: Vec<[Option<u8>; FORKS.len()]>,
    /// The career each seat retired with.
    pub career: Vec<Option<usize>>,
    pub invest: Vec<bool>,
    pub house: Vec<bool>,
    /// Turn spins (moves, the exam, Lebensmitte), and every spin.
    pub turns: u32,
    pub spins: u32,
    pub seconds: f64,
    /// Seats that took a loan they still had to pay back at the end.
    pub loans: usize,
}

pub fn play(seed: u64, players: usize, rules: Rules) -> Record {
    let mut g = Game::new(players, rules, seed);
    let mut bots: Vec<Bot> = (0..players as u64).map(|i| Bot::new(seed.wrapping_mul(31).wrapping_add(i))).collect();
    let mut r = Record { invest: bots.iter().map(|b| b.invest).collect(), house: bots.iter().map(|b| b.house).collect(), ..Record::default() };
    let mut loaned = vec![false; players];
    while let Some(ask) = g.ask().cloned() {
        let p = ask.player;
        let choice = bots[p].answer(&g, &ask);
        let (driven, spins) = (g.table.seats[p].driven, g.table.spins);
        g.answer(choice);
        r.seconds += match ask.question {
            Question::Turn => TAP + NEWS,
            _ => DECIDE,
        };
        r.turns += u32::from(ask.question == Question::Turn);
        r.seconds += f64::from(g.table.spins - spins) * WHEEL + f64::from(g.table.seats[p].driven - driven) * PER_FIELD;
        for (l, s) in loaned.iter_mut().zip(&g.table.seats) {
            *l |= s.loans > 0;
        }
        assert!(r.turns < 20_000, "seed {seed}: the game does not end");
    }
    r.spins = g.table.spins;
    r.ways = g.table.seats.iter().map(|s| s.ways).collect();
    r.career = g.table.seats.iter().map(|s| s.career).collect();
    r.worth = (0..players).map(|p| g.table.worth(p)).collect();
    r.winner = (0..players).max_by_key(|&p| (r.worth[p], std::cmp::Reverse(p))).unwrap_or(0);
    r.loans = loaned.iter().filter(|&&l| l).count();
    r
}
