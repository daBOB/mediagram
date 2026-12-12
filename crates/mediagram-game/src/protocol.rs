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
pub use crate::protocol_admin::{AdminAward, AdminChoice, AdminEntry, AdminPlayer, AdminSheet, FixNote};
pub use crate::cards::{Card, Rank, Suit};
pub use crate::catalogue::GameEntry;
pub use crate::protocol_board::{BoardAct, BoardPlayer, BoardScreen, Buzz, Clock, DrawOp};
pub use crate::protocol_cards::{
    ButtonNeeds, CardDesk, CardsBanner, CardsEvent, CardsEventKind, CardsPile, CardsScene, CardsSeat, DeskButton, DeskCard,
};
pub use crate::protocol_client::{Action, ClientMsg, Role};
pub use crate::protocol_kritzelei::{KritzeleiScene, KritzeleiStage};
pub use crate::protocol_hill::{EstimateKeypad, HillClimb, HillClock, HillGuess, HillMoment, HillPlay, HillQuiz, HillSolution, HillThrow};
pub use crate::protocol_hot_seat::{HotSeatAnswer, HotSeatBet, HotSeatMoment, HotSeatScene};
pub use crate::protocol_kopfnuss::{Climber, KopfnussScene, KopfnussStage, PowerHit, PowerLoad, PowerPlay, SeatPlays, ShowRow};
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
pub use crate::protocol_phone::{PhoneScreen, PhoneView};
pub use crate::protocol_poster::{PosterScene, PosterStage};
pub use crate::protocol_spielwiese::{Minigame, PadKind, SpielwieseScene, SpielwieseStage};
pub use crate::protocol_zuendstoff::{ZuendstoffScene, ZuendstoffSeat, ZuendstoffStage};
pub use crate::protocol_letztes_wort::{HostAnswer, LetztesWortPhone, LetztesWortScene, LetztesWortStage};
pub use crate::protocol_buzz_round::{BuzzRoundScene, BuzzRoundStage, BuzzSeat, BuzzSeatState};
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

/// A game that stopped because a player's phone went away: its clock stands until everyone is back, or the
/// leader goes on without them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Pause {
    /// Who the game waits for.
    pub missing: Vec<String>,
    /// The game's clock while it stands: the screens count with it in place of the running one.
    pub clock_at: ServerTime,
    /// Everyone is back or let go: the game goes on at this server time (not the game's clock).
    pub resumes_at: Option<ServerTime>,
    /// Who may go on without them; nobody when every phone is gone.
    pub leader: Option<String>,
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
    /// Tapped "Bereit" in the lobby. The leader never needs to: their start counts.
    #[serde(default)]
    pub ready: bool,
    /// Catalogue id, see `avatars::AVATARS`.
    pub avatar: Option<String>,
}
