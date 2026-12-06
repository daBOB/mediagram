//! Pure deterministic rule engine for **Nachtwache** (2–6 players, two editions).
//!
//! Models the entire Atmosfear-inspired real-time horror board game cleanly:
//! - 86-stone board graph (`board.rs`) + 50 Fate cards + 48 adaptive Time cards (`cards.rs`)
//! - 36 keys (6 colors × 6 supply) + 1 cursed Black Key (hidden racks on phones!)
//! - 1-or-2 dice choice per turn, Gravestone rolls, Duels (with blind key steals & secret
//!   counter-traps), Fly jumps, Black Hole escape (own-color auto-escape, roll own number,
//!   or escape card), Fate & adaptive Time card resolution, Host Director interruptions,
//!   and the central Gate Fear-draw finale against the never-pausing countdown clock.

use rand::rngs::StdRng;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::board::{Board, TileId, BLACK_KEY_TILE};
use super::host_director::{remaining_pct, HostDirector};

pub use super::rules_decisions::{Decision, GameEvent, PenaltyVariant, PendingDecision, TargetReason};
pub use super::rules_seat::SeatState;
pub use super::rules_setup::RulesConfig;

/// How the game ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export, rename = "NachtwacheOutcome")]
pub enum GameOutcome {
    /// `seat` drew their own Fear slip at the Gate with all 6 keys and no Black Key!
    PlayerWon { seat: u8, remaining_secs: u32 },
    /// The countdown clock hit `00:00` — Der Nachtwächter wins!
    HostWon,
}

/// Complete authoritative game state for one Nachtwache match.
#[derive(Debug, Clone)]
pub struct GameState {
    pub config: RulesConfig,
    pub board: Board,
    pub seats: Vec<SeatState>,
    pub key_supply: [u8; 6],
    pub black_key_on_board: bool,
    pub chosen_one: usize,
    pub active_seat: usize,
    pub remaining_secs: u32,
    /// Global Time-card effect: while `remaining_secs >= until`, nobody can take keys from the board.
    pub block_key_gain_until: Option<u32>,
    /// Last duel winner & stolen realm (for `steal_duel_winner_key` Time card).
    pub last_duel_winner: Option<usize>,
    pub turn_number: u32,
    pub pending: Option<PendingDecision>,
    pub outcome: Option<GameOutcome>,
    pub host: HostDirector,
    pub events: Vec<GameEvent>,
    /// Shuffled deck queues (indices into `DECK.fate_cards` / `DECK.time_cards`).
    pub(super) fate_deck: Vec<usize>,
    pub(super) time_deck: Vec<usize>,
    /// Remaining fear slips in the central Gate bowl (seat indices).
    pub(super) fear_bowl: Vec<usize>,
    pub(super) rng: StdRng,
}

impl GameState {
    pub fn set_fear_text(&mut self, seat: usize, text: String) {
        if let Some(s) = self.seats.get_mut(seat)
            && !text.trim().is_empty() {
                s.fear_text = text.trim().to_string();
            }
    }

    pub fn remaining_pct(&self) -> u8 {
        remaining_pct(self.remaining_secs, self.config.total_secs)
    }

    pub fn is_over(&self) -> bool {
        self.outcome.is_some()
    }

    pub fn drain_events(&mut self) -> Vec<GameEvent> {
        std::mem::take(&mut self.events)
    }

    /// Expose helper for bots/views to check the Black Key stone id.
    pub fn black_key_tile() -> TileId {
        BLACK_KEY_TILE
    }
}

#[cfg(test)]
#[path = "rules_tests.rs"]
mod tests;
