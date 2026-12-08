//! A tap set game's numbers, in one place.

use crate::protocol::{GameLength, GameSpeed, ServerTime};

#[derive(Debug, Clone)]
pub struct TapSetConfig {
    /// Sets per game.
    pub sets: usize,
    /// The TV names the set this long before the phones open.
    pub announce_ms: ServerTime,
    /// The phones are open: the lobby's tempo sets it, see [`TapSetConfig::at`].
    pub play_ms: ServerTime,
    /// The solution stands alone this long before the first result.
    pub solution_ms: ServerTime,
    /// From one player's result to the next.
    pub score_step_ms: ServerTime,
    /// The last result stays up this long.
    pub scores_hold_ms: ServerTime,
}

impl Default for TapSetConfig {
    fn default() -> Self {
        Self { sets: 5, announce_ms: 4_000.0, play_ms: 45_000.0, solution_ms: 6_000.0, score_step_ms: 1_500.0, scores_hold_ms: 4_000.0 }
    }
}

impl TapSetConfig {
    /// At the lobby's tempo: 90 s to play a set, 45 s, or 22.5 s.
    pub fn at(mut self, speed: GameSpeed) -> Self {
        self.play_ms = speed.stretch(self.play_ms);
        self
    }

    /// At the lobby's length: the number of sets.
    pub fn sized(mut self, length: GameLength) -> Self {
        self.sets = length.scale(self.sets);
        self
    }
}
