//! Gipfelsturm's numbers, in one place.

use crate::protocol::{GameSpeed, ServerTime};

#[derive(Debug, Clone)]
pub struct HillConfig {
    /// Steps to the top.
    pub steps: u8,
    /// The leader's start step; everyone else starts on their share of it.
    pub start_step: u8,
    /// Before each round: the TV names the quiz and the phones throw from the bag.
    pub window_ms: ServerTime,
    /// The shortest the quiz's name stays up, and how long the TV shows the throws.
    pub news_ms: ServerTime,
    /// Each hint of a Folge, each stage of a Vokale.
    pub hint_ms: ServerTime,
    /// The answerer says the answer out loud; the solution reaches their phone this much later.
    pub reveal_ms: ServerTime,
    /// An answerer who has not tapped Richtig or Falsch by then counts as wrong.
    pub verdict_ms: ServerTime,
    /// The solution stays on the TV this long.
    pub solution_ms: ServerTime,
    /// After a wrong answer the buzzers open again this much later, so a double tap buzzes nothing unseen.
    pub gap_ms: ServerTime,
    /// Taps arriving this early are accepted, to absorb clock-sync error.
    pub early_ms: ServerTime,
    /// After a game of the show the TV is back on the hill this long before the climbers move, so the climb is seen.
    pub back_ms: ServerTime,
    /// The two level at the top type their estimate within this.
    pub guess_ms: ServerTime,
    pub guess_reveal_ms: ServerTime,
    /// The TV moves the climbers.
    pub moved_ms: ServerTime,
}

impl Default for HillConfig {
    fn default() -> Self {
        Self {
            steps: 20,
            start_step: 10,
            window_ms: 10_000.0,
            news_ms: 4_000.0,
            hint_ms: 15_000.0,
            reveal_ms: 3_000.0,
            verdict_ms: 15_000.0,
            solution_ms: 6_000.0,
            gap_ms: 400.0,
            back_ms: 2000.0,
            early_ms: 150.0,
            guess_ms: 20_000.0,
            guess_reveal_ms: 6_000.0,
            moved_ms: 4_000.0,
        }
    }
}

impl HillConfig {
    /// At the lobby's tempo: the hints, the window and the estimate.
    pub fn at(mut self, speed: GameSpeed) -> Self {
        self.hint_ms = speed.stretch(self.hint_ms);
        self.window_ms = speed.stretch(self.window_ms);
        self.guess_ms = speed.stretch(self.guess_ms);
        self
    }
}
