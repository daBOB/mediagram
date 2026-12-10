//! What the simulation reads off the TV: which step of the show it is, and what everyone can see.

use super::bot::Public;
use super::seats::SimPlayer;
use crate::protocol::{KopfnussStage, TvScene, TvView};

/// Which step of the show the TV's part is: each new part is the next step, the practice round none. The
/// show's title alone cannot say, as Qual der Wahl comes twice.
#[derive(Default)]
pub(super) struct StepCounter {
    last: Option<String>,
    pub(super) step: Option<usize>,
}

impl StepCounter {
    pub(super) fn at(&mut self, part: &str) -> usize {
        if part != "Übungsrunde" && self.last.as_deref() != Some(part) {
            self.step = Some(self.step.map_or(0, |s| s + 1));
            self.last = Some(part.into());
        }
        self.step.unwrap_or(0)
    }
}

/// What the whole table can see on the TV at show step `show_step`, and how good each player is.
pub(super) fn public(tv: &TvView, players: &[SimPlayer], show_step: usize) -> Public {
    let name_of = |id| tv.players.iter().find(|p| p.id == id).map(|p| p.name.clone());
    let steps = match &tv.scene {
        TvScene::Kopfnuss { scene } => match &scene.stage {
            KopfnussStage::Hill { climbers, .. } => climbers.iter().filter_map(|c| Some((name_of(c.player)?, c.step))).collect(),
            _ => Vec::new(),
        },
        _ => Vec::new(),
    };
    let scores = tv.players.iter().map(|p| (p.name.clone(), p.score)).collect();
    let rates = players.iter().map(|p| (p.name.to_string(), p.bot.kind.rate())).collect();
    Public { scores, steps, rates, show_step }
}
