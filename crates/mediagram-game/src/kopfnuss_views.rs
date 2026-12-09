//! What the phones and the TV show for each Kopfnuss stage.

use crate::game::{ViewCtx, name, unasked};
use crate::kopfnuss::{KopfnussGame, Stage};
use crate::kopfnuss_picks::Step;
use crate::kopfnuss_power::thrown;
use crate::kopfnuss_show::{QUESTIONS, SHOW, question_number};
use crate::protocol::{
    AnswerColor, ChoiceOption, KopfnussScene, KopfnussStage, PhoneScreen, PlayerId, TvScene,
};
use crate::room_seats::Player;

/// Buttons in the answer colors, repeating them past four.
fn buttons(labels: impl IntoIterator<Item = String>) -> Vec<ChoiceOption> {
    labels.into_iter().zip(AnswerColor::ALL.iter().cycle()).map(|(label, &color)| ChoiceOption { label, color }).collect()
}

impl KopfnussGame {
    pub(crate) fn phone_view(&self, view: &ViewCtx, player: PlayerId) -> PhoneScreen {
        match self.stage {
            Stage::Practice { index, ends_at } => self.practice_phone(player, index, ends_at),
            Stage::Bumper { step, .. } => {
                PhoneScreen::Wait { title: SHOW[step].title.into(), text: Some("Schaut auf den Fernseher".into()) }
            }
            Stage::Pick { closes_at } => {
                let Some(sheet) = self.sheets.get(&player) else {
                    return PhoneScreen::Wait { title: "Gleich geht's weiter".into(), text: None };
                };
                let (prompt, options) = match sheet.step() {
                    Step::Vote => ("Welche Kategorie?".to_string(), buttons(self.categories.iter().cloned())),
                    // A full bag offers no "Behalten": a key that does nothing would lock the phone's one tap.
                    Step::Target => (
                        match sheet.bag_full {
                            true => format!("{}: {}. Auf wen? (Beutel voll)", sheet.play.name(), sheet.play.hint()),
                            false => format!(
                                "{}: {}. Auf wen? (Beutel: {} von {})",
                                sheet.play.name(),
                                sheet.play.hint(),
                                self.bag.get(&player).copied().unwrap_or(0),
                                self.cfg.bag_max
                            ),
                        },
                        buttons(
                            sheet.targets.iter().map(|&t| name(view.players, t).to_string())
                                .chain((!sheet.bag_full).then(|| "Behalten".to_string())),
                        ),
                    ),
                    Step::Done => {
                        return PhoneScreen::Wait { title: "Erledigt!".into(), text: Some("Gleich wird ausgezählt …".into()) };
                    }
                };
                PhoneScreen::Choice {
                    prompt: Some(prompt),
                    options,
                    opens_at: sheet.step_at,
                    closes_at: Some(closes_at),
                    picked: None,
                    tricks: vec![],
                    numbered: false,
                    status: None,
                }
            }
            Stage::Resolve { .. } => PhoneScreen::Wait {
                title: self.categories.get(usize::from(self.chosen)).cloned().unwrap_or_default(),
                text: Some(self.power_news(view.players, player)),
            },
            Stage::Question => {
                let Some(quiz) = &self.quiz else { return PhoneScreen::Wait { title: String::new(), text: None } };
                match quiz.phone_view(player) {
                    PhoneScreen::Choice { prompt, options, opens_at, closes_at, picked, numbered, status, .. } => {
                        PhoneScreen::Choice {
                            prompt,
                            options,
                            opens_at,
                            closes_at,
                            picked,
                            tricks: self.loads(player),
                            numbered,
                            status,
                        }
                    }
                    other => other,
                }
            }
            Stage::Hill => match &self.hill {
                Some(hill) => hill.phone(view, player),
                None => PhoneScreen::Wait { title: String::new(), text: None },
            },
            Stage::Summit { .. } => {
                let winner = self.order.first().copied();
                let title = if winner == Some(player) {
                    "Du hast den Gipfel erreicht!".to_string()
                } else {
                    format!("{} hat den Gipfel erreicht", winner.map_or("", |w| name(view.players, w)))
                };
                PhoneScreen::Wait { title, text: None }
            }
            Stage::Guest | Stage::Standings { .. } | Stage::Skipped { .. } => self.show_phone(view, player),
            Stage::Final => unasked(),
        }
    }

