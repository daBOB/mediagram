//! A buzzer round's numbers, in one place.

use crate::protocol::{GameLength, GameSpeed, ServerTime};

#[derive(Debug, Clone)]
pub struct BuzzRoundConfig {
    /// Pictures per game.
    pub pictures: usize,
    /// The buzzers stay open this long without a buzz; the lobby's tempo sets it, see [`BuzzRoundConfig::at`].
    pub idle_ms: ServerTime,
    /// The answerer says the answer out loud; the solution reaches their phone this much later.
    pub reveal_ms: ServerTime,
    /// An answerer who has not tapped Richtig or Falsch by then counts as wrong.
    pub verdict_ms: ServerTime,
    /// The solution stays on the TV this long.
    pub solution_ms: ServerTime,
    /// The buzzers open this much after a picture shows or a wrong answer ends, so a double tap buzzes nothing
    /// unseen and a drumming finger meets the early lock.
    pub gap_ms: ServerTime,
    /// Buzzes arriving this early are accepted, to absorb clock-sync error.
    pub early_ms: ServerTime,
    /// What a right answer pays.
    pub points: i32,
}

impl Default for BuzzRoundConfig {
    fn default() -> Self {
        Self {
            pictures: 5,
            idle_ms: 30_000.0,
            reveal_ms: 3_000.0,
            verdict_ms: 15_000.0,
            solution_ms: 6_000.0,
            gap_ms: 1000.0,
            early_ms: 150.0,
            points: 1000,
        }
    }
}

impl BuzzRoundConfig {
    /// At the lobby's tempo: one minute without a buzz, 30 s, or 15 s.
    pub fn at(mut self, speed: GameSpeed) -> Self {
        self.idle_ms = speed.stretch(self.idle_ms);
        self
    }

    /// At the lobby's length: the number of pictures.
    pub fn sized(mut self, length: GameLength) -> Self {
        self.pictures = length.scale(self.pictures);
        self
    }
}
