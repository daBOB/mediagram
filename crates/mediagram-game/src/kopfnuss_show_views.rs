//! What the phones and the TV see of the show's own stages between steps: a guest round (the guest's own
//! screens), the standings after it, and a step that falls out.

use crate::game::{ViewCtx, unasked};
use crate::kopfnuss::{KopfnussGame, Stage};
use crate::kopfnuss_show::SHOW;
use crate::protocol::{KopfnussStage, PhoneScreen, PlayerId, TvScene};

impl KopfnussGame {
    pub(crate) fn step_title(&self) -> String {
        SHOW.get(self.step).map_or("", |s| s.title).into()
    }

    pub(crate) fn show_phone(&self, view: &ViewCtx, player: PlayerId) -> PhoneScreen {
        match self.stage {
            Stage::Guest => self.guest.as_ref().map_or_else(unasked, |g| g.game.phone_screen(view, player)),
            Stage::HotSeat => self.hot_seat.as_ref().map_or_else(unasked, |h| h.phone(view, player)),
            Stage::Standings { .. } => {
                let text = match self.rows.iter().find(|r| r.player == player) {
                    Some(row) => format!("{:+} · {} Punkte", row.gained, row.total),
                    None => format!("{} Punkte", view.players.iter().find(|p| p.id == player).map_or(0, |p| p.score)),
                };
                PhoneScreen::Wait { title: "Zwischenstand".into(), text: Some(text) }
            }
            Stage::Skipped { .. } => {
                PhoneScreen::Wait { title: format!("{} fällt aus", self.step_title()), text: Some(self.skip_reason.clone()) }
            }
            _ => unasked(),
        }
    }

    pub(crate) fn show_stage(&self, view: &ViewCtx) -> KopfnussStage {
        match (self.stage, &self.guest) {
            (Stage::Guest, Some(guest)) => match (guest.hill.as_deref(), guest.game.tv_scene(view)) {
                // the show's own questions, drawn on the hill, are asked on the studio floor as in the show
                (Some(asks @ [_, ..]), TvScene::Quiz { scene }) => {
                    let (category, from) = asks.get(usize::from(scene.round).saturating_sub(1)).or(asks.last()).cloned().unwrap_or_default();
                    KopfnussStage::Question { category, quiz: scene, thrown: Vec::new(), from }
                }
                (_, scene) => KopfnussStage::Guest { scene: Box::new(scene) },
            },
            (Stage::HotSeat, _) if self.hot_seat.as_ref().and_then(|h| h.scene()).is_some() => {
                KopfnussStage::HotSeat { scene: self.hot_seat.as_ref().and_then(|h| h.scene()).expect("checked in the guard") }
            }
            (Stage::Standings { ends_at }, _) => KopfnussStage::Standings { title: self.step_title(), rows: self.rows.clone(), ends_at },
            (Stage::Skipped { ends_at }, _) => {
                KopfnussStage::Skipped { title: self.step_title(), reason: self.skip_reason.clone(), ends_at }
            }
            _ => KopfnussStage::Final { order: self.order.clone() },
        }
    }
}

#[cfg(test)]
#[path = "kopfnuss_show_views_tests.rs"]
mod tests;
