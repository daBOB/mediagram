//! What a guest round adds to the show: a prize by place, or its own points.

use std::collections::BTreeMap;

use crate::kopfnuss_show::Pays;
use crate::protocol::{PlayerId, Ranking, ShowRow};

/// The first three places' prizes; everyone else ranked gets [`REST`].
const PODIUM: [i32; 3] = [3000, 2000, 1000];
const REST: i32 = 500;

/// The prize of `place` for a player who gained `gained` in the round: no points, no podium.
pub(crate) fn prize(place: u8, gained: i32) -> i32 {
    if gained <= 0 {
        return REST;
    }
    PODIUM.get(usize::from(place).wrapping_sub(1)).copied().unwrap_or(REST)
}

/// The rows of the standings after a round: every ranked player with what they get and their new total,
/// highest total first. `gained` is the round's own points, `before` the show's totals before it.
pub(crate) fn settle(ranking: &Ranking, pays: Pays, gained: &BTreeMap<PlayerId, i32>, before: &BTreeMap<PlayerId, i32>) -> Vec<ShowRow> {
    let mut rows: Vec<ShowRow> = ranking
        .places
        .iter()
        .map(|placed| {
            let own = gained.get(&placed.player).copied().unwrap_or(0);
            let (place, gain) = match pays {
                Pays::Prize => (Some(placed.place), prize(placed.place, own)),
                Pays::Own => (None, own),
            };
            let total = before.get(&placed.player).copied().unwrap_or(0) + gain;
            ShowRow { player: placed.player, place, gained: gain, total }
        })
        .collect();
    rows.sort_by_key(|r| std::cmp::Reverse(r.total));
    rows
}

#[cfg(test)]
#[path = "kopfnuss_prizes_tests.rs"]
mod tests;
