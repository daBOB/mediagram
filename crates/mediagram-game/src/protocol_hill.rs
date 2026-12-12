//! Wire types of Gipfelsturm, the hill at the end of Kopfnuss.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::protocol::{BuzzSeat, PlayerId, ServerTime};

/// The quiz a Gipfelsturm round plays, drawn by lot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum HillQuiz {
    /// Three items in a row; name the fourth.
    Folge,
    /// A category and four of its members without their vowels; name all four.
    Vokale,
    /// Four things that have something in common, two of them shown at first; name what connects them.
    Verbindung,
    // The show's own games, two rounds of each: the two question rounds, then the guest rounds.
    QualDerWahl,
    Stammpublikum,
    Preisfrage,
    Grenzfall,
    Eulenspiegel,
    ImBilde,
    DerReiheNach,
    LetztesWort,
    Kritzelei,
    Spruchreif,
    GleichUndGleich,
    PosterRaten,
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

impl HillQuiz {
    pub fn name(self) -> &'static str {
        match self {
            HillQuiz::Folge => "Folge",
            HillQuiz::Vokale => "Vokale",
            HillQuiz::Verbindung => "Verbindung",
            HillQuiz::QualDerWahl => "Qual der Wahl",
            HillQuiz::Stammpublikum => "Stammpublikum",
            HillQuiz::Preisfrage => "Preisfrage",
            HillQuiz::Grenzfall => "Grenzfall",
            HillQuiz::Eulenspiegel => "Eulenspiegel",
            HillQuiz::ImBilde => "Im Bilde",
            HillQuiz::DerReiheNach => "Der Reihe nach",
            HillQuiz::LetztesWort => "Letztes Wort",
            HillQuiz::Kritzelei => "Kritzelei",
            HillQuiz::Spruchreif => "Spruchreif",
            HillQuiz::GleichUndGleich => "Gleich und Gleich",
            HillQuiz::PosterRaten => "Poster-Raten",
        }
    }

    /// A puzzle of the hill's own, played on the pyramid; every other kind is a game of the show.
    pub fn is_puzzle(self) -> bool {
        matches!(self, HillQuiz::Folge | HillQuiz::Vokale | HillQuiz::Verbindung)
    }
}

impl HillPlay {
    pub fn name(self) -> &'static str {
        match self {
            HillPlay::Ausrutscher => "Ausrutscher",
            HillPlay::Bremsklotz => "Bremsklotz",
        }
    }
}

/// What the TV shows of the hill this moment.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "moment", rename_all = "snake_case")]
#[ts(export)]
pub enum HillMoment {
    /// The TV names the quiz drawn by lot; `holders` have a power play in the bag and may throw it.
    Window { closes_at: ServerTime, holders: Vec<PlayerId>, done: Vec<PlayerId> },
    /// Who threw what at whom; `critical` fell back to step 1.
    Thrown { throws: Vec<HillThrow>, critical: Vec<PlayerId>, ends_at: ServerTime },
    Puzzle {
        /// 1-based, of `of`.
        index: u8,
        of: u8,
        /// What a Vokale's four items are.
        category: Option<String>,
        /// The hints so far, or a Vokale's four items without vowels; never one early.
        shown: Vec<String>,
        /// The hint or stage showing, from 0: a right answer now pays 3 − `stage`.
        stage: u8,
        clock: HillClock,
        seats: Vec<BuzzSeat>,
        /// Only once the puzzle is over.
        solution: Option<HillSolution>,
    },
    /// `a` and `b` are level at the top and type an estimate.
    Guess { a: PlayerId, b: PlayerId, question: String, closes_at: ServerTime, sent: Vec<PlayerId> },
    GuessReveal { question: String, answer: String, guesses: Vec<HillGuess>, first: PlayerId, ends_at: ServerTime },
    /// The climbers move: first, then second; nobody when `climbs` is empty.
    Moved { climbs: Vec<HillClimb>, ends_at: ServerTime },
}

/// The countdown of the hint or stage showing.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "clock", rename_all = "snake_case")]
#[ts(export)]
pub enum HillClock {
    Running { ends_at: ServerTime },
    /// Someone has the floor.
    Stopped { left_ms: ServerTime },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HillSolution {
    /// A Folge's fourth item, or a Vokale's four.
    pub answers: Vec<String>,
    /// Why a Folge runs as it does.
    pub rule: Option<String>,
    pub winner: Option<PlayerId>,
    pub points: u8,
}

/// How far a placed player climbs this round.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HillClimb {
    pub player: PlayerId,
    /// Steps up, after the Bremsklötze.
    pub steps: u8,
    /// Bremsklötze on this climb.
    pub braked: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HillGuess {
    pub player: PlayerId,
    /// In hundredths; `None` = nothing sent.
    pub value: Option<u32>,
}

/// A number typed on the phone and sent once: the estimate of one of the two level at the top of the hill, or
/// the stake of a Hot Seat bet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EstimateKeypad {
    pub question: String,
    pub opens_at: ServerTime,
    pub closes_at: ServerTime,
    /// The estimate this player sent, in hundredths, which locks the keypad.
    pub sent: Option<u32>,
    /// The largest number the keypad takes, in hundredths.
    pub max: u32,
    /// The small line under the question: what kind of number this is.
    pub label: String,
    /// What the key that sends it says.
    pub send: String,
}

/// One player's step on the hill.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Climber {
    pub player: PlayerId,
    pub step: u8,
}
