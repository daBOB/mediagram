//! Feldzug, the territory-conquest game for 2–6 players (plan:
//! `plans/261124-1540-feldzug/`): the map as data and the rules engine.
//! Rules carry their number (R1–R29) from the plan's research file
//! `research/original-rules-and-board-structure.md`. Not on the shelf yet: no
//! live game, no views, and the game is not registered.
#![deny(missing_docs)]

pub mod battle;
pub mod bots;
pub mod cards;
pub mod neutral;
pub mod numbers;
pub mod play;
pub mod shape;
pub mod table;
pub mod trade;
pub mod turn;
pub mod world;

#[cfg(test)]
mod battle_tests;
#[cfg(test)]
mod bots_tests;
#[cfg(test)]
mod cards_tests;
#[cfg(test)]
mod neutral_tests;
#[cfg(test)]
mod play_tests;
#[cfg(test)]
mod shape_tests;
#[cfg(test)]
mod table_tests;
#[cfg(test)]
mod trade_tests;
#[cfg(test)]
mod turn_tests;
#[cfg(test)]
mod world_tests;

/// A territory: its index in [`world::World::lands`].
pub type Land = u8;

/// A seat at the table: its index in [`table::Table::reserve`]. The neutral army of the two-player game is a seat too.
pub type Seat = u8;

/// Why the rules refuse a move.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Illegal {
    /// The map has no such territory.
    NoSuchLand,
    /// The territory is already claimed (R7).
    Taken,
    /// The territory belongs to someone else.
    NotYours,
    /// An attack on the attacker's own territory (R17).
    OwnLand,
    /// The two territories do not touch (R17, R23).
    NotLinked,
    /// Too few armies or cards for what was asked.
    TooFew,
    /// More armies or dice than the rules allow.
    TooMany,
    /// The three cards are not a set (R13).
    NotASet,
    /// A set must be traded first (R14, R22).
    MustTrade,
    /// A captured territory waits for its armies (R20).
    MustOccupy,
    /// Not at this point of the turn (R9).
    NotNow,
}
