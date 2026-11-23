//! Lebensweg, the life path up the Lebensberg for 2–6 players, on the rules
//! of the 2021 edition (Hasbro F0800, the user's own board): the board, the
//! rules engine, and a simulator that plays it with bots. Not on the shelf
//! yet: no views, and the game is not registered.

mod actions;
mod asks;
pub mod board;
pub mod bots;
pub mod cards;
mod fields;
mod layout;
mod numbers;
pub mod play;
pub mod rules;
mod stops;
mod stretch;
pub mod turn;
pub mod walk;

#[cfg(test)]
mod board_tests;
#[cfg(test)]
mod cards_tests;
#[cfg(test)]
mod walk_tests;
#[cfg(test)]
mod turn_tests;
