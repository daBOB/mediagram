//! Wire types of Spielwiese: the motion pad on the phone and its TV scene.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SpielwieseScene {
    pub stage: SpielwieseStage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum SpielwieseStage {
    /// Every phone shows its stick so the pad relay can be watched end to end.
    Probe,
}
