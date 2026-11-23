//! The STOPs, the first choice at Start, and the end: the bonus by order of
//! arrival at Ruhestand and the final count once everyone retired (2021 edition).

use super::board::Stop;
use super::turn::{Game, Opt, Question, Step};

impl Game {
    pub(super) fn stop(&mut self, p: usize) {
        let f = &self.table.board.fields[self.table.seats[p].field];
        let (name, stop) = (f.name, f.stop);
        self.table.say(p, name);
        match stop {
            // spin at once: to pass the exam, or for the way at Lebensmitte
            Some(Stop::Exam | Stop::Midlife) => self.then(Step::Turn),
            Some(q @ (Stop::Wedding | Stop::Family | Stop::RetireEarly)) => {
                let question = match q {
                    Stop::Wedding => Question::Wedding,
                    Stop::Family => Question::Family,
                    _ => Question::RetireEarly,
                };
                // Ja or Nein, then spin again
                self.then(Step::Turn);
                self.then(Step::Ask(question, vec![Opt::Yes, Opt::No]));
            }
            _ => {}
        }
    }

    /// Ja takes branch 0 (and at Hochzeit? and Nachwuchs? a peg for the family price), Nein branch 1.
    pub(super) fn decided(&mut self, p: usize, q: Question, o: Opt) {
        let t = &mut self.table;
        let yes = o == Opt::Yes;
        t.seats[p].way = Some(u8::from(!yes));
        if yes && matches!(q, Question::Wedding | Question::Family) {
            t.pay(p, t.rules.once(t.rules.family));
            match q {
                Question::Wedding => t.seats[p].partner = true,
                _ => t.seats[p].children += 1,
            }
        }
    }

    /// The path picked before the first spin: Hochschule costs the tuition at
    /// once; Beruf draws two careers and keeps one it may take.
    pub(super) fn chose_path(&mut self, p: usize, b: u8) {
        let t = &mut self.table;
        t.seats[p].way = Some(b);
        if b == 0 {
            t.pay(p, t.rules.once(t.rules.tuition));
        } else {
            let cards = t.draw_careers(2, false);
            self.then(Step::Ask(Question::Career, cards.into_iter().map(Opt::Card).collect()));
        }
    }

    /// The exam's spin: from the pass mark up, four careers to pick from (degree ones too); below it, again next turn.
    pub(super) fn exam(&mut self, p: usize, n: u8) {
        let t = &mut self.table;
        if n < t.rules.pass_mark {
            t.say(p, "Prüfung nicht bestanden: nächste Runde noch einmal");
            return;
        }
        t.seats[p].degree = true;
        t.say(p, "Prüfung bestanden");
        let cards = t.draw_careers(4, true);
        self.then(Step::Ask(Question::Career, cards.into_iter().map(Opt::Card).collect()));
    }

    /// Parks the car at Ruhestand with the bonus for its place; the last one in ends the game.
    pub(super) fn retire(&mut self, p: usize) {
        let t = &mut self.table;
        let place = t.arrived;
        t.arrived += 1;
        t.seats[p].retired = Some(place);
        let bonus = t.rules.once(t.rules.bonus[place.min(t.rules.bonus.len() - 1)]);
        t.seats[p].cash += bonus;
        t.say(p, format!("Ruhestand, als {}.: +{bonus}", place + 1));
        if t.seats.iter().all(|s| s.retired.is_some()) {
            self.finish();
        }
    }

    /// The final count: every house sold by a spin, each peg in the car paid, each loan paid back.
    fn finish(&mut self) {
        for p in 0..self.table.seats.len() {
            for h in self.table.seats[p].houses.clone() {
                self.sell(p, h);
            }
            let t = &mut self.table;
            let s = &mut t.seats[p];
            s.cash += s.pegs() * t.rules.peg_value - i64::from(s.loans) * t.rules.loan_back;
            s.loans = 0;
        }
    }
}
