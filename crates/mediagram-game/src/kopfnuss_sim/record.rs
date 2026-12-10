//! What one simulated show leaves behind.

/// Which bots sit at the table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Mix {
    /// Sharp, Average and Weak players.
    Normal,
    /// Normal players with sleepy phones, leavers, latecomers and fumblers among them.
    Messy,
    /// Normal players with one who taps anything and one who never acts.
    Chaos,
}

#[derive(Debug, Clone, PartialEq)]
pub enum End {
    /// The show reached its awards ceremony.
    Ceremony,
    /// Nothing moved for 10 minutes, or the show passed 6 hours.
    Stuck { step: String, scene: String },
    /// A panic, with its message.
    Crash(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct StepRecord {
    pub title: String,
    pub minutes: f64,
    /// Why the step fell out, when it did.
    pub fell_out: Option<String>,
    /// Points the whole table gained in it.
    pub points: i32,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct HillRecord {
    pub rounds: u8,
    pub guesses: u32,
    pub critical_hits: u32,
    /// Votes at which a bot held on to its power plays instead of throwing one.
    pub kept: u32,
    /// Power plays thrown on the hill.
    pub thrown: u32,
    /// Where the winner stood by points when Gipfelsturm began, from 1.
    pub winner_start_rank: Option<u8>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ShowRecord {
    pub seed: u64,
    pub players: usize,
    pub mix: Mix,
    pub end: End,
    pub minutes: f64,
    pub steps: Vec<StepRecord>,
    /// Everyone's points at the end, highest first.
    pub totals: Vec<i32>,
    /// Everyone's points when Gipfelsturm began, highest first.
    pub before_hill: Vec<i32>,
    pub hill: Option<HillRecord>,
    /// Rules the show broke, each once.
    pub broken: Vec<String>,
    /// What every bot saw and did, when asked for.
    pub log: Vec<String>,
}

impl ShowRecord {
    pub(super) fn empty(seed: u64, players: usize, mix: Mix) -> Self {
        Self {
            seed,
            players,
            mix,
            end: End::Ceremony,
            minutes: 0.0,
            steps: Vec::new(),
            totals: Vec::new(),
            before_hill: Vec::new(),
            hill: None,
            broken: Vec::new(),
            log: Vec::new(),
        }
    }
}
