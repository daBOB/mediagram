//! Gipfelsturm on the hill, round by round: the TV names the quiz drawn by lot while holders throw from
//! the bag, two rounds of that quiz place the players, a tie at the top is settled by an estimate, first
//! climbs two steps and second one. The first to the top wins. The quiz is a puzzle of the hill's own, played
//! here, or one of the show's games, which the show runs and whose points it hands back.

use std::collections::BTreeMap;

use rand::rngs::StdRng;
use rand::seq::IndexedRandom;
use rand::SeedableRng;

use crate::factory::Night;
use crate::game::ActionError;
use crate::kopfnuss_hill_config::HillConfig;
use crate::kopfnuss_hill_material::{ESTIMATE_MAX, Estimate, Puzzle, draw_puzzles};
use crate::kopfnuss_hill_rules::{HillSheet, start_step};
use crate::kopfnuss_puzzle::PuzzleRound;
use crate::protocol::{HillQuiz, HillThrow, PlayerId, ServerTime};
use crate::room_seats::Player;

/// Puzzles a round plays.
pub(crate) const PUZZLES_PER_ROUND: usize = 2;
/// The quizzes a round can draw by lot: the hill's three puzzles and twelve games of the show.
pub(crate) const QUIZZES: [HillQuiz; 15] = [
    HillQuiz::Folge,
    HillQuiz::Vokale,
    HillQuiz::Verbindung,
    HillQuiz::QualDerWahl,
    HillQuiz::Stammpublikum,
    HillQuiz::Preisfrage,
    HillQuiz::Grenzfall,
    HillQuiz::Eulenspiegel,
    HillQuiz::ImBilde,
    HillQuiz::DerReiheNach,
    HillQuiz::LetztesWort,
    HillQuiz::Kritzelei,
    HillQuiz::Spruchreif,
    HillQuiz::GleichUndGleich,
    HillQuiz::PosterRaten,
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Moment {
    /// The TV names the round's quiz and holders throw. It ends at `closes_at`, or once every holder
    /// here is done, but not before `at_least`.
    Window { closes_at: ServerTime, at_least: ServerTime },
    /// The TV shows who threw what at whom.
    Thrown { ends_at: ServerTime },
    Puzzle { index: u8 },
    /// The round's quiz is a game of the show: the show plays it and reports with `Hill::game_done`.
    Game,
    /// Back from that game: the hill stands as it was for a beat, then the places are made.
    Back { ends_at: ServerTime },
    /// `a` and `b` are level at the top and type an estimate.
    Guess { a: PlayerId, b: PlayerId, opens_at: ServerTime, closes_at: ServerTime },
    GuessReveal { ends_at: ServerTime },
    /// The climbers move.
    Moved { ends_at: ServerTime },
    /// Someone stands on the top.
    Top,
}

pub(crate) struct Hill {
    pub(crate) cfg: HillConfig,
    pub(crate) steps: BTreeMap<PlayerId, u8>,
    /// Power plays kept at the votes, a charge each.
    pub(crate) bag: BTreeMap<PlayerId, u8>,
    pub(crate) round: u8,
    pub(crate) quiz: HillQuiz,
    /// What can be drawn now, as the show last said: a game that cannot be played tonight is not in it.
    pub(crate) lot: Vec<HillQuiz>,
    pub(crate) puzzles: Vec<Puzzle>,
    pub(crate) moment: Moment,
    pub(crate) sheets: BTreeMap<PlayerId, HillSheet>,
    /// This round's throws and whom they sent to step 1.
    pub(crate) throws: Vec<HillThrow>,
    pub(crate) critical: Vec<PlayerId>,
    /// Bremsklötze on this round's climb.
    pub(crate) brakes: BTreeMap<PlayerId, u8>,
    pub(crate) puzzle: Option<PuzzleRound>,
    /// This round's points, in the order of each player's first right answer, or in a game's own order.
    pub(crate) scored: Vec<(PlayerId, u32)>,
    pub(crate) estimate: Option<Estimate>,
    pub(crate) guesses: BTreeMap<PlayerId, (u32, ServerTime)>,
    pub(crate) first: Option<PlayerId>,
    pub(crate) second: Vec<PlayerId>,
    /// Level at the top with the two who guess, in a game many can score in: they climb as second does.
    pub(crate) level: Vec<PlayerId>,
    pub(crate) winner: Option<PlayerId>,
    pub(crate) rng: StdRng,
    /// The night's question history the puzzles and estimates are drawn through.
    pub(crate) night: Night,
}

impl Hill {
    /// Everyone on their start step, and round 1 open.
    pub(crate) fn new(cfg: HillConfig, players: &[Player], bag: BTreeMap<PlayerId, u8>, night: Night, lot: Vec<HillQuiz>, seed: u64, now: ServerTime) -> Self {
        let leader = players.iter().map(|p| p.score).max().unwrap_or(0);
        let mut hill = Self {
            steps: players.iter().map(|p| (p.id, start_step(p.score, leader, cfg.start_step))).collect(),
            cfg,
            bag,
            round: 0,
            quiz: HillQuiz::Folge,
            lot,
            puzzles: Vec::new(),
            moment: Moment::Top,
            sheets: BTreeMap::new(),
            throws: Vec::new(),
            critical: Vec::new(),
            brakes: BTreeMap::new(),
            puzzle: None,
            scored: Vec::new(),
            estimate: None,
            guesses: BTreeMap::new(),
            first: None,
            second: Vec::new(),
            level: Vec::new(),
            winner: None,
            rng: StdRng::seed_from_u64(seed),
            night,
        };
        hill.open_round(players, now);
        hill
    }

    /// Who is on the hill and at the table.
    pub(crate) fn here(&self, players: &[Player]) -> Vec<PlayerId> {
        players.iter().filter(|p| p.connected() && self.steps.contains_key(&p.id)).map(|p| p.id).collect()
    }

    /// The next round: a quiz by lot, never the one of the round before while there is another, with its two
    /// puzzles if it is one of the hill's own; a step-1 seat for whoever is new, and a throw for each holder here.
    pub(crate) fn open_round(&mut self, players: &[Player], now: ServerTime) {
        self.round += 1;
        for p in players.iter().filter(|p| p.connected()) {
            self.steps.entry(p.id).or_insert(1);
        }
        let fresh: Vec<HillQuiz> = self.lot.iter().copied().filter(|&quiz| quiz != self.quiz).collect();
        // an empty lot cannot stop the hill: the puzzles are always there
        self.quiz = fresh.choose(&mut self.rng).or(self.lot.first()).copied().unwrap_or(HillQuiz::Vokale);
        self.puzzles = match self.quiz.is_puzzle() {
            true => draw_puzzles(self.quiz, PUZZLES_PER_ROUND, &mut self.rng, &mut self.night.history()),
            false => Vec::new(),
        };
        (self.puzzle, self.estimate, self.first, self.winner) = (None, None, None, None);
        self.throws.clear();
        self.critical.clear();
        self.brakes.clear();
        self.scored.clear();
        self.guesses.clear();
        self.second.clear();
        self.level.clear();
        let here = self.here(players);
        self.sheets = here
            .iter()
            .filter(|p| self.bag.get(p).is_some_and(|&n| n > 0))
            .map(|&p| {
                let targets = here.iter().copied().filter(|&t| t != p).collect();
                (p, HillSheet { play: None, targets, target: None, step_at: now })
            })
            .collect();
        self.moment = Moment::Window { closes_at: now + self.cfg.window_ms, at_least: now + self.cfg.news_ms };
    }

    /// A tap: a throw in the window, the buzzer in a puzzle.
    pub(crate) fn tap(&mut self, player: PlayerId, index: u8, now: ServerTime) -> Result<(), ActionError> {
        match self.moment {
            Moment::Window { .. } => {
                let (gap, early) = (self.cfg.gap_ms, self.cfg.early_ms);
                let sheet = self.sheets.get_mut(&player).ok_or(ActionError::Ignored)?;
                sheet.tap(index, now, gap, early).then_some(()).ok_or(ActionError::Ignored)
            }
            Moment::Puzzle { .. } => self.puzzle.as_mut().map_or(Err(ActionError::Ignored), |p| p.tap(player, index, now)),
            _ => Err(ActionError::Ignored),
        }
    }

    /// One estimate of the two level at the top, once each, while the keypads are open.
    pub(crate) fn estimate(&mut self, player: PlayerId, hundredths: u32, now: ServerTime) -> Result<(), ActionError> {
        let Moment::Guess { a, b, opens_at, closes_at } = self.moment else { return Err(ActionError::Ignored) };
        let early = self.cfg.early_ms;
        let open = now >= opens_at - early && now <= closes_at + early;
        if ![a, b].contains(&player) || self.guesses.contains_key(&player) || !open || !(1..=ESTIMATE_MAX).contains(&hundredths) {
            return Err(ActionError::Ignored);
        }
        self.guesses.insert(player, (hundredths, now));
        Ok(())
    }
}

#[path = "kopfnuss_hill_games.rs"]
mod games;
#[path = "kopfnuss_hill_scene.rs"]
mod scene;

#[cfg(test)]
#[path = "kopfnuss_hill_tests.rs"]
pub(crate) mod tests;
