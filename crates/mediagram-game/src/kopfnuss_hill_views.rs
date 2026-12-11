//! What the phones and the TV see of Gipfelsturm's hill. A Folge hint reaches the TV only once its time
//! has come and never a phone; the solution reaches the answerer's phone once it is due there, and the
//! TV only when the puzzle is over.

use crate::game::{ViewCtx, name};
use crate::kopfnuss_hill::{Hill, Moment};
use crate::kopfnuss_hill_material::ESTIMATE_MAX;
use crate::kopfnuss_puzzle::{PuzzleRound, PuzzleStage};
use crate::protocol::{AnswerColor, ChoiceOption, Climber, EstimateKeypad, HillQuiz, PhoneScreen, PlayerId, ServerTime};

fn wait(title: impl Into<String>, text: Option<String>) -> PhoneScreen {
    PhoneScreen::Wait { title: title.into(), text }
}

fn choice(prompt: String, options: Vec<ChoiceOption>, opens_at: ServerTime, closes_at: Option<ServerTime>) -> PhoneScreen {
    PhoneScreen::Choice { question: None, prompt: Some(prompt), options, opens_at, closes_at, picked: None, tricks: Vec::new(), numbered: false, status: None }
}

fn keys(labels: impl IntoIterator<Item = String>) -> Vec<ChoiceOption> {
    labels.into_iter().zip(AnswerColor::ALL.iter().cycle()).map(|(label, &color)| ChoiceOption { label, color }).collect()
}

impl Hill {
    pub(crate) fn climbers(&self) -> Vec<Climber> {
        self.steps.iter().map(|(&player, &step)| Climber { player, step }).collect()
    }

    /// What `player`'s climb this round will be, after any Bremsklotz.
    pub(crate) fn gain(&self, player: PlayerId) -> u8 {
        let base = if self.first == Some(player) { 2 } else { u8::from(self.second.contains(&player)) };
        base.saturating_sub(self.brakes.get(&player).copied().unwrap_or(0))
    }

    pub(crate) fn phone(&self, view: &ViewCtx, player: PlayerId) -> PhoneScreen {
        match self.moment {
            Moment::Window { closes_at, .. } => match self.sheets.get(&player) {
                Some(sheet) if !sheet.done() => match sheet.play {
                    None => {
                        let prompt = format!("Dein Power-Play ({} im Beutel)", self.bag.get(&player).copied().unwrap_or(0));
                        choice(prompt, keys(["Ausrutscher".into(), "Bremsklotz".into()]), sheet.step_at, Some(closes_at))
                    }
                    Some(play) => {
                        let targets = keys(sheet.targets.iter().map(|&t| name(view.players, t).to_string()));
                        choice(format!("{}: auf wen?", play.name()), targets, sheet.step_at, Some(closes_at))
                    }
                },
                Some(_) => wait("Geworfen!", Some("Gleich geht's los …".into())),
                None => wait(self.quiz.name(), Some("Kein Power-Play im Beutel".into())),
            },
            Moment::Thrown { .. } => {
                let mut news: Vec<String> = self
                    .throws
                    .iter()
                    .filter(|t| t.to == player)
                    .map(|t| format!("{} wirft {} auf dich.", name(view.players, t.from), t.play.name()))
                    .collect();
                if self.critical.contains(&player) {
                    news.push("Volltreffer: zurück auf Stufe 1!".into());
                }
                let text = if news.is_empty() { "Diesmal trifft dich nichts.".into() } else { news.join(" · ") };
                wait("Power-Plays", Some(text))
            }
            Moment::Puzzle { .. } => self.puzzle.as_ref().map_or_else(|| wait("", None), |p| self.puzzle_phone(p, view, player)),
            Moment::Game | Moment::Back { .. } => wait(self.quiz.name(), None),
            Moment::Guess { a, b, opens_at, closes_at } if player == a || player == b => PhoneScreen::Estimate {
                keypad: EstimateKeypad {
                    question: self.estimate.as_ref().map_or_else(String::new, |e| e.text.clone()),
                    opens_at,
                    closes_at,
                    sent: self.guesses.get(&player).map(|g| g.0),
                    max: ESTIMATE_MAX,
                    label: "Schätzfrage".into(),
                    send: "Tipp abgeben".into(),
                },
            },
            Moment::Guess { a, b, .. } => {
                wait(format!("{} und {} schätzen", name(view.players, a), name(view.players, b)), Some("Gleichstand an der Spitze".into()))
            }
            Moment::GuessReveal { .. } | Moment::Moved { .. } | Moment::Top => {
                let title = match self.gain(player) {
                    0 => "Diesmal kein Schritt".to_string(),
                    1 => "Du steigst 1 Stufe".to_string(),
                    n => format!("Du steigst {n} Stufen"),
                };
                let step = self.steps.get(&player).copied().unwrap_or(0);
                wait(title, Some(format!("Stufe {step} von {}", self.cfg.steps)))
            }
        }
    }

    /// The buzzer of one puzzle, as in Eulenspiegel; the hints are on the TV only.
    fn puzzle_phone(&self, p: &PuzzleRound, view: &ViewCtx, player: PlayerId) -> PhoneScreen {
        if !p.playing.contains(&player) {
            return wait(self.quiz.name(), Some("Bei der nächsten Aufgabe bist du dabei.".into()));
        }
        let answers = p.puzzle.answers.join(", ");
        match p.stage {
            PuzzleStage::Solution { .. } | PuzzleStage::Done => wait("Lösung", Some(answers)),
            _ if p.out.contains(&player) => wait("Daneben", Some("Bei dieser Aufgabe bist du raus.".into())),
            PuzzleStage::Open { since } => {
                let ask = match self.quiz {
                    HillQuiz::Folge => "Was kommt als Nächstes?",
                    HillQuiz::Vokale => "Alle vier nennen!",
                    HillQuiz::Verbindung => "Was verbindet sie?",
                    _ => "",
                };
                choice(ask.into(), vec![ChoiceOption { label: "BUZZ!".into(), color: AnswerColor::Yellow }], since, None)
            }
            PuzzleStage::Floor { player: on, .. } if on != player => wait(format!("{} antwortet", name(view.players, on)), None),
            PuzzleStage::Floor { since, .. } if view.now < since + self.cfg.reveal_ms => {
                wait("Sag deine Antwort!", Some("Gleich siehst du die Lösung.".into()))
            }
            PuzzleStage::Floor { since, .. } => {
                let verdict = vec![
                    ChoiceOption { label: "Richtig".into(), color: AnswerColor::Blue },
                    ChoiceOption { label: "Falsch".into(), color: AnswerColor::Orange },
                ];
                let opens_at = since + self.cfg.reveal_ms;
                choice(format!("Lösung: {answers}"), verdict, opens_at, Some(opens_at + self.cfg.verdict_ms))
            }
        }
    }
}

#[cfg(test)]
#[path = "kopfnuss_hill_views_tests.rs"]
mod tests;
