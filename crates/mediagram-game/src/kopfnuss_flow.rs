//! How the show moves: from step to step, and within a question round from vote to question.

use std::collections::{BTreeMap, BTreeSet};

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use crate::factory::Night;
use crate::kopfnuss_config::KopfnussConfig;
use crate::kopfnuss_supply::QuestionSupply;
use crate::protocol::LobbySettings;

use crate::kopfnuss::{KopfnussGame, Stage};
use crate::kopfnuss_hill::{Hill, Moment as HillMoment};
use crate::kopfnuss_hill_rules::finish_order;
use crate::kopfnuss_power::Landed;
use crate::kopfnuss_show::{SHOW, StepKind};
use crate::protocol::ServerTime;
use crate::quiz::Quiz;
use crate::quiz_config::QuizConfig;
use crate::room_seats::Player;

impl KopfnussGame {
    pub(crate) fn new(
        cfg: KopfnussConfig,
        supply: QuestionSupply,
        night: Night,
        settings: LobbySettings,
        players: &mut [Player],
        now: ServerTime,
    ) -> Self {
        let rng = cfg.seed.map_or_else(StdRng::from_os_rng, StdRng::seed_from_u64);
        let mut game = Self {
            cfg,
            supply,
            rng,
            night,
            settings,
            step: 0,
            asked: 0,
            stage: Stage::Final,
            categories: Vec::new(),
            sheets: BTreeMap::new(),
            votes: Vec::new(),
            chosen: 0,
            hits: Vec::new(),
            landed: Landed::default(),
            quiz: None,
            from: None,
            hill: None,
            hot_seat: None,
            order: Vec::new(),
            guest: None,
            rows: Vec::new(),
            skip_reason: String::new(),
            board_present: false,
            practiced: BTreeSet::new(),
            booked: Vec::new(),
            bag: BTreeMap::new(),
        };
        game.open_show(players, now);
        game
    }

    /// The show from step `step` on, for tests of the later steps.
    #[cfg(test)]
    pub(crate) fn starting_at(mut self, step: usize, players: &mut [Player], now: ServerTime) -> Self {
        if step > 0 {
            self.step = step;
            self.begin_step(players, now);
        }
        self
    }
}

impl KopfnussGame {
    /// Opens the current step: its bumper, or straight in when bumpers are off.
    pub(crate) fn begin_step(&mut self, players: &mut [Player], now: ServerTime) {
        self.asked = 0;
        if self.step >= SHOW.len() {
            self.stage = Stage::Final;
        } else if self.cfg.bumper_ms > 0.0 {
            // Left by this clock alone: a TV that plays nothing holds nobody up.
            self.stage = Stage::Bumper { step: self.step, ends_at: now + self.cfg.bumper_ms };
        } else {
            self.enter_step(players, now);
        }
    }

    /// After the film: a guest round that can be played is announced first, everything else starts at once.
    /// A round that falls out gets no announcement, and a show without films none either.
    pub(crate) fn leave_bumper(&mut self, players: &mut [Player], now: ServerTime) {
        match SHOW[self.step].kind {
            StepKind::Guest { game, .. } if self.cfg.announce_ms > 0.0 && self.skip_reason(game, players).is_none() => {
                self.stage = Stage::Announce { ends_at: now + self.cfg.announce_ms };
            }
            _ => self.enter_step(players, now),
        }
    }

    /// What follows the current step's bumper and announcement.
    pub(crate) fn enter_step(&mut self, players: &mut [Player], now: ServerTime) {
        match SHOW[self.step].kind {
            StepKind::Questions { .. } => self.open_pick(players, now, true),
            StepKind::Guest { game, pays } => self.open_guest(game, pays, players, now),
            StepKind::HotSeat => self.enter_hot_seat(players, now),
            StepKind::Climb => self.enter_hill(players, now),
        }
    }

    pub(crate) fn next_step(&mut self, players: &mut [Player], now: ServerTime) {
        self.step += 1;
        self.begin_step(players, now);
    }

    /// Whether the current step asks insider questions.
    pub(crate) fn insider(&self) -> bool {
        matches!(SHOW.get(self.step).map(|s| s.kind), Some(StepKind::Questions { insider: true, .. }))
    }

    /// The vote's one question, from the chosen category; Stammpublikum's names its film or series.
    pub(crate) fn start_question(&mut self, players: &mut [Player], now: ServerTime) {
        let category = self.categories[usize::from(self.chosen)].clone();
        let (questions, from, quiz) = if self.insider() {
            match self.supply.take_insider(&category, &mut self.rng) {
                Some((question, title)) => (vec![question], Some(title), self.cfg.insider_quiz.clone()),
                None => (Vec::new(), None, self.cfg.insider_quiz.clone()),
            }
        } else {
            (self.supply.take(&category, 1, &mut self.rng), None, self.cfg.quiz.clone())
        };
        if questions.is_empty() {
            return self.end_question(players, now);
        }
        self.from = from;
        let cfg = QuizConfig { rounds: 1, seed: Some(self.rng.random()), ..quiz };
        self.quiz = Some(Quiz::new(cfg, questions, now));
        self.stage = Stage::Question;
    }

    /// After a question: the next vote of this step, or the next step.
    pub(crate) fn end_question(&mut self, players: &mut [Player], now: ServerTime) {
        self.landed = Landed::default();
        self.hits.clear();
        // the question's entry goes with the show, not with the dropped quiz
        if let Some(mut quiz) = self.quiz.take() {
            self.booked.extend(crate::game::Game::take_booked(&mut quiz));
        }
        self.from = None;
        self.asked += 1;
        let count = match SHOW[self.step].kind {
            StepKind::Questions { count, .. } => count,
            _ => 0,
        };
        if self.asked < count {
            self.open_pick(players, now, false);
        } else {
            self.next_step(players, now);
        }
    }

    /// Gipfelsturm starts from the points as they stand now, so the hill is made only now. Every power play
    /// still held is one throw up there, whatever its kind; the kinds stay here for the phones to show.
    fn enter_hill(&mut self, players: &[Player], now: ServerTime) {
        // the head start is read from the points now: earlier questions can no longer be corrected
        self.booked.push(crate::points_book::Booked::Close);
        let bag = self.bag.iter().map(|(&p, held)| (p, held.len() as u8)).collect();
        self.hill = Some(Hill::new(self.cfg.hill.clone(), players, bag, self.night.clone(), self.rng.random(), now));
        self.stage = Stage::Hill;
    }

    /// The hill's clock; with someone on top the show goes to the summit.
    pub(crate) fn hill_tick(&mut self, players: &mut [Player], now: ServerTime) {
        let Some(hill) = self.hill.as_mut() else { return };
        hill.tick(players, now);
        if hill.moment == HillMoment::Top {
            self.order = finish_order(&hill.steps, hill.winner, players);
            self.stage = Stage::Summit { ends_at: now + self.cfg.summit_ms };
        }
    }
}
