//! Aktion cards: the top card is turned over, done and put under the deck. A
//! card that needs someone asks the player who; spins on a card are drawn at
//! once (the live game shows them on the spinner). Retired players still pay
//! and are paid, as in the original.

use super::cards::{Effect, Part, Who, CARDS};
use super::rules::red;
use super::turn::{Game, Opt, Question, Step};

impl Game {
    pub(super) fn action(&mut self, p: usize) {
        let t = &mut self.table;
        let Some(c) = t.actions.pop_front() else { return };
        t.actions.push_back(c);
        let card = &CARDS.actions[c];
        t.say(p, format!("Aktion: {}", card.title));
        self.act(p, card.effect, None);
    }

    /// Does `e`; `to` is the other player a card needs, asked for first.
    fn act(&mut self, p: usize, e: Effect, to: Option<usize>) {
        let n = self.table.seats.len();
        let needs = matches!(e, Effect::Do(Part::Money(_, Who::One)) | Effect::Spin { who: Who::One, .. } | Effect::Duel(_));
        if (needs && to.is_none()) || matches!(e, Effect::Choice(..)) {
            let o: Vec<Opt> = if needs { (0..n).filter(|&q| q != p).map(Opt::Player).collect() } else { vec![Opt::A, Opt::B] };
            if !o.is_empty() {
                self.card = Some(e);
                self.then(Step::Ask(if needs { Question::Player } else { Question::Choice }, o));
            }
            return;
        }
        match e {
            Effect::Do(part) => self.part(p, part, to),
            Effect::Spin { per, .. } => {
                let k = per * i64::from(self.spin_for(p));
                match to {
                    Some(q) => self.table.pay_to(q, Some(p), k),
                    None => self.table.bank(p, k),
                }
            }
            Effect::Colour { red: r, black: b } => {
                let k = self.spin_for(p);
                self.table.bank(p, if red(k) { r } else { b });
            }
            Effect::AllSpin { prize, who } => {
                let w = self.contest((0..n).collect());
                match who {
                    Who::Each => (0..n).filter(|&q| q != w).for_each(|q| self.table.pay_to(q, Some(w), prize)),
                    _ => self.table.bank(w, prize),
                }
            }
            Effect::Duel(prize) => {
                let w = self.contest([Some(p), to].into_iter().flatten().collect());
                self.table.bank(w, prize);
            }
            Effect::Choice(..) => {}
        }
    }

    fn part(&mut self, p: usize, part: Part, to: Option<usize>) {
        let t = &mut self.table;
        let n = t.seats.len();
        match part {
            Part::Money(a, Who::Bank) => t.bank(p, a),
            Part::Money(a, Who::One) => to.into_iter().for_each(|q| t.transfer(p, q, a)),
            Part::Money(a, Who::Each) => (0..n).filter(|&q| q != p).for_each(|q| t.transfer(p, q, a)),
            Part::PerPeg(a) => t.bank(p, a * t.seats[p].pegs()),
            Part::Peg => t.seats[p].friends += 1,
        }
    }

    /// Everyone in `players` spins and the highest number wins. A tie: only the
    /// tied players spin again, until one is highest (user, 2026-11-22).
    fn contest(&mut self, mut players: Vec<usize>) -> usize {
        loop {
            let spun: Vec<(usize, u8)> = players.iter().map(|&q| (q, self.spin_for(q))).collect();
            let best = spun.iter().map(|s| s.1).max().unwrap_or(0);
            players = spun.into_iter().filter(|s| s.1 == best).map(|s| s.0).collect();
            if players.len() <= 1 {
                return players.first().copied().unwrap_or(self.turn);
            }
        }
    }

    pub(super) fn card_answer(&mut self, p: usize, o: Opt) {
        let Some(e) = self.card.take() else { return };
        match (e, o) {
            (_, Opt::Player(q)) => self.act(p, e, Some(q)),
            (Effect::Choice(a, _), Opt::A) => self.act(p, Effect::Do(a), None),
            (Effect::Choice(_, b), Opt::B) => self.act(p, Effect::Do(b), None),
            _ => {}
        }
    }
}
