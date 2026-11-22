//! Spielwiese: minigames with the phone as a motion controller.

use crate::game::{ActionError, Game, GameCtx, ViewCtx};
use crate::protocol::{
    Action, PadKind, PhoneScreen, PlayerId, Ranking, ServerTime, SpielwieseScene, SpielwieseStage, TvScene,
};
use crate::room_seats::Player;

pub struct SpielwieseGame {
    seats: Vec<PlayerId>,
    stage: SpielwieseStage,
}

impl SpielwieseGame {
    pub fn new(players: &[Player], _now: ServerTime) -> Self {
        Self { seats: players.iter().map(|p| p.id).collect(), stage: SpielwieseStage::Probe }
    }
}

impl Game for SpielwieseGame {
    /// The phones send pad frames, not actions.
    fn on_action(&mut self, _ctx: &mut GameCtx, _player: PlayerId, _action: &Action) -> Result<(), ActionError> {
        Err(ActionError::Ignored)
    }

    fn on_tick(&mut self, _ctx: &mut GameCtx) {}

    fn phone_screen(&self, _view: &ViewCtx, _player: PlayerId) -> PhoneScreen {
        PhoneScreen::Pad { pad: PadKind::Stick, calibrate: false, title: "Probe".into() }
    }

    fn tv_scene(&self, _view: &ViewCtx) -> TvScene {
        TvScene::Spielwiese { scene: SpielwieseScene { stage: self.stage.clone(), round_count: 4 } }
    }

    fn seats(&self) -> Option<Vec<PlayerId>> {
        Some(self.seats.clone())
    }

    fn ranking(&self, _players: &[Player]) -> Option<Ranking> {
        None
    }

    fn takes_pads(&self) -> bool {
        matches!(self.stage, SpielwieseStage::Probe)
    }
}

#[cfg(test)]
#[path = "spielwiese_tests.rs"]
mod tests;
