//! Wire types for **Nachtwache** (TV 3D scene + private phone key rack & card hand).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::nachtwache::board::{Realm, TileId};
use crate::nachtwache::cards::Edition;
use crate::nachtwache::host_director::HostEvent;
use crate::nachtwache::rules::GameOutcome;
use crate::protocol::{ChoiceOption, PlayerId, ServerTime};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum NachtwacheStage {
    ChooseEdition,
    Playing,
    HostInterrupt,
    Final,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NachtwacheTvSeat {
    pub player: PlayerId,
    pub seat: u8,
    pub realm: Realm,
    pub character: String,
    pub realm_name: String,
    pub number: u8,
    pub tile: TileId,
    pub prev_tile: TileId,
    pub moved_at: ServerTime,
    pub in_black_hole: bool,
    pub plague: bool,
    pub bounty: bool,
    pub frozen: bool,
    pub at_gate_ready: bool,
    /// Strictly `None` unless the player's key rack was exposed by a card!
    pub exposed_keys: Option<[u8; 6]>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NachtwacheDiceRoll {
    pub player: PlayerId,
    pub dice: Vec<u8>,
    pub total: u8,
    pub rolled_at: ServerTime,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NachtwacheBanner {
    pub title: String,
    pub text: String,
    pub accent: String,
    pub shown_at: ServerTime,
    /// Optional card artwork id (e.g. `fate_01`, `time_05`) shown beside the banner.
    pub card_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NachtwacheScene {
    pub edition: Edition,
    pub stage: NachtwacheStage,
    pub total_secs: u32,
    pub remaining_secs: u32,
    pub host_phase: u8,
    pub chosen_one: PlayerId,
    pub active_player: PlayerId,
    pub black_key_on_board: bool,
    pub spotlight_realm: Option<Realm>,
    pub seats: Vec<NachtwacheTvSeat>,
    pub dice: Option<NachtwacheDiceRoll>,
    pub host_event: Option<HostEvent>,
    pub banner: Option<NachtwacheBanner>,
    pub highlight_tiles: Vec<TileId>,
    pub outcome: Option<GameOutcome>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NachtwachePhoneCard {
    pub id: String,
    pub title: String,
    pub text: String,
    /// Adaptive formatted clock window, e.g. `"Bei 24:00"` or `"Jederzeit"`.
    pub time_label: String,
    pub active_now: bool,
    pub social: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NachtwachePhone {
    pub edition: Edition,
    pub stage: NachtwacheStage,
    pub total_secs: u32,
    pub remaining_secs: u32,
    pub host_phase: u8,
    pub my_realm: Realm,
    pub my_character: String,
    pub my_realm_name: String,
    pub my_number: u8,
    pub is_chosen_one: bool,
    pub is_my_turn: bool,
    pub active_name: String,
    /// Private 6-color key rack (never shown on TV unless exposed).
    pub keys: [u8; 6],
    pub has_black_key: bool,
    pub rack_exposed: bool,
    pub in_black_hole: bool,
    pub plague: bool,
    pub no_fly: bool,
    pub at_gate_ready: bool,
    pub time_cards: Vec<NachtwachePhoneCard>,
    pub fate_cards: Vec<NachtwachePhoneCard>,
    pub prompt: Option<String>,
    pub options: Vec<ChoiceOption>,
    pub opens_at: ServerTime,
    pub closes_at: Option<ServerTime>,
    /// True when the Host demands an urgent "JA, MEIN WÄCHTER!" tap.
    pub obedience: bool,
}
