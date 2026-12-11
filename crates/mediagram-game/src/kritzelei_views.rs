//! What the phones, the TV and the drawing board show for each Kritzelei stage.
//! The word reaches only the board until the reveal.

use crate::game::{ViewCtx, unasked};
use crate::kritzelei::{KritzeleiGame, Stage};
use crate::protocol::{
    BoardPlayer, BoardScreen, Buzz, Clock, KritzeleiScene, KritzeleiStage, PhoneScreen, PlayerId, ServerTime, Tone, TvScene,
};
use crate::room_seats::Player;

fn board_player(p: &Player) -> BoardPlayer {
    BoardPlayer { id: p.id, name: p.name.clone(), color: p.color.into(), avatar: p.avatar.map(Into::into) }
}

/// A countdown of `total_ms` that runs out at `ends_at`.
fn countdown(ends_at: ServerTime, total_ms: f64) -> Clock {
    Clock { ends_at: Some(ends_at), left_ms: total_ms, total_ms }
}

fn name_of(view: &ViewCtx, id: PlayerId) -> String {
    view.players.iter().find(|p| p.id == id).map_or_else(String::new, |p| p.name.clone())
}

impl KritzeleiGame {
    /// Who got it, as the reveal says it on every surface.
    fn verdict(&self, view: &ViewCtx, guesser: Option<PlayerId>) -> String {
        guesser.map_or_else(|| "Niemand hat's erraten".into(), |g| format!("{} hat's erraten", name_of(view, g)))
    }

    /// The clock beside the who-got-it list: the turn's standing clock, or the seconds left once the time is up.
    fn list_clock(&self, closes_at: Option<ServerTime>) -> Clock {
        closes_at.map_or_else(|| self.clock.wire(self.cfg.draw_ms), |at| countdown(at, self.cfg.grace_ms))
    }

    fn drawer_view(&self, view: &ViewCtx) -> BoardPlayer {
        let id = self.drawer();
        view.players.iter().find(|p| p.id == id).map_or_else(
            || BoardPlayer { id, name: String::new(), color: String::new(), avatar: None },
            board_player,
        )
    }

    pub(crate) fn phone_view(&self, view: &ViewCtx, player: PlayerId) -> PhoneScreen {
        let drawer = self.drawer();
        match self.stage {
            Stage::Handover | Stage::Look { .. } | Stage::Drawing | Stage::Picking { .. } if player == drawer => {
                PhoneScreen::Wait { title: "Du zeichnest – hol dir das Zeichenbrett".into(), text: None }
            }
            Stage::Handover | Stage::Look { .. } | Stage::Drawing | Stage::Picking { .. } => PhoneScreen::Wait {
                title: "Rate laut!".into(),
                text: Some(format!("{} zeichnet.", name_of(view, drawer))),
            },
            Stage::Reveal { guesser, .. } => {
                let line = self.verdict(view, guesser);
                let word = self.word().to_string();
                if guesser == Some(player) {
                    return PhoneScreen::Outcome {
                        title: "Richtig!".into(), text: Some(word), tone: Tone::Good, points: self.cfg.guesser_points,
                        keys: vec![], show_score: true,
                    };
                }
                let (tone, points) = if player == drawer && guesser.is_some() {
                    (Tone::Good, self.cfg.drawer_points)
                } else {
                    (Tone::Neutral, 0)
                };
                PhoneScreen::Outcome { title: word, text: Some(line), tone, points, keys: vec![], show_score: true }
            }
            Stage::Final => unasked(),
        }
    }

    pub(crate) fn buzz(&self, player: PlayerId) -> Option<Buzz> {
        match self.stage {
            Stage::Handover | Stage::Look { .. } | Stage::Drawing | Stage::Picking { .. } if player == self.drawer() => Some(Buzz::Turn),
            Stage::Reveal { guesser, .. } if guesser == Some(player) => Some(Buzz::Accepted),
            _ => None,
        }
    }

    /// The word only from the reveal on.
    pub(crate) fn tv_view(&self, _view: &ViewCtx) -> TvScene {
        let total = self.cfg.draw_ms;
        let stage = match self.stage {
            Stage::Handover => KritzeleiStage::Handover,
            Stage::Look { starts_at } => KritzeleiStage::Look { clock: countdown(starts_at, self.cfg.look_ms) },
            Stage::Drawing => KritzeleiStage::Drawing { clock: self.clock.wire(total) },
            Stage::Picking { closes_at } => KritzeleiStage::Picking { clock: self.list_clock(closes_at) },
            Stage::Reveal { guesser, ends_at } => KritzeleiStage::Reveal { word: self.word().into(), guesser, ends_at },
            Stage::Final => KritzeleiStage::Final,
        };
        let scene = KritzeleiScene {
            turn: self.index as u32 + 1,
            turns: self.turns.len() as u32,
            drawer: self.drawer(),
            board: self.board_present,
            topic: self.topic.map(Into::into),
            stage,
        };
        TvScene::Kritzelei { scene }
    }

    pub(crate) fn board_view(&self, view: &ViewCtx) -> BoardScreen {
        let turn = self.index as u32 + 1;
        let wait = |title: &str, text: Option<String>| BoardScreen::Wait { title: title.into(), text, can_leave: false };
        match self.stage {
            Stage::Handover => BoardScreen::Handover { turn, drawer: self.drawer_view(view) },
            Stage::Look { starts_at } => BoardScreen::Look {
                turn, drawer: self.drawer_view(view), word: self.word().into(), clock: countdown(starts_at, self.cfg.look_ms),
            },
            Stage::Drawing => BoardScreen::Drawing {
                turn, drawer: self.drawer_view(view), word: self.word().into(), clock: self.clock.wire(self.cfg.draw_ms),
            },
            Stage::Picking { closes_at } => BoardScreen::Picking {
                turn,
                drawer: self.drawer_view(view),
                word: self.word().into(),
                clock: self.list_clock(closes_at),
                guessers: view.players.iter().filter(|p| p.id != self.drawer()).map(board_player).collect(),
                can_go_back: self.clock.left(view.now) > 0.0,
            },
            Stage::Reveal { guesser, .. } => wait(self.word(), Some(self.verdict(view, guesser))),
            Stage::Final => wait("Spiel vorbei", Some("Die Siegerehrung läuft auf dem Fernseher.".into())),
        }
    }
}

#[cfg(test)]
#[path = "kritzelei_views_tests.rs"]
mod tests;
