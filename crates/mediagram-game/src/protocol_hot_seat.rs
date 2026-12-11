//! Wire types of the Hot Seat, the round of Kopfnuss where one player answers alone against the clock and
//! the others bet a part of their points on how many answers will be right.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::protocol::{PlayerId, QuizQuestionView, ServerTime};

/// One question the seat answered, as the TV lists it once the time is up.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HotSeatAnswer {
    pub text: String,
    /// The right answer.
    pub answer: String,
    pub right: bool,
}

/// One player's bet, shown only after the answers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HotSeatBet {
    pub player: PlayerId,
    /// The bet in words: "3 bis 4".
    pub range: String,
    pub stake: i32,
    /// Won: the stake comes on top. Lost: it is gone.
    pub won: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "moment", rename_all = "snake_case")]
#[ts(export)]
pub enum HotSeatMoment {
    /// The others bet on how many the seat will get right; `done` have placed theirs. What they bet stays secret.
    Bets {
        closes_at: ServerTime,
        ranges: Vec<String>,
        done: Vec<PlayerId>,
    },
    /// The seat answers as many questions as the time allows. Nobody is told yet which were right. `question` is
    /// the one on the seat's phone, None once the category has run out.
    Run {
        opens_at: ServerTime,
        closes_at: ServerTime,
        question: Option<QuizQuestionView>,
        answered: u8,
    },
    /// Time is up: which answers were right, and what the seat earned.
    Resolve {
        answers: Vec<HotSeatAnswer>,
        right: u8,
        earned: i32,
        ends_at: ServerTime,
    },
    /// Who bet what, and who won.
    Payout {
        bets: Vec<HotSeatBet>,
        right: u8,
        ends_at: ServerTime,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HotSeatScene {
    /// Who sits.
    pub seat: PlayerId,
    /// Which seat of the round this is, from 1, of `of`.
    pub index: u8,
    pub of: u8,
    pub category: String,
    pub moment: HotSeatMoment,
}
