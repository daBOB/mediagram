//! Wire types of the picture rounds (Eulenspiegel, Im Bilde): the TV scene. The phones use the
//! generic choice and wait screens. The answer reaches the TV only with the solution.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::protocol::{PlayerId, ServerTime};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BuzzRoundScene {
    /// The round's name.
    pub title: String,
    /// What the TV asks about the picture.
    pub ask: String,
    pub category: Option<String>,
    /// Where the app serves the picture.
    pub image: String,
    /// 1-based.
    pub round: u8,
    pub rounds: u8,
    /// Whoever plays the picture, in seat order.
    pub seats: Vec<BuzzSeat>,
    pub stage: BuzzRoundStage,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BuzzSeat {
    pub player: PlayerId,
    pub state: BuzzSeatState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum BuzzSeatState {
    Waiting,
    Passed,
    Out,
    Answering,
    Right,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "stage", rename_all = "snake_case")]
#[ts(export)]
pub enum BuzzRoundStage {
    Open { opens_at: ServerTime, closes_at: ServerTime },
    /// `player` answers out loud.
    Floor { player: PlayerId },
    Solution { answer: String, also: Vec<String>, winner: Option<PlayerId> },
    Final,
}
