//! Nachtwache — real-time hosted horror board game (2–6 players) with two editions:
//! Spuknacht (12+ gothic horror) and Blutnacht (18+ blood, gore & creepy creatures).
//!
//! - `board`: exact 86-stone circular 6-realm board graph
//! - `cards`: single-source-of-truth character, host, Fate & adaptive Time card catalogue
//! - `host_director`: adaptive *Der Nachtwächter* 4-stage Host interruption scheduler
//! - `rules`: deterministic full game state machine
//! - `bots`: cautious/balanced/aggressive bots & Monte Carlo match simulator

pub mod board;
pub mod bots;
pub mod cards;
pub mod host_director;
pub(crate) mod live;
pub(crate) mod live_config;
pub mod rules;
