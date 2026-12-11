//! The simulation's players: each reads its own phone and acts on it like a person of its kind, once per new
//! screen, at its own speed and right at its own rate.

use std::collections::BTreeMap;

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use super::screens::{read, screen_key};
use crate::protocol::{Action, PhoneScreen, PhoneView, ServerTime};
use crate::sim_answer::SimAnswer;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BotKind {
    Sharp,
    Average,
    Weak,
    /// An average player whose phone sleeps now and then.
    Sleepy,
    /// An average player who leaves for good partway through.
    Leaver,
    /// An average player who joins after the show started.
    Latecomer,
    /// An average player who double-taps and taps keys that are not there.
    Fumbler,
    /// Taps anything at any time.
    Chaos,
    /// Never acts.
    Silent,
}

impl BotKind {
    /// How often it knows the answer.
    pub fn rate(self) -> f64 {
        match self {
            BotKind::Sharp => 0.75,
            BotKind::Weak => 0.25,
            BotKind::Chaos | BotKind::Silent => 0.0,
            _ => 0.5,
        }
    }

    /// How long it takes to act, in ms.
    fn delay(self) -> (ServerTime, ServerTime) {
        match self {
            BotKind::Sharp => (1_000.0, 4_000.0),
            BotKind::Weak => (4_000.0, 12_000.0),
            _ => (2_000.0, 8_000.0),
        }
    }
}

/// What the whole table can see, from the TV: the standings, the hill, the show's step, and (for a Letztes
/// Wort host weighing an answer) how good each player is.
#[derive(Debug, Clone, Default)]
pub(crate) struct Public {
    pub scores: Vec<(String, i32)>,
    pub steps: Vec<(String, u8)>,
    pub rates: BTreeMap<String, f64>,
    pub show_step: usize,
}

pub(crate) struct Bot {
    pub kind: BotKind,
    pub(super) rng: StdRng,
    /// The screen it last acted on, so a screen that only updates is not answered twice.
    last: Option<String>,
    /// Whether it knew the answer it buzzed, for judging itself.
    pub(super) knew: bool,
}

impl Bot {
    pub(crate) fn new(kind: BotKind, seed: u64) -> Self {
        Self { kind, rng: StdRng::seed_from_u64(seed), last: None, knew: false }
    }

    /// Whether it knows this one, at its rate.
    pub(super) fn knows(&mut self) -> bool {
        self.rng.random_bool(self.kind.rate())
    }

    /// The bot's taps on `view`, each with when to send it; empty when it does nothing. Asked on every view, it
    /// acts once per new screen.
    pub(crate) fn decide(&mut self, view: &PhoneView, answer: Option<SimAnswer>, public: &Public, now: ServerTime) -> Vec<(ServerTime, Action)> {
        if matches!(self.kind, BotKind::Silent | BotKind::Chaos) {
            return Vec::new();
        }
        let Some(key) = screen_key(&view.screen) else { return Vec::new() };
        if self.last.as_deref() == Some(key.as_str()) {
            return Vec::new();
        }
        self.last = Some(key);
        let Some((opens_at, action)) = read(self, view, answer, public) else { return Vec::new() };
        let (low, high) = self.kind.delay();
        // A phone in the way of power plays takes longer to get through.
        let slowed = match &view.screen {
            PhoneScreen::Choice { tricks, .. } => 1_500.0 * tricks.len() as f64,
            _ => 0.0,
        };
        let at = opens_at.max(now) + self.rng.random_range(low..=high) + slowed;
        let too_late = closes_at(&view.screen).is_some_and(|c| at > c);
        if too_late || (self.kind == BotKind::Weak && self.rng.random_bool(0.2)) {
            return Vec::new();
        }
        let mut taps = vec![(at, action.clone())];
        if self.kind == BotKind::Fumbler {
            taps.push((at + self.rng.random_range(100.0..=200.0), action));
        }
        taps
    }

    /// A random tap of a Chaos player, whatever its screen shows; never a lobby or settings action.
    pub(crate) fn chaos(&mut self) -> Action {
        // Also what no phone would send: nothing, past the keypad's end, a key that is not there.
        match self.rng.random_range(0..4) {
            0 => Action::Choose { index: self.rng.random_range(0..=40), at: 0.0 },
            1 => Action::GuessPrice { cents: self.edge(crate::MAX_CENTS) },
            2 => Action::Estimate { hundredths: self.edge(crate::kopfnuss_hill_material::ESTIMATE_MAX) },
            _ => Action::SetTap { step: self.rng.random_range(0..=10), pick: self.rng.random_range(0..=10) },
        }
    }

    /// A number for a keypad that takes 1 to `max`: nothing, one past the end, or anything up to twice it.
    fn edge(&mut self, max: u32) -> u32 {
        match self.rng.random_range(0..3) {
            0 => 0,
            1 => max + 1,
            _ => self.rng.random_range(1..=2 * max),
        }
    }

    /// One tap in ten of a Fumbler goes to a key that is not there.
    pub(crate) fn stray(&mut self) -> Option<Action> {
        (self.kind == BotKind::Fumbler && self.rng.random_bool(0.1)).then_some(Action::Choose { index: 40, at: 0.0 })
    }
}

fn closes_at(screen: &PhoneScreen) -> Option<ServerTime> {
    match screen {
        PhoneScreen::Choice { closes_at, .. } => *closes_at,
        PhoneScreen::Price { keypad } => Some(keypad.closes_at),
        PhoneScreen::Estimate { keypad } => Some(keypad.closes_at),
        _ => None,
    }
}

#[cfg(test)]
#[path = "bot_tests.rs"]
mod tests;
