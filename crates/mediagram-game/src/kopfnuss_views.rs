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
            Stage::Announce { practice, .. } => PhoneScreen::HowTo {
                title: self.announced_title(practice),
                game: self.step_game().filter(|_| !practice),
                understood: self.understood.contains(&player),
            },
            Stage::Pick { closes_at } => {
                let Some(sheet) = self.sheets.get(&player) else {
                    return PhoneScreen::Wait { title: "Gleich geht's weiter".into(), text: None };
                };
                let (prompt, options) = match sheet.step() {
                    Step::Vote => ("Welche Kategorie?".to_string(), buttons(self.categories.iter().cloned())),
                    Step::Throw => (
                        "Power-Play werfen?".to_string(),
                        buttons(sheet.bag.iter().map(|p| p.name().to_string()).chain(["Nicht werfen".to_string()])),
                    ),
                    Step::Target => (
                        sheet.play().map_or_else(String::new, |p| format!("{}: {}. Auf wen?", p.name(), p.hint())),
                        buttons(sheet.targets.iter().map(|&t| name(view.players, t).to_string())),
                    ),
                    Step::Done => {
                        return PhoneScreen::Wait { title: "Erledigt!".into(), text: Some("Gleich wird ausgezählt …".into()) };
                    }
                };
                PhoneScreen::Choice {
                    question: None,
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
                    PhoneScreen::Choice { question, options, opens_at, closes_at, picked, numbered, status, .. } => {
                        PhoneScreen::Choice {
                            question,
                            prompt: Some(format!("{} · Frage {}", SHOW[self.step].title, self.asked + 1)),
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
            Stage::Guest | Stage::HotSeat | Stage::Standings { .. } | Stage::Skipped { .. } => self.show_phone(view, player),
            Stage::Final => unasked(),
        }
    }

    /// The right action on `player`'s screen, for the simulation's bots.
    pub(crate) fn answer_for_sim(&self, view: &ViewCtx, player: PlayerId) -> Option<crate::sim_answer::SimAnswer> {
        use crate::game::Game as _;
        use crate::sim_answer::SimAnswer;
        match self.stage {
            // Every practice item's first answer is the right one, and any answer passes.
            Stage::Practice { .. } | Stage::Announce { .. } => Some(SimAnswer::Key(0)),
            Stage::Question => self.quiz.as_ref()?.sim_answer(view, player),
            Stage::Guest => self.guest.as_ref()?.game.sim_answer(view, player),
            Stage::Hill => {
                let hill = self.hill.as_ref()?;
                let crate::kopfnuss_hill::Moment::Guess { a, b, .. } = hill.moment else { return None };
                [a, b].contains(&player).then(|| SimAnswer::Hundredths(hill.estimate.as_ref().map_or(0, |e| e.hundredths)))
            }
            _ => None,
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
        news.join(" · ")
    }

    pub(crate) fn tv_view(&self, view: &ViewCtx) -> TvScene {
        let in_rounds = matches!(self.stage, Stage::Pick { .. } | Stage::Resolve { .. } | Stage::Question);
        let stage = match self.stage {
            Stage::Practice { index, ends_at } => self.practice_stage(index, ends_at),
            Stage::Bumper { step, ends_at } => {
                KopfnussStage::Bumper { film: SHOW[step].film.into(), title: SHOW[step].title.into(), ends_at }
            }
            Stage::Announce { at_least, ends_at, practice } => KopfnussStage::Announce {
                title: self.announced_title(practice),
                game: self.step_game().filter(|_| !practice),
                again: !practice && SHOW[..self.step].iter().any(|s| s.title == SHOW[self.step].title),
                understood: view.players.iter().filter(|p| self.understood.contains(&p.id)).map(|p| p.id).collect(),
                at_least,
                ends_at,
            },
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
            Stage::Guest | Stage::HotSeat | Stage::Standings { .. } | Stage::Skipped { .. } => self.show_stage(view),
            Stage::Final => KopfnussStage::Final { order: self.order.clone() },
        };
        let show = (if in_rounds { question_number(self.step, self.asked).unwrap_or(0) } else { 0 }, QUESTIONS);
        let (round, rounds) = self.hill_question(&stage).unwrap_or(show);
        let practising = matches!(self.stage, Stage::Practice { .. } | Stage::Announce { practice: true, .. });
        let part = if practising { "Übungsrunde" } else { SHOW.get(self.step).map_or("", |s| s.title) };
        let scene = KopfnussScene { round, rounds, part: part.into(), drawn: self.hill_drawn(), double: self.insider(), stage };
        TvScene::Kopfnuss { scene }
    }
}
