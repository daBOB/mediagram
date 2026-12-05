//! A Lebensweg game as a queue of steps that halts at every decision: the
//! live game shows the pending `Ask` on the player's phone, the simulator lets
//! a bot answer it, and both call `answer`. Fields are `fields.rs`, Aktion
//! cards `actions.rs`, STOPs and the end `stops.rs`.

use std::collections::VecDeque;

use super::board::Stop;
use super::cards::{Effect, CARDS};
use super::rules::{red, Rules, Table};
use super::walk::{walk, Halt};
pub use super::asks::{Ask, Opt, Question};

#[derive(Debug, Clone)]
pub(super) enum Step {
    /// Before the first spin: player `p` picks a path.
    Setup(usize),
    Turn,
    Move { steps: u8, branch: Option<u8> },
    Land,
    Ask(Question, Vec<Opt>),
}

pub struct Game {
    pub table: Table,
    /// Whose turn it is.
    pub turn: usize,
    pub(super) steps: VecDeque<Step>,
    ask: Option<Ask>,
    /// Steps still to walk once the player picked the way at a fork.
    left: u8,
    /// The Aktion card waiting for the player's pick (who, or A or B).
    pub(super) card: Option<Effect>,
    pub over: bool,
}

impl Game {
    pub fn new(players: usize, rules: Rules, seed: u64) -> Self {
        let table = Table::new(players, rules, seed);
        // each player picks a path before anyone spins; then the first player's turn
        let steps = (0..players).map(Step::Setup).collect();
        let mut g = Self { table, turn: 0, steps, ask: None, left: 0, card: None, over: false };
        g.advance();
        g
    }

    pub fn ask(&self) -> Option<&Ask> {
        self.ask.as_ref()
    }

    /// The Aktion card the pending ask belongs to, if any.
    pub fn card(&self) -> Option<Effect> {
        self.card
    }

    pub(super) fn then(&mut self, step: Step) {
        self.steps.push_front(step);
    }

    fn advance(&mut self) {
        while self.ask.is_none() && !self.over {
            match self.steps.pop_front() {
                Some(step) => self.run(step),
                None => self.next_player(),
            }
        }
    }

    fn next_player(&mut self) {
        let n = self.table.seats.len();
        match (1..=n).map(|i| (self.turn + i) % n).find(|&p| self.table.seats[p].retired.is_none()) {
            Some(p) => {
                self.turn = p;
                self.steps.push_back(Step::Turn);
            }
            None => self.over = true,
        }
    }

    fn run(&mut self, step: Step) {
        let p = self.turn;
        match step {
            Step::Setup(q) => {
                self.turn = q;
                self.ask = Some(Ask { player: q, question: Question::Path, options: vec![Opt::Branch(0), Opt::Branch(1)] });
            }
            Step::Turn if self.table.seats[p].retired.is_some() => {}
            Step::Turn => self.ask = Some(Ask { player: p, question: Question::Turn, options: vec![Opt::Spin] }),
            Step::Move { steps, branch } => self.walk(p, steps, branch),
            Step::Land => self.land(p),
            Step::Ask(_, options) if options.is_empty() => {}
            Step::Ask(question, options) => self.ask = Some(Ask { player: p, question, options }),
        }
    }

    /// Spins for player `p` (any spin: a move, the exam, a card, a sale) and pays
    /// the investment standing on the number, whoever spun it.
    pub(super) fn spin_for(&mut self, p: usize) -> u8 {
        let n = self.table.spin();
        self.table.say(p, format!("dreht eine {n}"));
        if let Some(o) = self.table.seats.iter().position(|s| s.invest.is_some_and(|i| i.number == n)) {
            self.invest_pays(o);
        }
        n
    }

    /// The turn's spin: it moves the car, except at the exam; at Lebensmitte its colour picks the way.
    fn spin(&mut self, p: usize) {
        let n = self.spin_for(p);
        let s = &self.table.seats[p];
        match self.table.board.fields[s.field].stop {
            Some(Stop::Exam) if !s.degree => self.exam(p, n),
            Some(Stop::Midlife) => self.then(Step::Move { steps: n, branch: Some(u8::from(red(n))) }),
            _ => self.then(Step::Move { steps: n, branch: None }),
        }
    }

    fn walk(&mut self, p: usize, steps: u8, branch: Option<u8>) {
        let t = &mut self.table;
        let way = t.seats[p].way.take();
        let w = walk(&t.board, t.seats[p].field, steps, branch.or(way).map(usize::from));
        let landed = w.landed_on_payday(&t.board);
        let s = &mut t.seats[p];
        for f in w.path.iter().map(|&f| &t.board.fields[f]) {
            if let (Some(k), Some(b)) = (f.fork, f.branch) {
                s.ways[k] = Some(b);
            }
        }
        (s.field, s.driven) = (w.to, s.driven + w.path.len() as u32);
        if let Some(c) = s.career.map(|c| &CARDS.careers[c]) {
            s.cash += c.salary * i64::from(w.paydays - u32::from(landed)) + if landed { c.bonus } else { 0 };
        }
        match w.halt {
            Halt::Landed => self.then(Step::Land),
            Halt::Stop => self.stop(p),
            Halt::Home => self.retire(p),
            Halt::Fork { left } => {
                self.left = left;
                self.ask = Some(Ask { player: p, question: Question::Fork, options: vec![Opt::Branch(0), Opt::Branch(1)] });
            }
        }
    }

    pub fn answer(&mut self, choice: usize) {
        let Some(ask) = self.ask.take() else { return };
        let (p, opt) = (ask.player, ask.options[choice.min(ask.options.len() - 1)]);
        match (ask.question, opt) {
            (Question::Turn, _) => self.spin(p),
            (Question::Path, Opt::Branch(b)) => self.chose_path(p, b),
            (Question::Fork, Opt::Branch(b)) => {
                let left = self.left;
                self.then(Step::Move { steps: left, branch: Some(b) });
            }
            (Question::Wedding | Question::Family | Question::RetireEarly, o) => self.decided(p, ask.question, o),
            (Question::Player | Question::Choice, o) => self.card_answer(p, o),
            (q, o) => self.field_answer(p, q, o, &ask.options),
        }
        self.advance();
    }
}
