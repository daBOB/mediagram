//! The night's draw from a pack of tap sets: a game's sets in random order, none played
//! twice in a night until the pack has run out, and only marked ones in kids mode.

use std::collections::HashSet;

use rand::seq::SliceRandom;
use rand::Rng;

use crate::factory::Night;
use crate::game::{Game, GameCtx};
use crate::protocol::LobbySettings;
use crate::tap_set::{TapSetConfig, TapSetGame};
use crate::tap_set_rules::Task;

/// One set as a pack file holds it.
pub(crate) trait PackSet {
    /// How the night's question history names the set.
    fn key(&self) -> String;
    /// Children can solve it.
    fn kids(&self) -> bool;
    /// The set as played; `rng` is the night's, so a seeded night draws the same names again.
    fn task(&self, rng: &mut impl Rng) -> Task;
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

/// A game of `pack` at the lobby's tempo and length; its sets count as played tonight.
pub(crate) fn start_from<S: PackSet>(pack: &[S], night: &mut Night, ctx: &mut GameCtx, settings: &LobbySettings) -> Box<dyn Game> {
    let sets = TapSetConfig::default().sized(settings.length).sets;
    start_sets(pack, sets, night, ctx, settings)
}

/// A game of `sets` sets of `pack` at the lobby's tempo, as the Kopfnuss show plays one set.
pub(crate) fn start_sets<S: PackSet>(pack: &[S], sets: usize, night: &mut Night, ctx: &mut GameCtx, settings: &LobbySettings) -> Box<dyn Game> {
    let cfg = TapSetConfig { sets, ..TapSetConfig::default().at(settings.speed) };
    let mut rng = night.rng();
    let tasks = draw(pack, cfg.sets, settings.kids_only, &mut rng, &mut night.history()).into_iter().map(|set| set.task(&mut rng)).collect();
    Box::new(TapSetGame::new(cfg, tasks, ctx.players, ctx.now, rng))
}

#[cfg(test)]
#[path = "tap_set_draw_tests.rs"]
mod tests;
