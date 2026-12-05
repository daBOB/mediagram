//! Nachtwache's characters, Host decay phases, Schicksalkarten (Fate cards) and adaptive
//! Zeitkarten (Time cards), loaded from one single-source-of-truth JSON file
//! (`tools/nachtwache-cards/nachtwache-cards.json`) so rules, German texts for both editions
//! (Spuknacht 12+ & Blutnacht 18+), and art prompts can never drift apart.

use std::sync::LazyLock;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::board::Realm;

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

/// Mechanical effect of a Schicksalkarte (Fate Card).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum FateEffect {
    EscapeBlackHole {
        pass_after: String,
    },
    Immunity {
        pass_after: String,
    },
    CounterSteal {
        target_realm: u8,
    },
    SocialStartleStealKey,
    GravestoneStealTime {
        target_realm: u8,
    },
    NumberBonusTurns {
        player_number: u8,
        turns: u8,
    },
    AllReturnRealmKey {
        target_realm: u8,
        skip_if_missing: u8,
    },
    NumberRoulette {
        picker: String,
        variant: u8,
    },
    BurnKeysEachPlayer,
    BurnKeysEachRealm,
    ReturnOnePlayerKey,
    CursePlague,
    CurseNoFlyRight,
    BountyMark,
    PassBlackKeyInner,
    AllToDuel,
    LeftNeighborsDuel,
    RightAndLeft,
    BanishAny,
    BanishSelf,
    AllBackSteps {
        steps: u8,
    },
    ChoiceAllPenalty {
        variant: String,
    },
    DiceTrial {
        variant: String,
    },
}

#[derive(Debug, Clone, Deserialize)]
pub struct FateCard {
    pub id: String,
    #[serde(flatten)]
    pub effect: FateEffect,
    #[serde(default)]
    pub keep: bool,
    #[serde(default)]
    pub secret: bool,
    #[serde(default)]
    pub social: bool,
    pub teen: CardSkin,
    pub adult: CardSkin,
}

impl FateCard {
    pub fn skin(&self, edition: Edition) -> &CardSkin {
        match edition {
            Edition::Teen => &self.teen,
            Edition::Adult => &self.adult,
        }
    }
}

/// Official countdown lengths matching Spieltisch's lobby Dauer setting (user, 2026-11-23).
pub const DURATION_KURZ_SECS: u32 = 30 * 60; // 30 min (1800 s)
pub const DURATION_NORMAL_SECS: u32 = 60 * 60; // 1 hour (3600 s)
pub const DURATION_LANG_SECS: u32 = 90 * 60; // 90 min (5400 s)

/// Adaptive countdown trigger for a Zeitkarte (scales automatically to Kurz 30m / Normal 60m / Lang 90m!).
/// Percentages measure **remaining clock**: `100` = start of game, `0` = time up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum TimeTrigger {
    /// Fires at one specific point of the remaining countdown (with a small grace window).
    AtPct { pct: u8 },
    /// Active across a remaining-time window (`high >= low`, e.g. 74% down to 71%).
    WindowPct { high: u8, low: u8 },
    /// Can be played at any moment.
    Anytime,
}

impl TimeTrigger {
    /// Resolves this relative trigger to actual remaining seconds for a game of `total_secs`.
    /// Returns `None` for `Anytime`, or `Some((high_secs, low_secs))` where `high_secs >= low_secs`.
    pub fn window_secs(self, total_secs: u32) -> Option<(u32, u32)> {
        match self {
            TimeTrigger::Anytime => None,
            TimeTrigger::AtPct { pct } => {
                let target = (total_secs * u32::from(pct)) / 100;
                // 20-second activation window centered around the exact clock beat so players can tap comfortably.
                let high = (target + 10).min(total_secs);
                let low = target.saturating_sub(10);
                Some((high, low))
            }
            TimeTrigger::WindowPct { high, low } => {
                let hi = (total_secs * u32::from(high)) / 100;
                let lo = (total_secs * u32::from(low)) / 100;
                Some((hi, lo))
            }
        }
    }

    /// True if the card's moment has already passed (so drawing it discards it under the deck).
    pub fn is_expired(self, remaining_secs: u32, total_secs: u32) -> bool {
        match self.window_secs(total_secs) {
            None => false,
            Some((_hi, lo)) => remaining_secs < lo,
        }
    }

    /// True if the card can be triggered right now.
    pub fn is_active_now(self, remaining_secs: u32, total_secs: u32) -> bool {
        match self.window_secs(total_secs) {
            None => true,
            Some((hi, lo)) => remaining_secs <= hi && remaining_secs >= lo,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct TimeCard {
    pub id: String,
    pub trigger: TimeTrigger,
    pub effect: String,
    #[serde(default)]
    pub target_realm: Option<u8>,
    #[serde(default)]
    pub amount: Option<u8>,
    #[serde(default)]
    pub duration_pct: Option<u8>,
    #[serde(default)]
    pub min_keys: Option<u8>,
    #[serde(default)]
    pub social: bool,
    pub teen: CardSkin,
    pub adult: CardSkin,
}

impl TimeCard {
    pub fn skin(&self, edition: Edition) -> &CardSkin {
        match edition {
            Edition::Teen => &self.teen,
            Edition::Adult => &self.adult,
        }
    }
}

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
