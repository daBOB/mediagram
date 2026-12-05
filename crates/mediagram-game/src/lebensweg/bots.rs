//! Simulation players. The ways at the forks are a coin toss, and each seat
//! invests or buys houses by a coin toss at the start, so the simulator can
//! compare the win share of every way and habit; everything else is played
//! sensibly.

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use super::cards::{Effect, Part, Who, CARDS};
use super::turn::{Ask, Game, Opt, Question};

pub struct Bot {
    pub invest: bool,
    pub house: bool,
    rng: StdRng,
}

impl Bot {
    pub fn new(seed: u64) -> Self {
        let mut rng = StdRng::seed_from_u64(seed);
        Self { invest: rng.random(), house: rng.random(), rng }
    }

    pub fn answer(&mut self, g: &Game, ask: &Ask) -> usize {
        let (t, p) = (&g.table, ask.player);
        let s = &t.seats[p];
        let at = |o: Opt| ask.options.iter().position(|&x| x == o);
        let best = |score: &dyn Fn(Opt) -> i64| (0..ask.options.len()).max_by_key(|&i| score(ask.options[i])).unwrap_or(0);
        let career = |c: Option<usize>| c.map_or(0, |c| CARDS.careers[c].salary * 2 + CARDS.careers[c].bonus);
        match ask.question {
            Question::Turn => 0,
            Question::Path | Question::Fork | Question::Wedding | Question::Family | Question::RetireEarly => self.rng.random_range(0..2),
            Question::Career => best(&|o| match o {
                Opt::Card(c) => career(Some(c)),
                _ => career(s.career),
            }),
            Question::House => {
                let cheapest = CARDS.houses.iter().map(|h| h.price).min().unwrap_or(0);
                let buy = self.house && s.cash >= t.rules.once(cheapest);
                at(Opt::Buy).filter(|_| buy).or(at(Opt::No)).unwrap_or(0)
            }
            Question::HouseCard => best(&|o| match o {
                Opt::Card(h) => (CARDS.houses[h].red + CARDS.houses[h].black) / 2 - CARDS.houses[h].price,
                _ => 0,
            }),
            Question::Sell => 0,
            // a free number at random (the last option is No)
            Question::Invest if self.invest && ask.options.len() > 1 => self.rng.random_range(0..ask.options.len() - 1),
            Question::Invest => at(Opt::No).unwrap_or(0),
            Question::InvestAgain => 0,
            Question::Player => {
                // take from the richest, give to the poorest
                let gain = match g.card() {
                    Some(Effect::Do(Part::Money(a, Who::One))) => a > 0,
                    _ => true,
                };
                best(&|o| match o {
                    Opt::Player(q) if gain => t.seats[q].cash,
                    Opt::Player(q) => -t.seats[q].cash,
                    _ => 0,
                })
            }
            Question::Choice => {
                let others = t.seats.len() as i64 - 1;
                let value = |part: Part| match part {
                    Part::Money(a, Who::Each) => a * others,
                    Part::Money(a, _) => a,
                    Part::PerPeg(a) => a * s.pegs(),
                    Part::Peg => t.rules.peg_value,
                };
                match g.card() {
                    Some(Effect::Choice(a, b)) => usize::from(value(b) > value(a)),
                    _ => 0,
                }
            }
        }
    }
}
