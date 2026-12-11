//! What the phones and the TV see of the Hot Seat. Which answers were right reaches nobody before the seat's
//! time is up, the seat's own phone included; what a player bet reaches the TV only after the answers.

use crate::game::{ViewCtx, name};
use crate::kopfnuss_hot_seat::{Bet, HotSeat, Moment, RANGES, range_name};
use crate::protocol::{
    EstimateKeypad,
    AnswerColor, ChoiceOption, HotSeatAnswer, HotSeatBet, HotSeatMoment, HotSeatScene, PhoneScreen, PlayerId, QuizQuestionView, ServerTime,
};

fn wait(title: impl Into<String>, text: impl Into<String>) -> PhoneScreen {
    PhoneScreen::Wait { title: title.into(), text: Some(text.into()) }
}

fn keys(labels: impl IntoIterator<Item = String>) -> Vec<ChoiceOption> {
    labels.into_iter().zip(AnswerColor::ALL.iter().cycle()).map(|(label, &color)| ChoiceOption { label, color }).collect()
}

fn choice(prompt: String, question: Option<String>, options: Vec<ChoiceOption>, opens_at: ServerTime, closes_at: ServerTime) -> PhoneScreen {
    PhoneScreen::Choice {
        question,
        prompt: Some(prompt),
        options,
        opens_at,
        closes_at: Some(closes_at),
        picked: None,
        tricks: Vec::new(),
        numbered: false,
        status: None,
    }
}

impl HotSeat {
    /// The TV's picture of the seat now sitting; None once the round is over.
    pub(crate) fn scene(&self) -> Option<HotSeatScene> {
        let moment = match self.moment {
            Moment::Bets { closes_at } => HotSeatMoment::Bets {
                closes_at,
                ranges: (0..RANGES.len() as u8).map(range_name).collect(),
                done: self.bets.iter().filter(|(_, b)| b.done()).map(|(&p, _)| p).collect(),
            },
            Moment::Run { opens_at, closes_at } => HotSeatMoment::Run {
                opens_at,
                closes_at,
                question: self.asked.last().filter(|a| a.choice.is_none()).map(|a| QuizQuestionView {
                    category: a.question.category.clone(),
                    text: a.question.text.clone(),
                    options: a.options.clone(),
                    image: a.question.image.clone(),
                }),
                answered: self.asked.iter().filter(|a| a.choice.is_some()).count() as u8,
            },
            Moment::Resolve { ends_at } => HotSeatMoment::Resolve {
                answers: self
                    .asked
                    .iter()
                    .filter(|a| a.choice.is_some())
                    .map(|a| HotSeatAnswer { text: a.question.text.clone(), answer: a.question.correct.clone(), right: a.right() })
                    .collect(),
                right: self.right(),
                earned: self.earned(),
                ends_at,
            },
            Moment::Payout { ends_at } => HotSeatMoment::Payout {
                bets: self.bets.iter().filter_map(|(&player, b)| self.shown(player, b)).collect(),
                right: self.right(),
                ends_at,
            },
            Moment::Done => return None,
        };
        Some(HotSeatScene { seat: self.seat()?, index: self.at as u8 + 1, of: self.order.len() as u8, category: self.category().into(), moment })
    }

    /// A placed bet as the TV shows it; a player who placed none is not listed.
    fn shown(&self, player: PlayerId, bet: &Bet) -> Option<HotSeatBet> {
        Some(HotSeatBet { player, range: range_name(bet.range?), stake: bet.stake?, won: bet.won(self.right())? })
    }

    /// What a bettor reads while the seat answers and until the bets are shown: their own bet, which only
    /// their phone knows; without one, where to look.
    fn tip(&self, player: PlayerId) -> String {
        match self.bets.get(&player).and_then(|b| Some((b.range?, b.stake?))) {
            Some((range, stake)) => format!("Dein Tipp: {} · {stake} Punkte", range_name(range)),
            None => "Schaut auf den Fernseher".into(),
        }
    }

    pub(crate) fn phone(&self, view: &ViewCtx, player: PlayerId) -> PhoneScreen {
        let Some(seat) = self.seat() else { return wait("Hot Seat", "Gleich geht's weiter") };
        let (sits, who) = (player == seat, name(view.players, seat));
        match self.moment {
            Moment::Bets { .. } if sits => wait("Du sitzt auf dem Hot Seat", format!("Deine Kategorie: {}. Die anderen wetten auf dich.", self.category())),
            Moment::Bets { closes_at } => match self.bets.get(&player) {
                None => wait("Hot Seat", "Du bist beim nächsten Platz dabei."),
                Some(bet) if bet.max <= 0 => wait("Hot Seat", "Ohne Punkte keine Wette."),
                Some(bet) => match (bet.range, bet.stake) {
                    (None, _) => choice(
                        format!("{who} · {}", self.category()),
                        Some(format!("Wie viele schafft {who}?")),
                        keys((0..RANGES.len() as u8).map(range_name)),
                        bet.step_at,
                        closes_at,
                    ),
                    (Some(range), None) => PhoneScreen::Estimate {
                        keypad: EstimateKeypad {
                            question: format!("Dein Tipp: {} – wie viel setzt du?", range_name(range)),
                            opens_at: bet.step_at,
                            closes_at,
                            sent: None,
                            max: bet.max.unsigned_abs() * 100,
                            label: format!("Du hast {} Punkte", bet.max),
                            send: "Einsatz setzen".into(),
                        },
                    },
                    (Some(range), Some(stake)) => wait("Wette steht", format!("{} · {stake} Punkte", range_name(range))),
                },
            },
            Moment::Run { opens_at, closes_at } if sits => match self.asked.last().filter(|a| a.choice.is_none()) {
                Some(a) => choice(self.category().into(), Some(a.question.text.clone()), keys(a.options.iter().cloned()), opens_at, closes_at),
                None => wait("Hot Seat", "Keine Fragen mehr in dieser Kategorie."),
            },
            Moment::Run { .. } => wait(format!("{who} sitzt"), self.tip(player)),
            Moment::Resolve { .. } if sits => wait("Zeit um!", format!("{} richtig · +{} Punkte", self.right(), self.earned())),
            Moment::Resolve { .. } => wait("Zeit um!", self.tip(player)),
            Moment::Payout { .. } => match self.bets.get(&player).and_then(|b| Some((b.won(self.right())?, b.stake?))) {
                Some((true, stake)) => wait("Gewonnen!", format!("+{stake} Punkte")),
                Some((false, stake)) => wait("Verloren", format!("−{stake} Punkte")),
                None => wait("Hot Seat", "Schaut auf den Fernseher"),
            },
            Moment::Done => wait("Hot Seat", "Gleich geht's weiter"),
        }
    }
}
