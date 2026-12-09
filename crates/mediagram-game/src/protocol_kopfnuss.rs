//! Wire types of Kopfnuss: the tricks players send each other and the TV scene.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::protocol::{PlayerId, QuizScene, ServerTime, TvScene};

/// A nuisance one player puts on another player's answer buttons. The phone
/// draws it; the host only says which tricks a phone carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Trick {
    /// The answer buttons swap places every 1.5 s.
    Wechselbad,
    /// The answer texts appear letter by letter.
    Schneckenpost,
    /// The answer texts are mirrored.
    Spiegel,
    /// An answer has to be held for a second to count.
    Kleber,
}

impl Trick {
    pub const ALL: [Trick; 4] = [Self::Wechselbad, Self::Schneckenpost, Self::Spiegel, Self::Kleber];

    pub fn name(self) -> &'static str {
        match self {
            Self::Wechselbad => "Wechselbad",
            Self::Schneckenpost => "Schneckenpost",
            Self::Spiegel => "Spiegel",
            Self::Kleber => "Kleber",
        }
    }

    /// What the victim will suffer, for the pick button.
    pub fn hint(self) -> &'static str {
        match self {
            Self::Wechselbad => "Knöpfe tauschen die Plätze",
            Self::Schneckenpost => "Antworten tröpfeln herein",
            // Short words: a phone button is narrow, and a long one breaks mid-word.
            Self::Spiegel => "Schrift steht verkehrt herum",
            Self::Kleber => "Antwort eine Sekunde halten",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct KopfnussScene {
    /// The show's question number, 1-based, while a vote or its question runs; 0 otherwise.
    pub round: u8,
    /// The show's numbered questions.
    pub rounds: u8,
    /// The name of the show's current step, e.g. "Qual der Wahl" or "Stammpublikum".
    pub part: String,
    /// The step pays double (Stammpublikum).
    pub double: bool,
    pub stage: KopfnussStage,
}

/// One trick sent this round, in the order they land.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TrickHit {
    pub from: PlayerId,
    pub to: PlayerId,
    pub trick: Trick,
    /// The target was full (three tricks) or already carried this one.
    pub bounced: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TrickLoad {
    pub player: PlayerId,
    pub tricks: Vec<Trick>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Climber {
    pub player: PlayerId,
    pub step: u8,
}

/// One player in the standings after a guest round of the show.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ShowRow {
    pub player: PlayerId,
    /// The round's place, for a round that pays by place.
    pub place: Option<u8>,
    /// What the round added to the show's total.
    pub gained: i32,
    pub total: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "stage", rename_all = "snake_case")]
#[ts(export)]
pub enum KopfnussStage {
    /// The film that names the part of the show coming next. `film` is its file name without the
    /// ending; `title` is what a TV that cannot play it shows instead.
    Bumper {
        film: String,
        title: String,
        ends_at: ServerTime,
    },
    /// Phones vote a category and send a trick; votes stay secret.
    Pick {
        categories: Vec<String>,
        done: Vec<PlayerId>,
        closes_at: ServerTime,
    },
    Resolve {
        categories: Vec<String>,
        /// Votes per offered category, same order.
        votes: Vec<u8>,
        chosen: u8,
        hits: Vec<TrickHit>,
        ends_at: ServerTime,
    },
    Question {
        category: String,
        quiz: QuizScene,
        tricks: Vec<TrickLoad>,
        /// The film or series an insider question is about.
        from: Option<String>,
    },
    /// Gipfelsturm: everyone climbs on their own question stream.
    Climb {
        steps: u8,
        climbers: Vec<Climber>,
        ends_at: ServerTime,
    },
    /// The winner on the summit, before the ceremony. Named for the fun fact it once
    /// showed; the TV arena's camera for this moment still carries the name.
    Fact {
        winner: Option<PlayerId>,
        ends_at: ServerTime,
    },
    /// A guest round: the TV draws the guest game's own scene over the show's stage.
    Guest { scene: Box<TvScene> },
    /// What the last round added, and the totals.
    Standings { title: String, rows: Vec<ShowRow>, ends_at: ServerTime },
    /// Step `title` cannot be played tonight, for `reason`.
    Skipped { title: String, reason: String, ends_at: ServerTime },
    /// Players in finishing order: the climb decides, not the points.
    Final { order: Vec<PlayerId> },
}
