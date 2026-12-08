//! Wire types of the tap set games (Gleich und Gleich, Der Reihe nach): the TV scene and
//! the phone's screen. Until the solution stage nothing a phone gets tells right from wrong,
//! and nothing the TV gets tells what a player tapped.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::protocol::{PlayerId, ServerTime};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TapSetScene {
    /// The round's name.
    pub title: String,
    /// What the players are asked to do.
    pub task: String,
    /// 1-based.
    pub round: u8,
    pub rounds: u8,
    /// Gleich und Gleich's two topics, left and right; none in Der Reihe nach.
    pub topics: Option<[String; 2]>,
    pub stage: TapSetStage,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "stage", rename_all = "snake_case")]
#[ts(export)]
pub enum TapSetStage {
    /// The phones open at `opens_at`.
    Announce { opens_at: ServerTime },
    /// Who plays and who is done, never what anyone tapped.
    Play { opens_at: ServerTime, closes_at: ServerTime, playing: Vec<PlayerId>, done: Vec<PlayerId> },
    Solution { solution: TapSetSolution },
    /// The rows shown so far, fewest right first; `of` rows in all.
    Scores { solution: TapSetSolution, rows: Vec<TapSetRow>, of: u8 },
    Final,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum TapSetSolution {
    /// Each topic's names, left then right.
    Topics { names: [Vec<String>; 2] },
    /// The items in the right order.
    Order { items: Vec<TapSetItem> },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TapSetItem {
    pub text: String,
    /// What the reveal adds, an event's year; empty for the part of a sentence.
    pub note: String,
}

/// One player's result of a set.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TapSetRow {
    pub player: PlayerId,
    /// How many of the set's `of` entries count.
    pub right: u8,
    pub of: u8,
    pub points: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "view", rename_all = "snake_case")]
#[ts(export)]
pub enum TapSetPhone {
    /// Nothing to tap: before a set, after the last tap, the player's own result.
    Wait { title: String, text: String },
    /// One name and a key per topic. `step` names are placed already.
    Topics {
        title: String,
        task: String,
        opens_at: ServerTime,
        closes_at: ServerTime,
        step: u8,
        of: u8,
        name: String,
        topics: [String; 2],
    },
    /// Every item in this player's order; `taken[slot]` is the number that slot was given, from 1.
    Order {
        title: String,
        task: String,
        opens_at: ServerTime,
        closes_at: ServerTime,
        step: u8,
        of: u8,
        items: Vec<String>,
        taken: Vec<Option<u8>>,
    },
}
