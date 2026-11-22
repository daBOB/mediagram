//! Spielwiese: minigames with the phone as a motion controller.

use rand::SeedableRng;
use rand::rngs::StdRng;

use crate::game::{ActionError, Game, GameCtx, ViewCtx};
use crate::protocol::{Action, PhoneScreen, PlayerId, Ranking, ServerTime, SpielwieseStage, TvScene};
use crate::room_seats::Player;

pub struct SpielwieseGame {
    pub(crate) seats: Vec<PlayerId>,
    pub(crate) stage: SpielwieseStage,
    /// Seeds each minigame; injected so tests replay the same game.
    pub(crate) rng: StdRng,
}

impl SpielwieseGame {
    pub fn new(players: &[Player], now: ServerTime) -> Self {
        Self::new_with(players, now, StdRng::from_os_rng())
    }

    pub fn new_with(players: &[Player], now: ServerTime, rng: StdRng) -> Self {
        let stage = SpielwieseStage::Intro { until: now + crate::spielwiese_flow::INTRO_MS };
        Self { seats: players.iter().map(|p| p.id).collect(), stage, rng }
    }
}

impl Game for SpielwieseGame {
    /// Phones only report that their gyroscope is zeroed; their motion arrives as pad frames.
    fn on_action(&mut self, _ctx: &mut GameCtx, player: PlayerId, action: &Action) -> Result<(), ActionError> {
        match action {
            Action::PadReady => self.pad_ready(player),
            _ => Err(ActionError::Ignored),
        }
    }

    /// Only the TV knows how a minigame ended.
    fn on_tv(&mut self, ctx: &mut GameCtx, action: &Action) -> Result<(), ActionError> {
        match action {
            Action::MinigameResult { round, order } => self.result(ctx, *round, order),
            _ => Err(ActionError::Ignored),
        }
    }

    fn on_tick(&mut self, ctx: &mut GameCtx) {
        self.advance(ctx);
    }

    fn phone_screen(&self, _view: &ViewCtx, player: PlayerId) -> PhoneScreen {
        self.phone(player)
    }

    fn tv_scene(&self, _view: &ViewCtx) -> TvScene {
        self.scene()
    }

    fn seats(&self) -> Option<Vec<PlayerId>> {
        Some(self.seats.clone())
    }

    fn ranking(&self, players: &[Player]) -> Option<Ranking> {
        matches!(self.stage, SpielwieseStage::Final)
            .then(|| Ranking::by_score(players.iter().filter(|p| self.seats.contains(&p.id))))
    }

    fn takes_pads(&self) -> bool {
        matches!(self.stage, SpielwieseStage::Calibrate { .. } | SpielwieseStage::Play { .. })
    }
}

#[cfg(test)]
#[path = "spielwiese_tests.rs"]
mod tests;
