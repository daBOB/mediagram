//! Wire types of the phone view. Phones are thin clients: they render one of these
//! generic screens and know nothing about the game being played. New games reuse them,
//! or add a screen of their own.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::protocol::{
    AdminChoice, AdminSheet, AvatarSlot, BidRange, Buzz, CardDesk, ChoiceOption, ChoiceStatus, FluechtigPhone, GameEntry, HotelCard, LetztesWortPhone,
    EstimateKeypad, LobbySettings, NachtwachePhone, OutcomeKey, PadKind, Pause, PlayerInfo, PriceKeypad, ServerTime, SheetLine, TapSetPhone, Tone, PowerLoad, PowerPlay,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PhoneView {
    pub me: PlayerInfo,
    pub screen: PhoneScreen,
    /// A vibration to play with this view.
    #[serde(default)]
    pub buzz: Option<Buzz>,
    /// The power plays this player holds, for the grip's slots; empty in every game without them.
    #[serde(default)]
    pub bag: Vec<PowerPlay>,
    /// The game keeps the points off the phones from now on, so the grip does not show them either.
    #[serde(default)]
    pub hide_points: bool,
    /// The points the grip shows where they are not `me.score`: a show's total while a guest round counts its
    /// own from zero.
    #[serde(default)]
    pub points: Option<i32>,
    /// The admin's phone only, while a game runs: the questions they may still correct.
    #[serde(default)]
    pub admin: Option<AdminSheet>,
    /// The leader's phone only, in the lobby: who corrects points in the next game.
    #[serde(default)]
    pub admin_choice: Option<AdminChoice>,
    /// Set while the game waits for a phone that went away.
    #[serde(default)]
    pub pause: Option<Pause>,
    /// How far the game's clock is behind the host's: every time in the view is on the game's clock.
    #[serde(default)]
    pub clock_shift: ServerTime,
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
        /// The game was started and begins at this time: the lobby counts down to it.
        starts_at: Option<ServerTime>,
        /// Who the start still waits for: every connected player but the leader who has not tapped "Bereit".
        #[serde(default)]
        unready: Vec<String>,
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
        /// The question itself, shown large on the phone; None where the prompt is all there is to read.
        question: Option<String>,
        options: Vec<ChoiceOption>,
        opens_at: ServerTime,
        closes_at: Option<ServerTime>,
        picked: Option<u8>,
        /// Kopfnuss power plays drawn over the buttons; empty in every other game.
        tricks: Vec<PowerLoad>,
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
    /// Gipfelsturm's estimate between the two level at the top.
    Estimate {
        keypad: EstimateKeypad,
    },
    /// Letztes Wort: a player's buzzer, the stick, or the round host's desk.
    LetztesWort {
        phone: LetztesWortPhone,
    },
    /// Before a step of a show: how it goes, read on the phone, and "Verstanden" (`Choose` 0) once read. `game`
    /// is a guest round's; a part of the show itself is named by `title` alone.
    HowTo {
        title: String,
        game: Option<crate::protocol::GameKind>,
        understood: bool,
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
        /// A side won together: rank 1 won, any other lost, and there are no points to show.
        side: bool,
        /// The ending shows the place only, no points.
        hide_points: bool,
    },
}
