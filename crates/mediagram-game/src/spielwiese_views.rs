//! What Spielwiese shows on the phones and the TV.

use crate::protocol::{Minigame, PadKind, PhoneScreen, PlayerId, SpielwieseScene, SpielwieseStage, TvScene};
use crate::spielwiese::SpielwieseGame;
use crate::spielwiese_flow::ORDER;

fn name(minigame: Minigame) -> &'static str {
    match minigame {
        Minigame::Wiesenlauf => "Wiesenlauf",
        Minigame::Kraehenschreck => "Krähenschreck",
        Minigame::Hufeisen => "Hufeisen",
        Minigame::Seifenkiste => "Seifenkiste",
    }
}

fn wait(title: &str, text: Option<&str>) -> PhoneScreen {
    PhoneScreen::Wait { title: title.into(), text: text.map(Into::into) }
}

impl SpielwieseGame {
    pub(crate) fn scene(&self) -> TvScene {
        TvScene::Spielwiese { scene: SpielwieseScene { stage: self.stage.clone(), round_count: ORDER.len() as u32 } }
    }

    pub(crate) fn phone(&self, player: PlayerId) -> PhoneScreen {
        match &self.stage {
            SpielwieseStage::Intro { .. } | SpielwieseStage::Final => wait("Spielwiese", Some("Gleich geht's los")),
            SpielwieseStage::Calibrate { ready, .. } if ready.contains(&player) => wait("Spielwiese", Some("Gleich geht's los")),
            SpielwieseStage::Calibrate { .. } => {
                PhoneScreen::Pad { pad: PadKind::Aim, calibrate: true, title: "Zielen einrichten".into() }
            }
            SpielwieseStage::Play { minigame, .. } => {
                PhoneScreen::Pad { pad: minigame.pad(), calibrate: false, title: name(*minigame).into() }
            }
            SpielwieseStage::Result { order, gained, minigame, .. } => {
                let Some(place) = order.iter().position(|g| g.contains(&player)) else {
                    return wait(name(*minigame), Some("Kein Platz"));
                };
                let place = 1 + order[..place].iter().map(Vec::len).sum::<usize>();
                let pts = gained.iter().find(|(id, _)| *id == player).map_or(0, |&(_, p)| p);
                let unit = if pts == 1 { "Punkt" } else { "Punkte" };
                wait(&format!("Platz {place} · +{pts} {unit}"), Some(name(*minigame)))
            }
        }
    }
}
