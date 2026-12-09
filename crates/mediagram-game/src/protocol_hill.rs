//! Wire types of Gipfelsturm, the hill at the end of Kopfnuss.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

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
