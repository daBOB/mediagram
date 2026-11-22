//! Wire types of Spielwiese: the motion pad on the phone and its TV scene.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::protocol::{PlayerId, ServerTime};

/// What the phone's motion sensors are asked to be.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum PadKind {
    Stick,
    Aim,
    Throw,
    Wheel,
}

/// The minigames in the order a game plays them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Minigame {
    Wiesenlauf,
    Kraehenschreck,
    Hufeisen,
    Seifenkiste,
}

impl Minigame {
    /// The pad its phones show.
    pub fn pad(self) -> PadKind {
        match self {
            Self::Wiesenlauf => PadKind::Stick,
            Self::Kraehenschreck => PadKind::Aim,
            Self::Hufeisen => PadKind::Throw,
            Self::Seifenkiste => PadKind::Wheel,
        }
    }

    pub fn length_ms(self) -> f64 {
        match self {
            Self::Wiesenlauf | Self::Kraehenschreck => 45_000.0,
            Self::Hufeisen => 40_000.0,
            Self::Seifenkiste => 60_000.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SpielwieseScene {
    pub stage: SpielwieseStage,
    /// How many minigames this game plays.
    pub round_count: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "t", rename_all = "snake_case")]
#[ts(export)]
pub enum SpielwieseStage {
    /// Every phone shows its stick so the pad relay can be watched end to end.
    Probe,
    Intro { until: ServerTime },
    /// Phones hold still while their gyroscope is zeroed; `ready` have finished.
    Calibrate { round: u32, until: ServerTime, ready: Vec<PlayerId> },
    Play { round: u32, minigame: Minigame, seed: u32, starts_at: ServerTime, ends_at: ServerTime },
    Result {
        round: u32,
        minigame: Minigame,
        order: Vec<Vec<PlayerId>>,
        gained: Vec<(PlayerId, u32)>,
        until: ServerTime,
    },
    Final,
}
