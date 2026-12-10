//! What a right action on a player's current screen would be, for the simulation's bots only: the room and
//! the phones never ask for it, so it changes nothing in play.

/// A right action, in the terms of the screen it answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimAnswer {
    /// The right answer key.
    Key(u8),
    /// Preisfrage's price.
    Cents(u32),
    /// Gipfelsturm's estimate.
    Hundredths(u32),
    /// The next right tap of a tap set.
    Tap { step: u8, pick: u8 },
}

#[cfg(test)]
#[path = "sim_answer_tests.rs"]
mod tests;
