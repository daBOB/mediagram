//! What landing on a field does (2021 edition): an Aktion card, a peg, a house
//! bought or sold, a new career, an investment. Zahltag pays in `turn.rs`
//! (passing the salary, landing the bonus salary).

use super::board::Kind;
use super::cards::CARDS;
use super::rules::{red, Invest};
use super::turn::{Game, Opt, Question, Step};

impl Game {
    pub(super) fn land(&mut self, p: usize) {
        let t = &mut self.table;
        let s = &mut t.seats[p];
        match t.board.fields[s.field].kind {
            Kind::Action => self.action(p),
            Kind::Friend => s.friends += 1,
            Kind::Pet => s.pets += 1,
            Kind::Baby => s.children += 1,
            Kind::Twins => s.children += 2,
            Kind::House => {
                let mut o = Vec::new();
                if !t.houses.is_empty() {
                    o.push(Opt::Buy);
                }
                if !s.houses.is_empty() {
                    o.push(Opt::Sell);
                }
                if !o.is_empty() {
                    o.push(Opt::No);
                    self.then(Step::Ask(Question::House, o));
                }
            }
            Kind::Career => {
                let Some(c) = t.careers.pop_front() else { return };
                // a card "Nur mit Studium" drawn without a degree: the old career stays
                if CARDS.careers[c].degree && !s.degree {
                    t.careers.push_back(c);
                    t.say(p, format!("Beruf-Feld: {} gezogen, nur mit Studium, der Beruf bleibt", CARDS.careers[c].title));
                } else {
                    t.say(p, format!("Beruf-Feld: {} gezogen", CARDS.careers[c].title));
                    self.then(Step::Ask(Question::Career, vec![Opt::Card(c), Opt::Keep]));
                }
            }
            Kind::Invest => {
                let first = s.invest.is_none();
                let free = t.free_numbers().into_iter().map(Opt::Number);
                let ask = match first {
                    true => (Question::Invest, free.chain([Opt::No]).collect()),
                    false => (Question::InvestAgain, [Opt::Yes].into_iter().chain(free).collect()),
                };
                self.then(Step::Ask(ask.0, ask.1));
            }
            Kind::Payday | Kind::Stop => {}
        }
    }

    pub(super) fn field_answer(&mut self, p: usize, q: Question, o: Opt, shown: &[Opt]) {
        let t = &mut self.table;
        // cards shown but not taken go back under their pile
        let back = shown.iter().filter_map(|&x| match x {
            Opt::Card(c) if x != o => Some(c),
            _ => None,
        });
        match (q, o) {
            (Question::Career, _) => {
                t.careers.extend(back);
                if let Opt::Card(c) = o {
                    let old = t.seats[p].career.replace(c);
                    t.careers.extend(old);
                }
            }
            (Question::House, Opt::Buy) => {
                let cards = t.draw_houses(2);
                self.then(Step::Ask(Question::HouseCard, cards.into_iter().map(Opt::Card).collect()));
            }
            (Question::House, Opt::Sell) => match t.seats[p].houses.clone()[..] {
                [h] => self.sell(p, h),
                ref hs => self.then(Step::Ask(Question::Sell, hs.iter().map(|&h| Opt::Card(h)).collect())),
            },
            (Question::HouseCard, Opt::Card(h)) => {
                t.houses.extend(back);
                t.pay(p, t.rules.once(CARDS.houses[h].price));
                t.seats[p].houses.push(h);
            }
            (Question::Sell, Opt::Card(h)) => self.sell(p, h),
            (Question::Invest, Opt::Number(n)) => {
                t.pay(p, t.rules.once(t.rules.invest_price));
                t.seats[p].invest = Some(Invest { number: n, level: 0 });
            }
            (Question::InvestAgain, Opt::Yes) => self.invest_pays(p),
            (Question::InvestAgain, Opt::Number(n)) => t.seats[p].invest = Some(Invest { number: n, level: 0 }),
            _ => {}
        }
    }

    /// Sells house `h` for its red or black price, by a spin; the card goes under the pile.
    pub(super) fn sell(&mut self, p: usize, h: usize) {
        let n = self.spin_for(p);
        let t = &mut self.table;
        let house = &CARDS.houses[h];
        let price = t.rules.once(if red(n) { house.red } else { house.black });
        t.seats[p].cash += price;
        t.seats[p].houses.retain(|&x| x != h);
        t.houses.push_back(h);
        t.say(p, format!("verkauft {}: +{price}", house.title));
    }

    /// The investment of player `o` goes one level up and pays that level.
    pub(super) fn invest_pays(&mut self, o: usize) {
        let t = &mut self.table;
        let levels = t.rules.invest_ladder();
        let Some(i) = t.seats[o].invest.as_mut() else { return };
        i.level = (i.level + 1).min(levels.len() as u8);
        let paid = levels[usize::from(i.level) - 1];
        t.seats[o].cash += paid;
        t.say(o, format!("Geldanlage zahlt {paid}"));
    }
}
