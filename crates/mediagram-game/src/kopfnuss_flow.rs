//! How the show moves: from step to step, and within a question round from vote to question.

use std::collections::{BTreeMap, BTreeSet};

use rand::rngs::StdRng;
use rand::seq::IndexedRandom;
use rand::{Rng, SeedableRng};

use crate::factory::Night;
use crate::kopfnuss_config::KopfnussConfig;
use crate::kopfnuss_supply::QuestionSupply;
use crate::protocol::LobbySettings;

use crate::kopfnuss::{KopfnussGame, Stage};
use crate::kopfnuss_hill::Hill;
use crate::kopfnuss_picks::{Sheet, resolve_category};
use crate::kopfnuss_power::{Landed, Sent, land};
use crate::kopfnuss_show::{SHOW, StepKind};
use crate::protocol::{PowerPlay, ServerTime};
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
            order: Vec::new(),
            guest: None,
            rows: Vec::new(),
            skip_reason: String::new(),
            board_present: false,
            practiced: BTreeSet::new(),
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

    /// What follows the current step's bumper.
    pub(crate) fn enter_step(&mut self, players: &mut [Player], now: ServerTime) {
        match SHOW[self.step].kind {
            StepKind::Questions { .. } => self.open_pick(players, now),
            StepKind::Guest { game, pays } => self.open_guest(game, pays, players, now),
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

    /// The doors of the next vote, and the vote sheets for whoever is here now.
    fn open_pick(&mut self, players: &mut [Player], now: ServerTime) {
        self.categories = if self.insider() {
            self.supply.offer_insider(self.cfg.insider_offered, &mut self.rng)
        } else {
            self.supply.offer(&mut self.rng, self.cfg.offered, 1)
        };
        if self.categories.is_empty() {
            return self.next_step(players, now);
        }
        let targets: Vec<_> = players.iter().filter(|p| p.connected()).map(|p| p.id).collect();
        self.sheets = players
            .iter()
            .map(|p| {
                let play = *PowerPlay::ALL.choose(&mut self.rng).expect("five power plays");
                let targets = targets.iter().copied().filter(|&t| t != p.id).collect();
                let bag_full = self.bag.get(&p.id).is_some_and(|&n| n >= self.cfg.bag_max);
                (p.id, Sheet { play, targets, vote: None, target: None, kept: false, bag_full, step_at: now })
            })
            .collect();
        self.stage = Stage::Pick { closes_at: now + self.cfg.pick_ms };
    }

    pub(crate) fn resolve(&mut self, players: &[Player], now: ServerTime) {
        let votes: Vec<_> = self.sheets.iter().filter_map(|(&p, s)| s.vote.map(|v| (p, v))).collect();
        // Last place among those still playing: one who left casts no vote to break a tie with.
        let here = || players.iter().filter(|p| p.connected());
        let lowest = here().map(|p| p.score).min().unwrap_or(0);
        let last: Vec<_> = here().filter(|p| p.score == lowest).map(|p| p.id).collect();
        self.chosen = resolve_category(&votes, &last, self.categories.len(), &mut self.rng);
        self.votes = (0..self.categories.len() as u8).map(|c| votes.iter().filter(|v| v.1 == c).count() as u8).collect();
        let sent = self
            .sheets
            .iter()
            .filter_map(|(&from, s)| Some(Sent { at: s.step_at, from, play: s.play, to: s.target? }))
            .collect();
        (self.landed, self.hits) = land(sent);
        for (&p, _) in self.sheets.iter().filter(|(_, s)| s.kept) {
            let charges = self.bag.entry(p).or_insert(0);
            *charges = (*charges + 1).min(self.cfg.bag_max);
        }
        self.stage = Stage::Resolve { ends_at: now + self.cfg.resolve_ms };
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
        self.quiz = None;
        self.from = None;
        self.asked += 1;
        let count = match SHOW[self.step].kind {
            StepKind::Questions { count, .. } => count,
            _ => 0,
        };
        if self.asked < count {
            self.open_pick(players, now);
        } else {
            self.next_step(players, now);
        }
    }

    /// Gipfelsturm starts from the points as they stand now, so the hill is made only now; the bag goes up with it.
    fn enter_hill(&mut self, players: &[Player], now: ServerTime) {
        let bag = std::mem::take(&mut self.bag);
        self.hill = Some(Hill::new(self.cfg.hill.clone(), players, bag, self.night.clone(), self.rng.random(), now));
        self.stage = Stage::Hill;
    }
}
