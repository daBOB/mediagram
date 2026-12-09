//! Kopfnuss tuning: every count and timing of the show, in one place, and its catalogue entry.

use rand::SeedableRng;
use rand::rngs::StdRng;

use crate::catalogue::{CatalogueEntry, Kids, Need, Seats};
use crate::factory::Night;
use crate::game::{Game, GameCtx};
use crate::general::INSIDER;
use crate::host::ROOM_CAP;
use crate::kopfnuss::KopfnussGame;
use crate::kopfnuss_show::QUESTIONS;
use crate::kopfnuss_supply::QuestionSupply;
use crate::protocol::{GameSpeed, LobbySettings, ServerTime};
use crate::quiz_config::QuizConfig;

#[derive(Debug, Clone)]
pub struct KopfnussConfig {
    /// Categories on the doors of a Qual der Wahl vote.
    pub offered: usize,
    /// Categories on the doors of a Stammpublikum vote.
    pub insider_offered: usize,
    /// Vote and throw, on one clock.
    pub pick_ms: ServerTime,
    /// The TV shows the chosen category and the power plays landing.
    pub resolve_ms: ServerTime,
    /// A tap opens the next pick step or climb question this much later, so the
    /// second tap of a double tap cannot answer a screen nobody saw.
    pub next_gap_ms: ServerTime,
    /// Each item of the practice round before question 1; zero skips the round.
    pub practice_ms: ServerTime,
    /// Power plays a player can keep for Gipfelsturm.
    pub bag_max: u8,
    /// Lauffeuer burns the buttons down this long after the answers open, divided by its strength.
    pub burn_ms: ServerTime,
    /// Timing and scoring of a Qual der Wahl question.
    pub quiz: QuizConfig,
    /// Timing and scoring of a Stammpublikum question: double points.
    pub insider_quiz: QuizConfig,
    /// How long the standings after a guest round stay up.
    pub standings_ms: ServerTime,
    /// How long the TV says why a step falls out.
    pub skipped_ms: ServerTime,
    /// A drawing board away this long ends Kritzelei in the show.
    pub board_wait_ms: ServerTime,
    /// Gipfelsturm: steps to the top.
    pub steps: u8,
    /// Head start by rank: 1st, 2nd, 3rd …; later ranks start at the bottom.
    pub head_start: Vec<u8>,
    /// A wrong answer keeps the next question shut this long.
    pub lock_ms: ServerTime,
    pub climb_ms: ServerTime,
    /// Summit bonus per step reached; the podium's points follow the climb.
    pub step_points: i32,
    /// Questions in the finale's shared stream.
    pub deck: usize,
    /// How long the winner stands on the summit before the ceremony.
    pub summit_ms: ServerTime,
    /// How long the TV has for a bumper film: the film's 5.8 s and a moment for the page to start it.
    /// Zero plays none.
    pub bumper_ms: ServerTime,
    pub seed: Option<u64>,
}

impl Default for KopfnussConfig {
    fn default() -> Self {
        let quiz = QuizConfig { intro_ms: 3000.0, reveal_ms: 4000.0, ..QuizConfig::default() };
        Self {
            offered: 3,
            insider_offered: 4,
            pick_ms: 12_000.0,
            resolve_ms: 4000.0,
            next_gap_ms: 400.0,
            burn_ms: 6000.0,
            bag_max: 3,
            practice_ms: 10_000.0,
            insider_quiz: QuizConfig { max_points: 2000, min_points: 1000, ..quiz.clone() },
            quiz,
            standings_ms: 8000.0,
            skipped_ms: 4000.0,
            board_wait_ms: 60_000.0,
            steps: 10,
            head_start: vec![3, 2, 1],
            lock_ms: 2000.0,
            climb_ms: 90_000.0,
            step_points: 100,
            deck: 30,
            summit_ms: 6_000.0,
            bumper_ms: 6200.0,
            seed: None,
        }
    }
}

impl KopfnussConfig {
    /// At the lobby's tempo: the vote, every question and the summit climb.
    pub fn at(mut self, speed: GameSpeed) -> Self {
        self.pick_ms = speed.stretch(self.pick_ms);
        self.burn_ms = speed.stretch(self.burn_ms);
        self.practice_ms = speed.stretch(self.practice_ms);
        self.climb_ms = speed.stretch(self.climb_ms);
        self.quiz = self.quiz.at(speed);
        self.insider_quiz = self.insider_quiz.at(speed);
        self
    }

    /// General questions one show can ask at most, so a spent night starts over in time.
    pub(crate) fn questions_needed(&self) -> usize {
        usize::from(QUESTIONS) + self.deck
    }
}

pub(crate) const ENTRY: CatalogueEntry = CatalogueEntry {
    // The show's order is fixed, so the lobby's length does not change it.
    name: "Kopfnuss", seats: Seats::Range(2, ROOM_CAP), timed: true, sized: false,
    // It asks the general pack, which is not checked for children.
    kids: Kids::Barred, board: false, pads: false, needs: Need::Nothing, start,
};

fn start(night: &mut Night, ctx: &mut GameCtx, settings: &LobbySettings) -> Box<dyn Game> {
    let cfg = KopfnussConfig::default().at(settings.speed);
    // Up to three film questions for the "Eure Filme" door; drawn now, so they are marked as asked tonight.
    let films = night.films(3, &mut StdRng::from_os_rng());
    let supply = QuestionSupply::new(night.general(settings).clone(), films, night.used.clone(), cfg.questions_needed())
        .split_insider(INSIDER.clone());
    Box::new(KopfnussGame::new(cfg, supply, night.clone(), settings.clone(), ctx.players, ctx.now))
}
