//! The show's opening: the intro film, then the players walk in one by one down the show staircase, each called
//! by the announcer. The host times it all; a TV that plays nothing holds nobody up.

use crate::game::unasked;
use crate::kopfnuss::{KopfnussGame, Stage};
use crate::kopfnuss_show::SHOW;
use crate::protocol::{KopfnussStage, PhoneScreen, ServerTime};
use crate::room_seats::Player;

/// The intro film's file name in the app's intro folder, with the walk-in sounds.
pub(crate) const FILM: &str = "intro";

impl KopfnussGame {
    /// The show's start: the intro and the walk-in of everyone at the table, then the rounds.
    pub(crate) fn open_show(&mut self, players: &mut [Player], now: ServerTime) {
        if self.cfg.intro_ms <= 0.0 {
            return self.open_rounds(players, now);
        }
        self.entrants = players.iter().filter(|p| p.connected()).map(|p| p.id).collect();
        let walk_from = now + self.cfg.intro_ms;
        // the last one in still gets the whole of their walk, then everyone stands together for a moment
        let walks = self.entrants.len() as f64 * self.cfg.walk_ms;
        self.stage = Stage::Intro { walk_from, ends_at: walk_from + walks + self.cfg.walk_hold_ms };
    }

    pub(crate) fn intro_stage(&self, walk_from: ServerTime, ends_at: ServerTime) -> KopfnussStage {
        KopfnussStage::Intro { film: FILM.into(), order: self.entrants.clone(), walk_from, walk_ms: self.cfg.walk_ms, ends_at }
    }

    pub(crate) fn intro_phone(&self) -> PhoneScreen {
        if self.entrants.is_empty() {
            return unasked();
        }
        PhoneScreen::Wait { title: "Kopfnuss".into(), text: Some("Schaut auf den Fernseher".into()) }
    }

    /// What the TV names the part of the show by: the opening, the practice round, or the running step.
    pub(crate) fn part(&self) -> &'static str {
        match self.stage {
            Stage::Intro { .. } => "Kopfnuss",
            Stage::Practice { .. } | Stage::Announce { practice: true, .. } => "Übungsrunde",
            _ => SHOW.get(self.step).map_or("", |s| s.title),
        }
    }
}

#[cfg(test)]
#[path = "kopfnuss_intro_tests.rs"]
mod tests;
