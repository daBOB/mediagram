//! The wire types that travel from a client to the host: the connection
//! handshake and the actions players take.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::protocol::{PadSupport, PadThrow, PlayerId, RumbleKind, BoardAct, GameKind, GameLength, GameSpeed, QuizMode, ServerTime};

fn shown() -> bool {
    true
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Role {
    Phone,
    Tv,
    Board,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "t", rename_all = "snake_case")]
#[ts(export)]
pub enum ClientMsg {
    /// First message on every connection. Phones send their name and, when
    /// reconnecting, the token from an earlier `Welcome`.
    Hello {
        role: Role,
        name: Option<String>,
        token: Option<String>,
        /// Avatar the phone had last time; used if it is free.
        #[serde(default)]
        #[ts(optional)]
        avatar: Option<String>,
        /// Whether the phone can be a motion controller; older clients leave it out.
        #[serde(default)]
        #[ts(optional)]
        pad: Option<PadSupport>,
    },
    /// Clock sync. `t0` is the client's local time; it is echoed back.
    Ping {
        t0: f64,
    },
    Action {
        action: Action,
    },
    /// A motion-controller frame: stick, buttons and, once, a finished throw.
    /// `buttons` is a bit set whose meaning only the TV page knows.
    Pad {
        seq: u32,
        at: ServerTime,
        x: f32,
        y: f32,
        buttons: u8,
        #[serde(default)]
        #[ts(optional)]
        throw: Option<PadThrow>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "t", rename_all = "snake_case")]
#[ts(export)]
pub enum Action {
    /// Leader only, lobby only.
    Configure {
        game: GameKind,
        quiz_mode: QuizMode,
        /// Older clients leave it out: normal.
        #[serde(default)]
        speed: GameSpeed,
        /// Older clients leave it out: normal.
        #[serde(default)]
        length: GameLength,
        kids_only: bool,
        /// Older clients leave it out: shown.
        #[serde(default = "shown")]
        show_hideouts: bool,
    },
    StartGame,
    /// Leader only: start while some players have not tapped "Bereit", without waiting for them.
    StartAnyway,
    BackToLobby,
    /// Leader or TV, while a game waits for players whose phones went away: go on without them.
    PlayOn,
    /// Lobby only: this player is ready for the chosen game, or no longer.
    SetReady {
        ready: bool,
    },
    /// Leader only, lobby only: who may correct points in the next game.
    SetAdmin {
        player: PlayerId,
    },
    /// The admin only: one correction of a finished question (see `AdminEntry`). `from` alone takes
    /// that player's points away, `from` and `to` moves them, `to` alone grants a right answer's points.
    FixPoints {
        entry: u32,
        from: Option<PlayerId>,
        to: Option<PlayerId>,
    },
    /// Take a free avatar. Lobby only; refused if unknown or taken.
    PickAvatar {
        id: String,
    },
    /// Pick an option of a `PhoneScreen::Choice`. `at` is the client's estimate
    /// of server time at the moment of the tap.
    Choose {
        index: u8,
        at: ServerTime,
    },
    /// A sealed bid set on a `PhoneScreen::Sheet`: a whole number of its
    /// steps up to its `max`, or 0 to pass.
    Bid {
        amount: i32,
        at: ServerTime,
    },
    /// A Preisfrage guess in cents, sent once from a `PhoneScreen::Price` keypad.
    GuessPrice {
        cents: u32,
    },
    /// Gipfelsturm's estimate in hundredths, sent once from a `PhoneScreen::Estimate` keypad.
    Estimate {
        hundredths: u32,
    },
    /// One tap on a `PhoneScreen::TapSet`: `step` is how many taps this player's set already holds,
    /// `pick` the topic (0 or 1) or the slot of the tapped item.
    SetTap {
        step: u8,
        pick: u8,
    },
    /// A button of a `PhoneScreen::Cards` desk, with the cards picked for it
    /// (indices into the desk's hand and table).
    Cards {
        button: String,
        hand: Vec<u8>,
        table: Option<u8>,
    },
    /// A phone has finished calibrating its pad.
    PadReady,
    /// TV only: how a minigame ended, best first; a group shares a place.
    MinigameResult {
        round: u32,
        order: Vec<Vec<PlayerId>>,
    },
    /// TV only: make one phone rumble.
    Rumble {
        player: PlayerId,
        kind: RumbleKind,
    },
    /// From the drawing board only.
    Board {
        act: BoardAct,
    },
}
