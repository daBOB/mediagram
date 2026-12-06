//! Zeitkarten (Time cards): the adaptive countdown trigger each one carries, and the card itself.

use serde::Deserialize;

use super::cards::{CardSkin, Edition};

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
