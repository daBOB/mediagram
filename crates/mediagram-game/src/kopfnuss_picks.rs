//! A Kopfnuss vote: each phone votes a category and throws the power play it got by lot at someone,
//! and the host settles the vote once the clock runs out.

use rand::Rng;
use rand::rngs::StdRng;
use rand::seq::IndexedRandom;

use crate::protocol::{PlayerId, PowerPlay, ServerTime};

/// Where a phone is in its two taps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Step {
    Vote,
    Target,
    Done,
}

/// One player's picks this round.
#[derive(Debug, Clone)]
pub(crate) struct Sheet {
    /// The power play this player got by lot.
    pub play: PowerPlay,
    /// Who this player may target, frozen when the round starts.
    pub targets: Vec<PlayerId>,
    pub vote: Option<u8>,
    pub target: Option<PlayerId>,
    /// The power play went into the bag instead of at someone.
    pub kept: bool,
    /// The bag holds as many as it may, so "Behalten" is closed.
    pub bag_full: bool,
    /// When the current step's buttons opened; the phone keys its screen by it.
    pub step_at: ServerTime,
}

impl Sheet {
    pub(crate) fn step(&self) -> Step {
        match (self.vote, self.target) {
            (None, _) => Step::Vote,
            // Nobody to throw at: voting is all there is.
            _ if self.targets.is_empty() || self.kept => Step::Done,
            (_, None) => Step::Target,
            _ => Step::Done,
        }
    }

    /// Records tap `index` for the current step and opens the next one `gap`
    /// later; `false` for a tap that is no button, or comes more than `early`
    /// before this step opened (the second tap of a double tap).
    pub(crate) fn tap(&mut self, index: u8, offered_categories: usize, now: ServerTime, gap: ServerTime, early: ServerTime) -> bool {
        if now < self.step_at - early {
            return false;
        }
        let i = usize::from(index);
        match self.step() {
            Step::Vote if i < offered_categories => self.vote = Some(index),
            Step::Target if i < self.targets.len() => self.target = Some(self.targets[i]),
            // The key after the targets keeps the power play for Gipfelsturm.
            Step::Target if i == self.targets.len() && !self.bag_full => self.kept = true,
            _ => return false,
        }
        self.step_at = now + gap;
        true
    }
}

/// The majority's category. A tie goes to the last-placed player's vote when
/// they voted one of the tied options, otherwise a draw among the tied.
pub(crate) fn resolve_category(votes: &[(PlayerId, u8)], last_place: &[PlayerId], offered: usize, rng: &mut StdRng) -> u8 {
    let mut counts = vec![0usize; offered];
    for &(_, v) in votes {
        counts[usize::from(v)] += 1;
    }
    let max = counts.iter().copied().max().unwrap_or(0);
    if max == 0 {
        return rng.random_range(0..offered.max(1)) as u8;
    }
    let tied: Vec<u8> = (0..offered as u8).filter(|&c| counts[usize::from(c)] == max).collect();
    let mut chosen_by_last: Vec<u8> =
        votes.iter().filter(|(p, v)| last_place.contains(p) && tied.contains(v)).map(|&(_, v)| v).collect();
    chosen_by_last.sort_unstable();
    chosen_by_last.dedup();
    match (tied.as_slice(), chosen_by_last.as_slice()) {
        ([only], _) => *only,
        (_, [pick]) => *pick,
        _ => *tied.choose(rng).expect("max > 0 means one is tied"),
    }
}

#[cfg(test)]
#[path = "kopfnuss_picks_tests.rs"]
mod tests;
