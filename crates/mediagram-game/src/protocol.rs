//! Wire protocol between the host (TV) and its clients (phones, TV view).
//!
//! JSON over WebSocket. Every message is an internally tagged enum, so the
//! generated TypeScript types are discriminated unions.
//!
//! Times are `ServerTime`: milliseconds since the host started. Clients keep
//! an offset to it via `Ping`/`Pong`, which is what makes "who pressed first"
//! fair regardless of each phone's network latency.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub use crate::avatars::AvatarSlot;
pub use crate::cards::{Card, Rank, Suit};
pub use crate::catalogue::GameEntry;
pub use crate::protocol_board::{BoardAct, BoardPlayer, BoardScreen, Buzz, Clock, DrawOp};
pub use crate::protocol_cards::{
    ButtonNeeds, CardDesk, CardsBanner, CardsEvent, CardsEventKind, CardsPile, CardsScene, CardsSeat, DeskButton, DeskCard,
};
pub use crate::protocol_client::{Action, ClientMsg, Role};
pub use crate::protocol_kritzelei::{KritzeleiScene, KritzeleiStage};
pub use crate::protocol_kopfnuss::{Climber, KopfnussScene, KopfnussStage, Trick, TrickHit, TrickLoad};
pub use crate::protocol_fluechtig::{
    FluechtigBoard, FluechtigHunter, FluechtigIntro, FluechtigLink, FluechtigLogEntry, FluechtigScene, FluechtigSide, FluechtigSpot, FluechtigTicket,
    FluechtigTickets, FluechtigTurn,
};
pub use crate::protocol_fluechtig_phone::{FluechtigAsk, FluechtigMover, FluechtigOption, FluechtigPhone, FluechtigPiece, FluechtigSeen};
pub use crate::protocol_grand_allee::{
    GrandAlleeAuction, GrandAlleeBoard, GrandAlleeEntrance, GrandAlleeEstate, GrandAlleeFieldKind, GrandAlleeHotel, GrandAlleeMark,
    GrandAlleePermit, GrandAlleeScene, GrandAlleeSeat, GrandAlleeStage, GrandAlleeTurn,
};
pub use crate::protocol_dreifelder::{DreifelderScene, DreifelderStage, FieldPick, OutPlayer};
pub use crate::protocol_choice::{AnswerColor, BidRange, ChoiceOption, ChoiceStatus, HotelCard, OutcomeKey, SheetLine, Tone};
pub use crate::protocol_pad::{PadSupport, PadThrow, RumbleKind};
pub use crate::protocol_poster::{PosterScene, PosterStage};
pub use crate::protocol_spielwiese::{Minigame, PadKind, SpielwieseScene, SpielwieseStage};
pub use crate::protocol_zuendstoff::{ZuendstoffScene, ZuendstoffSeat, ZuendstoffStage};
pub use crate::protocol_letztes_wort::{HostAnswer, LetztesWortPhone, LetztesWortScene, LetztesWortStage};
pub use crate::protocol_tap_set::{TapSetItem, TapSetPhone, TapSetRow, TapSetScene, TapSetSolution, TapSetStage};
pub use crate::protocol_nachtwache::{NachtwacheBanner, NachtwacheDiceRoll, NachtwachePhone, NachtwachePhoneCard};
pub use crate::protocol_nachtwache::{NachtwacheScene, NachtwacheStage, NachtwacheTvSeat};
pub use crate::protocol_preisfrage::{ArticleView, PreisfrageScene, PreisfrageStage, PriceKeypad, PriceRow, PriceStanding};
pub use crate::protocol_quiz::{QuizQuestionView, QuizResult, QuizScene, QuizStage};
pub use crate::protocol_race::{RaceCapture, RaceMove, RaceScene, RaceSeat, RaceStage};
pub use crate::protocol_settings::{GameKind, GameLength, GameSpeed, LobbySettings, QuizMode};
pub use crate::protocol_tv::{Placed, Ranking, TvScene, TvView};

pub type PlayerId = u8;
pub type ServerTime = f64;

