//! The night's draw from a pack of tap sets: a game's sets in random order, none played
//! twice in a night until the pack has run out, and only marked ones in kids mode.

use std::collections::HashSet;

use rand::Rng;
use rand::seq::SliceRandom;

use crate::tap_set_rules::Task;

/// One set as a pack file holds it.
pub(crate) trait PackSet {
    /// How the night's question history names the set.
    fn key(&self) -> String;
    /// Children can solve it.
    fn kids(&self) -> bool;
    fn task(&self) -> Task;
}

/// A game's `count` sets in random order; in kids mode only marked ones. Sets played tonight (`used`)
/// come back only once all that fit have been played; then those start over, this game's picks excepted.
pub(crate) fn draw<'a, S: PackSet>(pack: &'a [S], count: usize, kids_only: bool, rng: &mut impl Rng, used: &mut HashSet<String>) -> Vec<&'a S> {
    let fits: Vec<&'a S> = pack.iter().filter(|set| !kids_only || set.kids()).collect();
    // A game never plays a set twice, so it plays at most all that fit.
    let count = count.min(fits.len());
    let mut picked: Vec<&'a S> = Vec::with_capacity(count);
    while picked.len() < count {
        let unpicked = || fits.iter().copied().filter(|set| !picked.iter().any(|p| std::ptr::eq(*p, *set)));
        let mut fresh: Vec<&'a S> = unpicked().filter(|set| !used.contains(&set.key())).collect();
        if fresh.is_empty() {
            // Only these sets start over; the other games share `used` and keep their history.
            for set in unpicked() {
                used.remove(&set.key());
            }
            continue;
        }
        fresh.shuffle(rng);
        for set in fresh.into_iter().take(count - picked.len()) {
            used.insert(set.key());
            picked.push(set);
        }
    }
    picked
}

#[cfg(test)]
#[path = "tap_set_draw_tests.rs"]
mod tests;
