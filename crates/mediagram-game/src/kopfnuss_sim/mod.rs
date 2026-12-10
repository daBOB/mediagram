//! The Kopfnuss simulation: bots play whole shows through the real room on the simulation's own clock, to
//! see whether a show finishes, how long it takes, how the points come out, and where it gets stuck.

mod bot;
mod power;
mod screens;
mod table;

pub use bot::BotKind;
pub use table::Material;
pub(crate) use table::Table;
