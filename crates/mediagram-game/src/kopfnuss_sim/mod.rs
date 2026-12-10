//! The Kopfnuss simulation: bots play whole shows through the real room on the simulation's own clock, to
//! see whether a show finishes, how long it takes, how the points come out, and where it gets stuck.

mod board_bot;
mod bot;
mod power;
mod record;
mod report;
mod sample;
mod screens;
mod seats;
mod show;
mod table;
mod tv_read;
mod watch;

pub use bot::BotKind;
pub use record::{End, HillRecord, Mix, ShowRecord, StepRecord};
pub use report::report;
pub use show::{ShowSetup, play_show};
pub use table::Material;
