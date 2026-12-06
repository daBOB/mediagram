//! One seated player's state, and what the rules ask of it: keys held, Gate eligibility and
//! the kept Fate cards it can play.

use super::board::{Realm, TileId};
use super::cards::{FateEffect, DECK};

/// One seated player's complete state (keys & cards stay private on their phone).
#[derive(Debug, Clone)]
pub struct SeatState {
    pub seat: usize,
    pub realm: Realm,
    /// Blindly drawn player number `1..=6` (visible to everyone).
    pub number: u8,
    pub tile: TileId,
    /// Collected keys per realm color (`0..6`). Private unless `rack_exposed` is true.
    pub keys: [u8; 6],
    /// Holding the cursed Black Key prevents winning until lost in a Duel or handed off.
    pub has_black_key: bool,
    pub in_black_hole: bool,
    pub skip_turns: u8,
    pub bonus_turns: u8,
    /// Frozen by a Time card while `remaining_secs > until`.
    pub frozen_until_rem_secs: Option<u32>,
    /// *Die Seuche*: cannot use Fly stones and rolls max 1 die until passed on by landing on another player.
    pub plague: bool,
    /// *Abgestürzt*: cannot use Fly stones for the rest of the game.
    pub no_fly: bool,
    /// *Harte Strafe*: anyone who banishes or steals a key from this player gains 1 bonus turn.
    pub bounty: bool,
    pub rack_exposed: bool,
    /// Indices into `DECK.fate_cards` kept in hand (escape, immunity, counter-steal, gravestone trap, startle).
    pub kept_fate: Vec<usize>,
    /// Indices into `DECK.time_cards` currently held in hand.
    pub time_hand: Vec<usize>,
    /// True once the player landed on Gate Threshold; next turn draws a Fear slip!
    pub at_gate_ready: bool,
    /// Fear slips already drawn (and eliminated for this player) on earlier Gate attempts.
    pub tried_fears: Vec<usize>,
    pub fear_text: String,
    /// Stats for balance reporting & end-of-game awards.
    pub duels_won: u16,
    pub black_hole_trips: u16,
    pub fear_draws: u16,
}

impl SeatState {
    pub fn distinct_key_colors(&self) -> u8 {
        self.keys.iter().filter(|&&c| c > 0).count() as u8
    }

    pub fn total_keys(&self) -> u8 {
        self.keys.iter().sum()
    }

    pub fn can_enter_gate(&self) -> bool {
        self.distinct_key_colors() == 6 && !self.has_black_key
    }

    pub fn has_any_stealable(&self) -> bool {
        self.total_keys() > 0 || self.has_black_key
    }

    pub fn has_escape_fate(&self) -> Option<usize> {
        self.kept_fate.iter().position(|&idx| {
            matches!(DECK.fate_cards[idx].effect, FateEffect::EscapeBlackHole { .. })
        })
    }

    pub fn has_immunity_fate(&self) -> Option<usize> {
        self.kept_fate.iter().position(|&idx| {
            matches!(DECK.fate_cards[idx].effect, FateEffect::Immunity { .. })
        })
    }

    pub fn counter_steal_for(&self, attacker_realm: Realm) -> Option<usize> {
        self.kept_fate.iter().position(|&idx| {
            matches!(
                DECK.fate_cards[idx].effect,
                FateEffect::CounterSteal { target_realm } if target_realm as usize == attacker_realm.index()
            )
        })
    }

    pub fn gravestone_steal_for(&self, visitor_realm: Realm) -> Option<usize> {
        self.kept_fate.iter().position(|&idx| {
            matches!(
                DECK.fate_cards[idx].effect,
                FateEffect::GravestoneStealTime { target_realm } if target_realm as usize == visitor_realm.index()
            )
        })
    }
}
