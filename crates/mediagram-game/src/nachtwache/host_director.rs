//! Adaptive Host Director for *Der Nachtwächter* (Spuknacht 12+ & Blutnacht 18+).
//!
//! Replaces the brittle hardcoded 49-minute linear DVD track with a state-aware,
//! clock-percentage-driven director that scales smoothly across `Kurz` (30m),
//! `Normal` (60m), and `Lang` (90m), accelerates through the 4 Host cape-shedding
//! stages (`100% -> 70% -> 40% -> 15% -> 0%`), and reacts to actual board state
//! (inner-ring trespassers, Black Hole prisoners, key leaders, Chosen One).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::board::Realm;
use super::cards::Edition;

pub use super::host_director_schedule::HOST_SCHEDULE;

/// Which visual/thematic Host stage is active based on remaining clock percentage.
pub fn host_phase_for_pct(rem_pct: u8) -> u8 {
    match rem_pct {
        70..=100 => 1, // Im Mantel
        40..=69 => 2,  // Der Mantel fällt
        15..=39 => 3,  // Der Zorn
        _ => 4,        // Ohne Mantel (Die letzte Stunde)
    }
}

/// Mechanical kind of a Host interruption.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export, rename = "NachtwacheHostEventKind")]
pub enum HostEventKind {
    /// Opening welcome & selection of *Der Auserwählte*.
    OpeningChosenOne,
    /// Everyone not in a Black Hole must tap "JA, MEIN WÄCHTER!" before the clock expires.
    ObedienceCheck,
    /// Punishes anyone currently on a Spoke or Inner Ring without all 6 distinct key colors.
    InnerRingReckoning,
    /// Frees all players currently trapped in a Black Hole.
    BlackHoleAmnesty,
    /// Banishes the player holding the highest player number (or active player) to a Black Hole.
    BanishNumber { number: u8 },
    /// Realm spotlight: opens a window for `realm_spotlight_roll` Time cards & grants a realm roll.
    RealmSpotlight { realm: Realm },
    /// *Der Auserwählte* must pick one player to banish to a Black Hole.
    ChosenOneBanish,
    /// The player with the most distinct keys must return 1 key to the board.
    LeaderKeyTax,
    /// Rubber-band boon: the player(s) with the fewest distinct keys receive a missing key!
    UnderdogGift,
    /// Everyone gives 1 Time card (if any) to their left neighbor; transfers *Der Auserwählte* left.
    PassTheCurse,
    /// Urgent late-game warning (Host sheds the last shreds of the cape).
    FinalWarning,
}

/// One scheduled beat on the adaptive percentage timeline (`pct` = remaining clock %).
#[derive(Debug, Clone, Copy)]
pub struct HostBeat {
    pub pct: u8,
    pub kind: HostEventKind,
    pub line_teen: &'static str,
    pub line_adult: &'static str,
}

/// An active Host interruption currently playing on the TV & phones.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "NachtwacheHostEvent")]
pub struct HostEvent {
    pub phase: u8,
    pub kind: HostEventKind,
    pub line: String,
    pub affected_seats: Vec<u8>,
    pub requires_obedience: bool,
}

/// Stateful director tracking which beats have already fired and any active spotlight realm.
#[derive(Debug, Clone)]
pub struct HostDirector {
    pub next_beat: usize,
    pub current_phase: u8,
    pub active_spotlight: Option<(Realm, u32)>, // (realm, until_rem_secs)
    pub events_fired: u32,
}

impl HostDirector {
    pub fn new() -> Self {
        Self {
            next_beat: 0,
            current_phase: 1,
            active_spotlight: None,
            events_fired: 0,
        }
    }

    /// Advances the director to `remaining_secs / total_secs` and pops the next due `HostBeat`, if any.
    pub fn poll(&mut self, remaining_secs: u32, total_secs: u32) -> Option<&'static HostBeat> {
        let pct = remaining_pct(remaining_secs, total_secs);
        self.current_phase = host_phase_for_pct(pct);

        if let Some((_, until)) = self.active_spotlight
            && remaining_secs < until {
                self.active_spotlight = None;
            }

        let beat = HOST_SCHEDULE.get(self.next_beat)?;
        if pct <= beat.pct {
            self.next_beat += 1;
            self.events_fired += 1;
            if let HostEventKind::RealmSpotlight { realm } = beat.kind {
                // Spotlight stays active for 2% of total duration (36s on Kurz, 72s on Normal)
                let window = (total_secs / 50).max(20);
                self.active_spotlight = Some((realm, remaining_secs.saturating_sub(window)));
            }
            Some(beat)
        } else {
            None
        }
    }

    pub fn line_for(beat: &HostBeat, edition: Edition) -> &'static str {
        match edition {
            Edition::Teen => beat.line_teen,
            Edition::Adult => beat.line_adult,
        }
    }
}

impl Default for HostDirector {
    fn default() -> Self {
        Self::new()
    }
}

/// Remaining percentage `0..=100` (rounded up so `remaining_secs > 0` is at least 1%).
pub fn remaining_pct(remaining_secs: u32, total_secs: u32) -> u8 {
    if total_secs == 0 || remaining_secs == 0 {
        return 0;
    }
    let pct = ((u64::from(remaining_secs) * 100) / u64::from(total_secs)) as u8;
    pct.clamp(1, 100)
}
