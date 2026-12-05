//! Nachtwache's characters, Host decay phases, Schicksalkarten (Fate cards) and adaptive
//! Zeitkarten (Time cards), loaded from one single-source-of-truth JSON file
//! (`tools/nachtwache-cards/nachtwache-cards.json`) so rules, German texts for both editions
//! (Spuknacht 12+ & Blutnacht 18+), and art prompts can never drift apart.

use std::sync::LazyLock;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::board::Realm;

pub use super::cards_fate::{FateCard, FateEffect};
pub use super::cards_time::{TimeCard, TimeTrigger};

/// Selectable edition in the Nachtwache lobby (both are `Kids::Barred`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, rename = "NachtwacheEdition")]
pub enum Edition {
    /// 12+ · Classic spooky gothic board-game horror ("Spuknacht").
    Teen,
    /// 18+ · Visceral blood, gore & creepy creatures ("Blutnacht").
    Adult,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CharacterSkin {
    pub realm_name: String,
    pub character_name: String,
    pub archetype: String,
    pub tagline: String,
    pub bio: String,
    pub gravestone: String,
    pub art_prompt: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RealmProfile {
    pub id: u8,
    pub color: String,
    pub hex: String,
    pub teen: CharacterSkin,
    pub adult: CharacterSkin,
}

impl RealmProfile {
    pub fn realm(&self) -> Realm {
        Realm::from_index(self.id as usize).expect("realm id in 0..6")
    }

    pub fn skin(&self, edition: Edition) -> &CharacterSkin {
        match edition {
            Edition::Teen => &self.teen,
            Edition::Adult => &self.adult,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct HostSkin {
    pub name: String,
    pub look: String,
    pub sample_line: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct HostPhase {
    pub phase: u8,
    pub pct_high: u8,
    pub pct_low: u8,
    pub title: String,
    pub teen: HostSkin,
    pub adult: HostSkin,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CardSkin {
    pub title: String,
    pub text: String,
    pub scene: String,
}

/// Official countdown lengths matching Spieltisch's lobby Dauer setting (user, 2026-11-23).
pub const DURATION_KURZ_SECS: u32 = 30 * 60; // 30 min (1800 s)
pub const DURATION_NORMAL_SECS: u32 = 60 * 60; // 1 hour (3600 s)
pub const DURATION_LANG_SECS: u32 = 90 * 60; // 90 min (5400 s)

#[derive(Debug, Clone, Deserialize)]
pub struct Deck {
    pub realms: Vec<RealmProfile>,
    pub host_phases: Vec<HostPhase>,
    pub fate_cards: Vec<FateCard>,
    pub time_cards: Vec<TimeCard>,
}

pub static DECK: LazyLock<Deck> = LazyLock::new(|| {
    let raw = include_str!("../../tools/nachtwache-cards/nachtwache-cards.json");
    serde_json::from_str(raw).expect("nachtwache-cards.json must parse cleanly")
});

#[cfg(test)]
#[path = "cards_tests.rs"]
mod tests;
