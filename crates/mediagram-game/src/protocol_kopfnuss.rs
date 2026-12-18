//! Wire types of Kopfnuss: the power plays players throw at each other and the TV scene.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::protocol::{GameKind, HotSeatScene, HillMoment, HillQuiz, PlayerId, QuizScene, ServerTime, TvScene};

/// What one player throws at another before a question: it gets in the way of the target's finger on
/// their answer buttons. The phone draws it; the host says which a phone carries and how strongly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum PowerPlay {
    /// One sheet of frost over the buttons; rubbing wipes it, and it stays wiped.
    Eiszeit,
    /// Green slime over the buttons; rubbing wipes it, but it flows back.
    Glibber,
    /// Ropes knotted around each button; a swipe cuts them.
    Verschnuert,
    /// One fire that grows until the buttons are burnt down and can no longer be tapped.
    Lauffeuer,
    /// The screen goes black and the buttons move; the finger is a flashlight.
    Lichtkegel,
}

impl PowerPlay {
    pub const ALL: [PowerPlay; 5] = [Self::Eiszeit, Self::Glibber, Self::Verschnuert, Self::Lauffeuer, Self::Lichtkegel];

    pub fn name(self) -> &'static str {
        match self {
            Self::Eiszeit => "Eiszeit",
            Self::Glibber => "Glibber",
            Self::Verschnuert => "Verschnürt",
            Self::Lauffeuer => "Lauffeuer",
            Self::Lichtkegel => "Lichtkegel",
        }
    }

    /// What the target will suffer, for the vote's prompt. Short: a phone line is narrow.
    pub fn hint(self) -> &'static str {
        match self {
            Self::Eiszeit => "Eis auf jedem Knopf",
            Self::Glibber => "Schleim, der zurückfließt",
            Self::Verschnuert => "Seile um jeden Knopf",
            Self::Lauffeuer => "Knöpfe brennen ab",
            Self::Lichtkegel => "Bildschirm wird dunkel",
        }
    }

    /// How to get through it, for the practice round.
    pub fn how(self) -> &'static str {
        match self {
            Self::Eiszeit => "Tippe das Eis kaputt, achtmal je Schicht, dann tippe doppelt auf deine Antwort.",
            Self::Glibber => "Wisch den Glibber weg und tipp schnell doppelt – er fließt zurück!",
            Self::Verschnuert => "Wisch die Seile durch, eins nach dem anderen, dann tippe doppelt.",
            Self::Lauffeuer => "Tippe doppelt, bevor die Knöpfe abbrennen.",
            Self::Lichtkegel => "Dein Finger ist die Taschenlampe: such deine Antwort und tippe doppelt.",
        }
    }
}

/// A power play on a phone during a question: how many of it landed (three or more count as three), and
/// for Lauffeuer when the buttons are burnt down.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PowerLoad {
    pub play: PowerPlay,
    pub count: u8,
    pub burns_at: Option<ServerTime>,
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
    /// The game a Gipfelsturm round is playing, by the name of its own step: the TV shows it on that game's
    /// stage. None outside such a game.
    pub drawn: Option<String>,
    /// The step pays double (Stammpublikum).
    pub double: bool,
    pub stage: KopfnussStage,
}

/// One power play thrown at the vote, in the order they land. The TV shows it as thrown: a cancel shows
/// only on the hit phone.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PowerHit {
    pub from: PlayerId,
    pub to: PlayerId,
    pub play: PowerPlay,
}

/// Every power play thrown at one seat this vote, for the names beside it on the TV.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SeatPlays {
    pub player: PlayerId,
    pub plays: Vec<PowerPlay>,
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
    /// The practice round before question 1: every phone tries `play` on an easy question for no points.
    Practice {
        play: PowerPlay,
        /// How to get through it, in one line.
        how: String,
        index: u8,
        of: u8,
        done: Vec<PlayerId>,
        ends_at: ServerTime,
    },
    /// The show's opening: the intro film `film` until `walk_from`, then the players of `order` walk in one after
    /// another, `walk_ms` each: the first from `walk_from`, the next `walk_ms` later. All stand until `ends_at`.
    Intro { film: String, order: Vec<PlayerId>, walk_from: ServerTime, walk_ms: ServerTime, ends_at: ServerTime },
    /// The film that names the part of the show coming next. `film` is its file name without the
    /// ending; `title` is what a TV that cannot play it shows instead.
    Bumper {
        film: String,
        title: String,
        ends_at: ServerTime,
    },
    /// The Hot Seat: one player answers alone, the others have bet on them.
    HotSeat { scene: HotSeatScene },
    /// After a step's film, before the step: its stage, its name, how it goes, and the host's word on it. `game`
    /// is a guest round's; the show's own parts have none. `again`: the part was on earlier in this show (Qual der
    /// Wahl's second round). Over once everyone is in `understood`, not before `at_least`; at `ends_at` anyway.
    Announce {
        title: String,
        game: Option<GameKind>,
        again: bool,
        understood: Vec<PlayerId>,
        at_least: ServerTime,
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
        hits: Vec<PowerHit>,
        ends_at: ServerTime,
    },
    Question {
        category: String,
        quiz: QuizScene,
        /// What was thrown at each seat for this question, as thrown.
        thrown: Vec<SeatPlays>,
        /// The film or series an insider question is about.
        from: Option<String>,
    },
    /// Gipfelsturm: the hill, round by round.
    Hill {
        steps: u8,
        climbers: Vec<crate::protocol::Climber>,
        round: u8,
        quiz: HillQuiz,
        moment: HillMoment,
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
    /// Players in finishing order: the hill decides, not the points.
    Final { order: Vec<PlayerId> },
}
