//! Nachtwache — real-time hosted horror board game (2–6 players) with two editions:
//! Spuknacht (12+ gothic horror) and Blutnacht (18+ blood, gore & creepy creatures).
//!
//! - `board`: exact 86-stone circular 6-realm board graph
//! - `cards`: single-source-of-truth character, host, Fate & adaptive Time card catalogue
//! - `host_director`: adaptive *Der Nachtwächter* 4-stage Host interruption scheduler
//! - `rules`: deterministic full game state machine
//! - `bots`: cautious/balanced/aggressive bots & Monte Carlo match simulator

pub mod board;
mod board_build;
mod board_layout;
mod board_moves;
pub mod bots;
mod bots_scoring;
mod bots_sim;
pub mod cards;
mod cards_fate;
mod cards_time;
pub mod host_director;
mod host_director_schedule;
pub(crate) mod live;
mod live_choices;
mod live_clock;
pub(crate) mod live_config;
mod live_events;
mod live_phone;
mod live_prompts;
mod live_tv;
pub mod rules;
mod rules_apply;
mod rules_decisions;
mod rules_duels;
mod rules_fate;
mod rules_fate_effects;
mod rules_host;
mod rules_keys;
mod rules_moves;
mod rules_picks;
mod rules_seat;
mod rules_setup;
mod rules_time;
mod rules_time_strikes;
mod rules_turns;
