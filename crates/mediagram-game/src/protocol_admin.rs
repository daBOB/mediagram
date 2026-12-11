//! Wire types of the game admin: the player who may correct points after a question.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::protocol::{PlayerId, ServerTime};

/// A player as the admin's lists name them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AdminPlayer {
    pub id: PlayerId,
    pub name: String,
}

/// The leader's choice of admin in the lobby; only the leader's phone gets it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AdminChoice {
    pub admin: PlayerId,
    pub players: Vec<AdminPlayer>,
}

/// One player's points from one question.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AdminAward {
    pub player: PlayerId,
    pub points: i32,
}

/// A finished question the admin may still correct once.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AdminEntry {
    pub id: u32,
    /// "Frage 3", "Zeichnung von Kip".
    pub label: String,
    /// Who got points, as the game gave them.
    pub awards: Vec<AdminAward>,
    /// Who may be given a right answer's points: players who answered wrong, or everyone when nobody got it.
    pub can_give: Vec<PlayerId>,
    /// Set once corrected: what was done. Nothing more can be changed then.
    pub fixed: Option<String>,
}

/// The admin's phone only: the newest questions, newest first, and everyone at the table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AdminSheet {
    pub entries: Vec<AdminEntry>,
    pub players: Vec<AdminPlayer>,
}

/// A correction the TV shows until `until`, so everyone sees what the admin changed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FixNote {
    pub text: String,
    pub until: ServerTime,
}
