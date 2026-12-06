//! Every number of the rulebook in one place, so a variant or a test changes one value.

/// The rulebook's numbers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rules {
    /// Starting armies of each seat for 2–6 players: 40 with the neutral army (R25), then 35, 30, 25, 20 (R6).
    pub start_armies: [u16; 5],
    /// New armies are never fewer than this (R10).
    pub min_income: u16,
    /// One new army per this many territories, fraction dropped (R10).
    pub lands_per_army: u16,
    /// What the first six sets traded by anyone pay (R15).
    pub set_values: [u16; 6],
    /// Each later set pays this much more than the one before (R15).
    pub set_step: u16,
    /// Extra armies on a traded card's territory the player holds, once a turn (R16).
    pub land_card_armies: u16,
    /// With this many cards at the beginning of a turn a set must be traded (R14).
    pub must_trade_at: usize,
    /// Cards won from a beaten player that bring the hand to this many must be traded at once (R22) …
    pub trade_down_from: usize,
    /// … until the hand holds this many or fewer (R22).
    pub trade_down_to: usize,
}

impl Default for Rules {
    fn default() -> Self {
        Self {
            start_armies: [40, 35, 30, 25, 20],
            min_income: 3,
            lands_per_army: 3,
            set_values: [4, 6, 8, 10, 12, 15],
            set_step: 5,
            land_card_armies: 2,
            must_trade_at: 5,
            trade_down_from: 6,
            trade_down_to: 4,
        }
    }
}
