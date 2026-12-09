//! Kopfnuss: the show. It walks the steps of `kopfnuss_show::SHOW`: question rounds where players vote
//! the category and play tricks on each other's phones before every question, the other games as guest
//! rounds, and Gipfelsturm at the end. The questions run in a contained buzzer `Quiz` (its timing, fair
//! taps and scoring); Kopfnuss adds the votes and tricks.

use std::collections::BTreeMap;

use rand::rngs::StdRng;
use rand::SeedableRng;

use crate::factory::Night;
use crate::game::{ActionError, Game, GameCtx, ViewCtx};
use crate::kopfnuss_climb::Climb;
use crate::kopfnuss_config::KopfnussConfig;
use crate::kopfnuss_guest::Guest;
use crate::kopfnuss_picks::{Sheet, Step};
use crate::kopfnuss_supply::QuestionSupply;
use crate::protocol::{Action, LobbySettings, PhoneScreen, PlayerId, Ranking, ServerTime, ShowRow, Trick, TrickHit, TvScene};
use crate::quiz::Quiz;
use crate::room_seats::Player;

pub(crate) use crate::kopfnuss_stage::Stage;

pub struct KopfnussGame {
    pub(crate) cfg: KopfnussConfig,
    pub(crate) supply: QuestionSupply,
    pub(crate) rng: StdRng,
    /// What the guest rounds are started from.
    pub(crate) night: Night,
    /// The lobby's settings the show was started with; a guest round takes its tempo.
    pub(crate) settings: LobbySettings,
    /// The show's step, an index into `SHOW`.
    pub(crate) step: usize,
    /// Questions asked in this step so far.
    pub(crate) asked: u8,
    pub(crate) stage: Stage,
    pub(crate) categories: Vec<String>,
    pub(crate) sheets: BTreeMap<PlayerId, Sheet>,
    pub(crate) votes: Vec<u8>,
    pub(crate) chosen: u8,
    pub(crate) hits: Vec<TrickHit>,
    /// What each phone carries during this vote's question.
    pub(crate) tricks: BTreeMap<PlayerId, Vec<Trick>>,
    pub(crate) quiz: Option<Quiz>,
    /// The film or series the current insider question is about.
    pub(crate) from: Option<String>,
    pub(crate) climb: Option<Climb>,
    pub(crate) order: Vec<PlayerId>,
    /// The guest round that runs, while one does.
    pub(crate) guest: Option<Guest>,
    /// The standings after the last guest round.
    pub(crate) rows: Vec<ShowRow>,
    /// Why the current step falls out.
    pub(crate) skip_reason: String,
}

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
            tricks: BTreeMap::new(),
            quiz: None,
            from: None,
            climb: None,
            order: Vec::new(),
            guest: None,
            rows: Vec::new(),
            skip_reason: String::new(),
        };
        game.begin_step(players, now);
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

impl Game for KopfnussGame {
    fn on_action(&mut self, ctx: &mut GameCtx, player: PlayerId, action: &Action) -> Result<(), ActionError> {
        let Action::Choose { index, .. } = *action else { return Err(ActionError::Ignored) };
        match self.stage {
            Stage::Pick { .. } => {
                let (offered, gap, early) = (self.categories.len(), self.cfg.next_gap_ms, self.cfg.quiz.early_tolerance_ms);
                let sheet = self.sheets.get_mut(&player).ok_or(ActionError::Ignored)?;
                sheet.tap(index, offered, ctx.now, gap, early).then_some(()).ok_or(ActionError::Ignored)
            }
            Stage::Question => self.quiz.as_mut().map_or(Err(ActionError::Ignored), |q| q.on_action(ctx, player, action)),
            Stage::Climb => self.climb.as_mut().map_or(Err(ActionError::Ignored), |c| c.on_choose(player, index, ctx.now)),
            _ => Err(ActionError::Ignored),
        }
    }

    fn on_tick(&mut self, ctx: &mut GameCtx) {
        let now = ctx.now;
        match self.stage {
            Stage::Bumper { ends_at, .. } if now >= ends_at => self.enter_step(ctx.players, now),
            Stage::Pick { closes_at } => {
                let all_done = ctx
                    .players
                    .iter()
                    .filter(|p| p.connected())
                    .all(|p| self.sheets.get(&p.id).is_none_or(|s| s.step() == Step::Done));
                if now >= closes_at || all_done {
                    self.resolve(ctx.players, now);
                }
            }
            Stage::Resolve { ends_at } if now >= ends_at => self.start_question(ctx.players, now),
            Stage::Question => {
                let Some(quiz) = self.quiz.as_mut() else { return };
                quiz.on_tick(ctx);
                if quiz.ranking(ctx.players).is_some() {
                    self.end_question(ctx.players, now);
                }
            }
            Stage::Climb => {
                let Some(climb) = self.climb.as_mut() else { return };
                climb.on_tick(ctx.players, now);
                if climb.winner.is_some() {
                    self.order = climb.standings();
                    climb.award(ctx.players, &self.order);
                    self.stage = Stage::Summit { ends_at: now + self.cfg.summit_ms };
                }
            }
            Stage::Summit { ends_at } if now >= ends_at => self.stage = Stage::Final,
            _ => {}
        }
    }

    fn phone_screen(&self, view: &ViewCtx, player: PlayerId) -> PhoneScreen {
        self.phone_view(view, player)
    }

    fn tv_scene(&self, view: &ViewCtx) -> TvScene {
        self.tv_view(view)
    }

    fn ranking(&self, _players: &[Player]) -> Option<Ranking> {
        (self.stage == Stage::Final).then(|| Ranking::in_order(self.order.iter().copied()))
    }
}

#[cfg(test)]
#[path = "kopfnuss_tests.rs"]
pub(crate) mod tests;