    /// What hit `player` this vote, and which pairs cancelled on their phone. Only this phone hears of a cancel.
    fn power_news(&self, players: &[Player], player: PlayerId) -> String {
        let mut news: Vec<String> = self
            .hits
            .iter()
            .filter(|h| h.to == player)
            .map(|h| format!("{} wirft {} auf dich.", name(players, h.from), h.play.name()))
            .collect();
        for (a, b) in self.landed.cancelled.get(&player).into_iter().flatten() {
            news.push(format!("{} und {} heben sich auf.", a.name(), b.name()));
        }
        if news.is_empty() {
            news.push("Diesmal trifft dich nichts.".into());
        }
        if self.sheets.get(&player).is_some_and(|s| s.kept) {
            news.push(format!("Behalten: {} im Beutel.", self.bag.get(&player).copied().unwrap_or(0)));
        }
        news.join(" · ")
    }

    pub(crate) fn tv_view(&self, view: &ViewCtx) -> TvScene {
        let in_rounds = matches!(self.stage, Stage::Pick { .. } | Stage::Resolve { .. } | Stage::Question);
        let stage = match self.stage {
            Stage::Practice { index, ends_at } => self.practice_stage(index, ends_at),
            Stage::Bumper { step, ends_at } => {
                KopfnussStage::Bumper { film: SHOW[step].film.into(), title: SHOW[step].title.into(), ends_at }
            }
            Stage::Pick { closes_at } => KopfnussStage::Pick {
                categories: self.categories.clone(),
                done: view
                    .players
                    .iter()
                    .filter(|p| self.sheets.get(&p.id).is_some_and(|s| s.step() == Step::Done))
                    .map(|p| p.id)
                    .collect(),
                closes_at,
            },
            Stage::Resolve { ends_at } => KopfnussStage::Resolve {
                categories: self.categories.clone(),
                votes: self.votes.clone(),
                chosen: self.chosen,
                hits: self.hits.clone(),
                ends_at,
            },
            Stage::Question => match self.quiz.as_ref().map(|q| q.tv_view()) {
                Some(TvScene::Quiz { scene }) => KopfnussStage::Question {
                    category: self.categories.get(usize::from(self.chosen)).cloned().unwrap_or_default(),
                    quiz: scene,
                    thrown: thrown(&self.hits),
                    from: self.from.clone(),
                },
                _ => KopfnussStage::Final { order: self.order.clone() },
            },
            Stage::Hill => match &self.hill {
                Some(h) => KopfnussStage::Hill {
                    steps: h.cfg.steps,
                    climbers: h.climbers(),
                    round: h.round,
                    quiz: h.quiz,
                    moment: h.scene(view.now),
                },
                None => KopfnussStage::Final { order: self.order.clone() },
            },
            Stage::Summit { ends_at } => {
                KopfnussStage::Fact { winner: self.order.first().copied(), ends_at }
            }
            Stage::Guest | Stage::Standings { .. } | Stage::Skipped { .. } => self.show_stage(view),
            Stage::Final => KopfnussStage::Final { order: self.order.clone() },
        };
        let scene = KopfnussScene {
            round: if in_rounds { question_number(self.step, self.asked).unwrap_or(0) } else { 0 },
            rounds: QUESTIONS,
            part: if matches!(self.stage, Stage::Practice { .. }) { "Übungsrunde" } else { SHOW.get(self.step).map_or("", |s| s.title) }.into(),
            double: self.insider(),
            stage,
        };
        TvScene::Kopfnuss { scene }
    }
}
