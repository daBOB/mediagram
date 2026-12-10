//! What the phones and the TV see of a buzzer round. The answer reaches the answerer's phone only once
//! the solution is due there, and the TV only with the solution.

use crate::buzz_round::{BuzzRoundGame, Stage};
use crate::game::{ActionError, Game, GameCtx, ViewCtx, name};
use crate::protocol::{
    Action, AnswerColor, BuzzRoundScene, BuzzRoundStage, BuzzSeat, BuzzSeatState, ChoiceOption, PhoneScreen, PlayerId,
    Ranking, TvScene,
};
use crate::room_seats::Player;

fn wait(title: impl Into<String>, text: Option<&str>) -> PhoneScreen {
    PhoneScreen::Wait { title: title.into(), text: text.map(Into::into) }
}

fn keys(labels: [(&str, AnswerColor); 2]) -> Vec<ChoiceOption> {
    labels.into_iter().map(|(label, color)| ChoiceOption { label: label.into(), color }).collect()
}

impl BuzzRoundGame {
    pub(crate) fn phone(&self, view: &ViewCtx, player: PlayerId) -> PhoneScreen {
        let Some(picture) = self.picture() else { return wait("", None) };
        if !self.playing.contains(&player) {
            return wait(format!("{} läuft", self.title), Some("Beim nächsten Bild bist du dabei."));
        }
        match self.stage {
            Stage::Final => wait("", None),
            Stage::Solution { .. } => wait("Lösung", Some(&picture.answer)),
            _ if self.out.contains(&player) => wait("Daneben", Some("Bei diesem Bild bist du raus.")),
            _ if self.passed.contains(&player) => wait("Gepasst", Some("Warte auf die anderen.")),
            Stage::Open { opens_at, closes_at } => PhoneScreen::Choice {
                question: None,
                prompt: Some(picture.ask.clone()),
                options: keys([("BUZZ!", AnswerColor::Yellow), ("Passe", AnswerColor::Blue)]),
                opens_at,
                closes_at: Some(closes_at),
                picked: None,
                tricks: Vec::new(),
                numbered: false,
                status: None,
            },
            Stage::Floor { player: on, .. } if on != player => wait(format!("{} antwortet", name(view.players, on)), None),
            Stage::Floor { since, .. } if view.now < since + self.cfg.reveal_ms => {
                wait("Sag deine Antwort!", Some("Gleich siehst du die Lösung."))
            }
            Stage::Floor { since, .. } => {
                let also = if picture.also.is_empty() { String::new() } else { format!(" (auch: {})", picture.also.join(", ")) };
                let opens_at = since + self.cfg.reveal_ms;
                PhoneScreen::Choice {
                    question: None,
                    prompt: Some(format!("Lösung: {}{also}", picture.answer)),
                    options: keys([("Richtig", AnswerColor::Blue), ("Falsch", AnswerColor::Orange)]),
                    opens_at,
                    closes_at: Some(opens_at + self.cfg.verdict_ms),
                    picked: None,
                    tricks: Vec::new(),
                    numbered: false,
                    status: None,
                }
            }
        }
    }

    fn seat(&self, player: PlayerId) -> BuzzSeatState {
        match self.stage {
            Stage::Floor { player: on, .. } if on == player => BuzzSeatState::Answering,
            Stage::Solution { winner: Some(w), .. } if w == player => BuzzSeatState::Right,
            _ if self.out.contains(&player) => BuzzSeatState::Out,
            _ if self.passed.contains(&player) => BuzzSeatState::Passed,
            _ => BuzzSeatState::Waiting,
        }
    }

    pub(crate) fn scene(&self) -> BuzzRoundScene {
        let picture = self.picture().or(self.pictures.last());
        let stage = match self.stage {
            Stage::Open { opens_at, closes_at } => BuzzRoundStage::Open { opens_at, closes_at },
            Stage::Floor { player, .. } => BuzzRoundStage::Floor { player },
            Stage::Solution { winner, .. } => BuzzRoundStage::Solution {
                answer: picture.map_or_else(String::new, |p| p.answer.clone()),
                also: picture.map_or_else(Vec::new, |p| p.also.clone()),
                winner,
            },
            Stage::Final => BuzzRoundStage::Final,
        };
        BuzzRoundScene {
            title: self.title.into(),
            ask: picture.map_or_else(String::new, |p| p.ask.clone()),
            category: picture.and_then(|p| p.category.clone()),
            image: picture.map_or_else(String::new, |p| p.image.clone()),
            round: (self.index + 1).min(self.pictures.len()) as u8,
            rounds: self.pictures.len() as u8,
            seats: self.playing.iter().map(|&player| BuzzSeat { player, state: self.seat(player) }).collect(),
            stage,
        }
    }
}

impl Game for BuzzRoundGame {
    fn on_action(&mut self, ctx: &mut GameCtx, player: PlayerId, action: &Action) -> Result<(), ActionError> {
        let Action::Choose { index, .. } = *action else { return Err(ActionError::Ignored) };
        self.tap(ctx.players, player, index, ctx.now)
    }

    fn on_tick(&mut self, ctx: &mut GameCtx) {
        self.tick(ctx.players, ctx.now);
    }

    fn phone_screen(&self, view: &ViewCtx, player: PlayerId) -> PhoneScreen {
        self.phone(view, player)
    }

    fn tv_scene(&self, _view: &ViewCtx) -> TvScene {
        TvScene::BuzzRound { scene: self.scene() }
    }

    fn ranking(&self, players: &[Player]) -> Option<Ranking> {
        self.final_ranking(players)
    }
}

#[cfg(test)]
#[path = "buzz_round_views_tests.rs"]
mod tests;