// ---------------------------------------------------------------- host → client

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "t", rename_all = "snake_case")]
#[ts(export)]
pub enum ServerMsg {
    Welcome { player: Option<PlayerId>, token: Option<String>, now: ServerTime },
    Pong { t0: f64, now: ServerTime },
    Phone { view: PhoneView },
    Tv { view: TvView },
    /// The drawing board's screen.
    Board { screen: BoardScreen },
    /// Drawing ops of `turn` from index `from` on, for the board and the TV.
    Draw { turn: u32, from: u32, ops: Vec<DrawOp> },
    Error { code: ErrorCode, message: String },
    /// A phone's pad frame, relayed to the TV while the game takes pads.
    Pad { player: PlayerId, seq: u32, at: ServerTime, x: f32, y: f32, buttons: u8, throw: Option<PadThrow> },
    /// Play a haptic cue on this phone.
    Rumble { kind: RumbleKind },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ErrorCode {
    RoomFull,
    NameRequired,
    NotAllowed,
    BadMessage,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlayerInfo {
    pub id: PlayerId,
    pub name: String,
    /// Hex colour, e.g. `#2f6fde`.
    pub color: String,
    pub score: i32,
    pub connected: bool,
    pub leader: bool,
    /// Catalogue id, see `avatars::AVATARS`.
    pub avatar: Option<String>,
}

// ---------------------------------------------------------------- phone views
//
// Phones are thin clients: they render one of these generic screens and know
// nothing about the game being played. New games reuse them.

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PhoneView {
    pub me: PlayerInfo,
    pub screen: PhoneScreen,
    /// A vibration to play with this view.
    #[serde(default)]
    pub buzz: Option<Buzz>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum PhoneScreen {
    Lobby {
        players: u8,
        min_players: u8,
        can_start: bool,
        is_leader: bool,
        leader_name: Option<String>,
        settings: LobbySettings,
        /// Why the chosen game cannot start yet.
        blocked: Option<String>,
        /// The whole catalogue; `taken` = owned by another player.
        avatars: Vec<AvatarSlot>,
        /// The game catalogue, in lobby order.
        games: Vec<GameEntry>,
    },
    /// A motion pad: the phone streams its sensors to the TV and shows only `title`;
    /// `calibrate` asks for a calibration before the first frame.
    Pad { pad: PadKind, calibrate: bool, title: String },
    Wait {
        title: String,
        text: Option<String>,
    },
    /// Buttons become active at `opens_at` (server time) on every phone at once.
    /// Without `closes_at` the choice waits as long as it takes (no clock).
    Choice {
        prompt: Option<String>,
        options: Vec<ChoiceOption>,
        opens_at: ServerTime,
        closes_at: Option<ServerTime>,
        picked: Option<u8>,
        /// Kopfnuss nuisances drawn over the buttons; empty in every other game.
        tricks: Vec<Trick>,
        /// Numbers on the buttons (1, 2, 3 …), matching numbered fields on the TV.
        numbered: bool,
        /// A line under the clock; when the player is `out`, the buttons fade.
        status: Option<ChoiceStatus>,
    },
    /// A status sheet for money games: header lines (cash, holdings), a prompt
    /// and options answered with `Action::Choose` (a bid with `Action::Bid`). Without options it only
    /// informs. Shown to every player, whoever's turn it is.
    Sheet {
        lines: Vec<SheetLine>,
        hotels: Vec<HotelCard>,
        prompt: Option<String>,
        options: Vec<ChoiceOption>,
        opens_at: ServerTime,
        /// The decision's clock; None while this phone has nothing to decide.
        closes_at: Option<ServerTime>,
        /// A sealed bid to set instead of options.
        bid: Option<BidRange>,
    },
    Outcome {
        title: String,
        text: Option<String>,
        tone: Tone,
        points: i32,
        /// Answers drawn as small keys, e.g. the player's pick and the right one.
        keys: Vec<OutcomeKey>,
        /// The running score under the result; off where a game scores only at the end.
        show_score: bool,
    },
    /// A card table: own hand, buttons and what is on the table.
    Cards {
        desk: CardDesk,
    },
    /// A Flüchtig phone: the chase as this player may know it, and the move to make.
    Fluechtig {
        // boxed: the phone is by far the largest screen
        phone: Box<FluechtigPhone>,
    },
    /// Preisfrage's keypad: type a price in euros, send it once.
    Price {
        keypad: PriceKeypad,
    },
    /// Letztes Wort: a player's buzzer, the stick, or the round host's desk.
    LetztesWort {
        phone: LetztesWortPhone,
    },
    /// Gleich und Gleich or Der Reihe nach: one name with a key per topic, or five items to tap in order.
    TapSet {
        phone: TapSetPhone,
    },
    /// Nachtwache: private 6-color key rack, adaptive Time cards & Host obedience.
    Nachtwache { phone: Box<NachtwachePhone> },
    Final {
        rank: u8,
        of: u8,
        score: i32,
        can_restart: bool,
    },
}
