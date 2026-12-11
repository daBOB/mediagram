//! Gipfelsturm inside the show: the hill's start and clock, the quizzes a round can draw tonight, and a game
//! of the show drawn there. Such a game runs as a guest round does, for two rounds, and hands its points back
//! to the hill instead of paying them out.

use std::collections::BTreeMap;

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use crate::catalogue::entry;
use crate::game::{Game, GameCtx};
use crate::kopfnuss::{KopfnussGame, Stage};
use crate::kopfnuss_guest::Guest;
use crate::kopfnuss_hill::{Hill, Moment as HillMoment, QUIZZES};
use crate::kopfnuss_hill_rules::finish_order;
use crate::kopfnuss_show::Pays;
use crate::protocol::{GameKind, GameLength, HillQuiz, KopfnussStage, LobbySettings, PlayerId, Ranking, ServerTime};
use crate::quiz::Quiz;
use crate::quiz_config::{Question, QuizConfig};
use crate::room_seats::Player;
use crate::tap_set_draw::start_sets;

/// Rounds of the drawn game a Gipfelsturm round plays.
const ROUNDS: usize = 2;

/// For each of the show's own questions asked on the hill: its category, and the film or series of an insider one.
type Asks = Vec<(String, Option<String>)>;

/// The guest game behind a kind of the lot. The puzzles and the show's own questions have none.
fn guest_kind(quiz: HillQuiz) -> Option<GameKind> {
    Some(match quiz {
        HillQuiz::Preisfrage => GameKind::Preisfrage,
        HillQuiz::Grenzfall => GameKind::Grenzfall,
        HillQuiz::Eulenspiegel => GameKind::Eulenspiegel,
        HillQuiz::ImBilde => GameKind::ImBilde,
        HillQuiz::DerReiheNach => GameKind::DerReiheNach,
        HillQuiz::LetztesWort => GameKind::LetztesWort,
        HillQuiz::Kritzelei => GameKind::Kritzelei,
        HillQuiz::Spruchreif => GameKind::Spruchreif,
        HillQuiz::GleichUndGleich => GameKind::GleichUndGleich,
        HillQuiz::PosterRaten => GameKind::Poster,
        _ => return None,
    })
}

impl KopfnussGame {
    /// Gipfelsturm starts from the points as they stand now, so the hill is made only now. Every power play
    /// still held is one throw up there, whatever its kind; the kinds stay here for the phones to show.
    pub(crate) fn enter_hill(&mut self, players: &[Player], now: ServerTime) {
        // the head start is read from the points now: earlier questions can no longer be corrected
        self.booked.push(crate::points_book::Booked::Close);
        let bag = self.bag.iter().map(|(&p, held)| (p, held.len() as u8)).collect();
        let lot = self.hill_lot(players);
        self.hill = Some(Hill::new(self.cfg.hill.clone(), players, bag, self.night.clone(), lot, self.rng.random(), now));
        self.stage = Stage::Hill;
    }

    /// The hill's clock. With someone on top the show goes to the summit; a round whose quiz is a game of the
    /// show has it played here.
    pub(crate) fn hill_tick(&mut self, players: &mut [Player], now: ServerTime) {
        // the next round is drawn once the climbers have moved: what can be played is asked then, not every tick
        let moved = matches!(self.hill.as_ref().map(|h| h.moment), Some(HillMoment::Moved { .. }));
        let lot = moved.then(|| self.hill_lot(players));
        let Some(hill) = self.hill.as_mut() else { return };
        if let Some(lot) = lot {
            hill.lot = lot;
        }
        hill.tick(players, now);
        match hill.moment {
            HillMoment::Top => {
                self.order = finish_order(&hill.steps, hill.winner, players);
                self.stage = Stage::Summit { ends_at: now + self.cfg.summit_ms };
            }
            HillMoment::Game => {
                let quiz = hill.quiz;
                self.open_hill_game(quiz, players, now);
            }
            _ => {}
        }
    }

    /// What a Gipfelsturm round can draw now: the puzzles, and every game of the show that can be played at
    /// this moment, with its material, the drawing board and enough players at the table.
    pub(crate) fn hill_lot(&self, players: &[Player]) -> Vec<HillQuiz> {
        let playable = |quiz: HillQuiz| match (guest_kind(quiz), quiz) {
            (Some(kind), _) => self.skip_reason(kind, players).is_none(),
            // which categories are open does not hang on the draw, so any generator answers this
            (None, HillQuiz::QualDerWahl) => !self.supply.offer(&mut StdRng::seed_from_u64(0), 1, ROUNDS).is_empty(),
            (None, HillQuiz::Stammpublikum) => self.supply.has_insider(),
            _ => true,
        };
        QUIZZES.iter().copied().filter(|&quiz| playable(quiz)).collect()
    }

    /// Whether a game drawn on the hill is running.
    pub(crate) fn on_hill(&self) -> bool {
        self.guest.as_ref().is_some_and(|g| g.hill.is_some())
    }

    /// The name of the game a Gipfelsturm round is playing, which the TV shows on that game's own stage.
    pub(crate) fn hill_drawn(&self) -> Option<String> {
        self.hill.as_ref().filter(|_| self.on_hill()).map(|h| h.quiz.name().into())
    }

