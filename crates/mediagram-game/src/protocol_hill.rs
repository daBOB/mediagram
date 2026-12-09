//! Wire types of Gipfelsturm, the hill at the end of Kopfnuss.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::protocol::PlayerId;

/// The quiz a Gipfelsturm round plays, drawn by lot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum HillQuiz {
    /// Three items in a row; name the fourth.
    Folge,
    /// A category and four of its members without their vowels; name all four.
    Vokale,
}

/// What a player throws on the hill: it works on the target's climb, not on their phone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum HillPlay {
    /// The target slips a step down at once.
    Ausrutscher,
    /// The target climbs a step less this round.
    Bremsklotz,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HillThrow {
    pub from: PlayerId,
    pub to: PlayerId,
    pub play: HillPlay,
}
