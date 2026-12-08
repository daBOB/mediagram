//! Gleich und Gleich: two topics on the TV, eight names on the phones. Every player
//! puts each name under one of the topics; the sets are in `questions/gleich-und-gleich.json`.

use std::sync::LazyLock;

use serde::Deserialize;

use crate::catalogue::{CatalogueEntry, Kids, Need, Seats};
use crate::factory::Night;
use crate::game::{Game, GameCtx};
use crate::host::ROOM_CAP;
use crate::protocol::LobbySettings;
use crate::tap_set_draw::{PackSet, start_from};
use crate::tap_set_rules::{Body, Task};

pub(crate) const NAME: &str = "Gleich und Gleich";

pub(crate) const ENTRY: CatalogueEntry = CatalogueEntry {
    // Everyone solves the set for themselves, so one player can play alone.
    name: NAME, seats: Seats::Range(1, ROOM_CAP), timed: true, sized: true,
    // The pack marks the sets children can solve; kids mode draws only those.
    kids: Kids::Plays, board: false, pads: false, needs: Need::Nothing, start,
};

fn start(night: &mut Night, ctx: &mut GameCtx, settings: &LobbySettings) -> Box<dyn Game> {
    start_from(&SETS, night, ctx, settings)
}

/// One set as written in `questions/gleich-und-gleich.json`.
#[derive(Debug, Deserialize)]
pub(crate) struct TopicSet {
    /// The left and the right topic.
    pub topics: [String; 2],
    /// Each topic's names, three to five, eight together.
    pub names: [Vec<String>; 2],
    /// Children can solve it; kids mode draws only such sets.
    #[serde(default)]
    pub kids: bool,
}

pub(crate) static SETS: LazyLock<Vec<TopicSet>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../questions/gleich-und-gleich.json")).expect("bundled sets parse"));

impl PackSet for TopicSet {
    fn key(&self) -> String {
        format!("gug:{}|{}", self.topics[0], self.topics[1])
    }

    fn kids(&self) -> bool {
        self.kids
    }

    fn task(&self) -> Task {
        let under = |topic: u8| self.names[usize::from(topic)].iter().map(move |name| (name.clone(), topic));
        Task { title: NAME, line: "Wohin gehört das?", body: Body::Topics { topics: self.topics.clone(), names: under(0).chain(under(1)).collect() } }
    }
}

#[cfg(test)]
#[path = "gleich_und_gleich_tests.rs"]
mod tests;
