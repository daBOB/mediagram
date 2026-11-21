//! Motion-controller frames: a phone streams its stick and buttons, and the
//! host relays them to the TV page, which does the aiming maths.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// A throw gesture finished on the phone: how hard and in which direction.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PadThrow {
    pub strength: f32,
    pub angle: f32,
}
