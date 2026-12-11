//! Der Reihe nach: five items on the phones, tapped in the right order. A set is five
//! events in order of time or the five parts of a sentence; they are in `questions/der-reihe-nach.json`.

use std::sync::LazyLock;

use serde::Deserialize;

use crate::catalogue::{CatalogueEntry, Kids, Need, Seats};
use crate::factory::Night;
use crate::game::{Game, GameCtx};
use crate::host::ROOM_CAP;
use crate::protocol::LobbySettings;
use crate::tap_set_draw::{PackSet, start_from};
use crate::tap_set_rules::{Body, Task};

pub(crate) const NAME: &str = "Der Reihe nach";

pub(crate) const ENTRY: CatalogueEntry = CatalogueEntry {
    // Everyone solves the set for themselves, so one player can play alone.
    name: NAME, seats: Seats::Range(1, ROOM_CAP), timed: true, sized: true,
    // The pack marks the sets children can solve; kids mode draws only those.
    kids: Kids::Plays, board: false, pads: false, needs: Need::Nothing, start,
};

fn start(night: &mut Night, ctx: &mut GameCtx, settings: &LobbySettings) -> Box<dyn Game> {
    start_from(&SETS, night, ctx, settings)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum OrderKind {
    /// Happenings, the earliest first.
    Events,
    /// The parts of a saying, quote or song line.
    Sentence,
}

/// One set as written in `questions/der-reihe-nach.json`.
#[derive(Debug, Deserialize)]
pub(crate) struct OrderSet {
    pub kind: OrderKind,
    /// In the right order.
    pub items: [String; 5],
    /// An event set's five years, a year before Christ negative; a sentence has none.
    #[serde(default)]
    pub years: Vec<i32>,
    /// Children can solve it; kids mode draws only such sets.
    #[serde(default)]
    pub kids: bool,
}

pub(crate) static SETS: LazyLock<Vec<OrderSet>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../questions/der-reihe-nach.json")).expect("bundled sets parse"));

/// A year as the reveal writes it: 1969 → "1969", -44 → "44 v. Chr.".
pub(crate) fn year_text(year: i32) -> String {
    if year < 0 { format!("{} v. Chr.", -year) } else { year.to_string() }
}

impl PackSet for OrderSet {
    fn key(&self) -> String {
        format!("drn:{}", self.items.join("|"))
    }

    fn kids(&self) -> bool {
        self.kids
    }

    fn task(&self, _rng: &mut impl rand::Rng) -> Task {
        let line = match self.kind {
            OrderKind::Events => "Was war zuerst?",
            OrderKind::Sentence => "Wie geht der Satz?",
        };
        let note = |i: usize| self.years.get(i).map_or_else(String::new, |&year| year_text(year));
        let items = self.items.iter().enumerate().map(|(i, item)| (item.clone(), note(i))).collect();
        Task { title: NAME, line, body: Body::Order { items } }
    }
}

#[cfg(test)]
#[path = "der_reihe_nach_tests.rs"]
mod tests;