    /// Which of the two questions is asked, when the show's own questions run on the hill.
    pub(crate) fn hill_question(&self, stage: &KopfnussStage) -> Option<(u8, u8)> {
        match stage {
            KopfnussStage::Question { quiz, .. } if self.on_hill() => Some((quiz.round, quiz.rounds)),
            _ => None,
        }
    }

    /// Plays the game a Gipfelsturm round drew: every score is kept aside and the game counts from 0, as in a
    /// guest round. A game that cannot start after all places nobody, and the hill goes on.
    fn open_hill_game(&mut self, quiz: HillQuiz, players: &mut [Player], now: ServerTime) {
        let before: BTreeMap<PlayerId, i32> = players.iter().map(|p| (p.id, p.score)).collect();
        for p in players.iter_mut() {
            p.score = 0;
        }
        let started = match guest_kind(quiz) {
            Some(kind) if self.skip_reason(kind, players).is_none() => Some((self.start_on_hill(kind, players, now), Asks::new(), entry(kind).board)),
            Some(_) => None,
            None => self.hill_questions(quiz == HillQuiz::Stammpublikum, now).map(|(game, asks)| (game, asks, false)),
        };
        let Some((game, asks, draws)) = started else {
            for p in players.iter_mut() {
                p.score = before.get(&p.id).copied().unwrap_or(0);
            }
            if let Some(hill) = self.hill.as_mut() {
                hill.game_done(Vec::new(), now);
            }
            return;
        };
        self.guest = Some(Guest { game, pays: Pays::Own, before, draws, board_away_since: None, hill: Some(asks) });
        self.stage = Stage::Guest;
    }

    /// `kind` as the lobby starts it, at exactly two rounds: two sets of the tap games, two of everything else.
    fn start_on_hill(&mut self, kind: GameKind, players: &mut [Player], now: ServerTime) -> Box<dyn Game> {
        let settings = LobbySettings { game: kind, length: GameLength::Exactly(ROUNDS), ..self.settings.clone() };
        let ctx = &mut GameCtx { now, players };
        let mut game = match kind {
            GameKind::GleichUndGleich => start_sets(&crate::gleich_und_gleich::SETS, ROUNDS, &mut self.night, ctx, &settings),
            GameKind::DerReiheNach => start_sets(&crate::der_reihe_nach::SETS, ROUNDS, &mut self.night, ctx, &settings),
            _ => (entry(kind).start)(&mut self.night, ctx, &settings),
        };
        game.on_board_presence(now, self.board_present);
        game
    }

    /// The show's own questions as a quiz of two, without a vote: every question from another category
    /// by lot, for Stammpublikum insider questions with their film or series. None when there is nothing to ask.
    fn hill_questions(&mut self, insider: bool, now: ServerTime) -> Option<(Box<dyn Game>, Asks)> {
        let (questions, asks, quiz): (Vec<Question>, Asks, QuizConfig) = if insider {
            let categories = self.supply.offer_insider(ROUNDS, &mut self.rng);
            let wanted = if categories.is_empty() { 0 } else { ROUNDS };
            let drawn = categories.iter().cycle().take(wanted).filter_map(|category| {
                let (question, title) = self.supply.take_insider(category, &mut self.rng)?;
                Some((question, (category.clone(), Some(title))))
            });
            let (questions, asks) = drawn.unzip();
            (questions, asks, self.cfg.insider_quiz.clone())
        } else {
            let categories = self.supply.offer(&mut self.rng, ROUNDS, 1);
            let wanted = if categories.is_empty() { 0 } else { ROUNDS };
            let drawn = categories.iter().cycle().take(wanted).filter_map(|category| {
                Some((self.supply.take(category, 1, &mut self.rng).pop()?, (category.clone(), None)))
            });
            let (questions, asks) = drawn.unzip();
            (questions, asks, self.cfg.quiz.clone())
        };
        if questions.is_empty() {
            return None;
        }
        let cfg = QuizConfig { rounds: questions.len(), seed: Some(self.rng.random()), ..quiz };
        Some((Box::new(Quiz::new(cfg, questions, now)), asks))
    }

    /// The drawn game is over: its points, in its own order, go to the hill, which places the players from
    /// them, and every score is the show's total again.
    pub(crate) fn hill_game_over(&mut self, mut guest: Guest, ranking: &Ranking, players: &mut [Player], now: ServerTime) {
        self.booked.extend(guest.game.take_booked());
        self.booked.push(crate::points_book::Booked::Close);
        let points = |id: PlayerId| players.iter().find(|p| p.id == id).map_or(0, |p| p.score.max(0) as u32);
        let scored: Vec<(PlayerId, u32)> =
            ranking.places.iter().map(|placed| (placed.player, points(placed.player))).filter(|&(_, points)| points > 0).collect();
        for p in players.iter_mut() {
            p.score = guest.before.get(&p.id).copied().unwrap_or(0);
        }
        self.stage = Stage::Hill;
        if let Some(hill) = self.hill.as_mut() {
            hill.game_done(scored, now);
        }
    }
}

#[cfg(test)]
#[path = "kopfnuss_hill_games_tests.rs"]
mod tests;
