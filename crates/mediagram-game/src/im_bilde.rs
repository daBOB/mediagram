//! Im Bilde: the picture questions of `questions/outquizzed.json`, played as a buzzer round. As in the
//! show they come from, a game shows pictures of one category.

use std::collections::HashSet;
use std::sync::LazyLock;

use rand::rngs::StdRng;
use rand::seq::{IndexedRandom, SliceRandom};
use rand::{Rng, SeedableRng};
use serde::Deserialize;

use crate::buzz_round::{BuzzRoundConfig, BuzzRoundGame, Picture};
use crate::catalogue::{CatalogueEntry, Kids, Need, Seats};
use crate::factory::Night;
use crate::game::{Game, GameCtx};
use crate::general::IMAGE_DIR;
use crate::host::ROOM_CAP;
use crate::protocol::LobbySettings;

pub(crate) const NAME: &str = "Im Bilde";
const PREFIX: &str = "bild:";

/// One picture question of the Outquizzed pack. The pack's other kinds (lists, estimates) lack some
/// of these fields, so every one has a default and the filter below keeps only complete pictures.
#[derive(Debug, Deserialize)]
pub(crate) struct Shot {
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub category: String,
    /// What the TV asks, the same for the whole category.
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub correct: String,
    #[serde(default)]
    pub also: Vec<String>,
    #[serde(default)]
    pub image: String,
}

/// Every entry of the Outquizzed pack; Gipfelsturm takes its estimates.
pub(crate) fn outquizzed() -> Vec<Shot> {
    serde_json::from_str(include_str!("../questions/outquizzed.json")).expect("bundled questions parse")
}

/// Only the entries with a picture.
pub(crate) static SHOTS: LazyLock<Vec<Shot>> = LazyLock::new(|| {
    outquizzed().into_iter().filter(|s| s.kind == "bild" && !s.image.is_empty() && !s.correct.is_empty()).collect()
});

pub(crate) const ENTRY: CatalogueEntry = CatalogueEntry {
    // Everyone buzzes for themselves, so one player can play alone.
    name: NAME, seats: Seats::Range(1, ROOM_CAP), timed: true, sized: true,
    // The pack is not checked for children.
    kids: Kids::Barred, board: false, pads: false, needs: Need::Nothing, start,
};

fn start(night: &mut Night, ctx: &mut GameCtx, settings: &LobbySettings) -> Box<dyn Game> {
    let cfg = BuzzRoundConfig::default().at(settings.speed).sized(settings.length);
    let shown = pictures(cfg.pictures, &mut StdRng::from_os_rng(), &mut night.history());
    Box::new(BuzzRoundGame::new(cfg, NAME, shown, ctx.players, ctx.now))
}

fn key(s: &Shot) -> String {
    format!("{PREFIX}{}", s.image)
}

/// `count` pictures of one category, drawn among the categories that still have that many not shown
/// tonight; when none has, the pack starts over, the other packs' history kept.
pub(crate) fn pictures(count: usize, rng: &mut impl Rng, used: &mut HashSet<String>) -> Vec<Picture> {
    let fresh_in = |used: &HashSet<String>, category: &str| -> Vec<&'static Shot> {
        SHOTS.iter().filter(|s| s.category == category && !used.contains(&key(s))).collect()
    };
    let mut categories: Vec<&str> = SHOTS.iter().map(|s| s.category.as_str()).collect();
    categories.sort_unstable();
    categories.dedup();
    let open = |used: &HashSet<String>| -> Vec<&str> { categories.iter().copied().filter(|c| fresh_in(used, c).len() >= count).collect() };
    if open(used).is_empty() {
        used.retain(|k| !k.starts_with(PREFIX));
    }
    // A game longer than any category plays the largest one.
    let largest = categories.iter().copied().max_by_key(|c| fresh_in(used, c).len());
    let Some(category) = open(used).choose(rng).copied().or(largest) else { return Vec::new() };
    let mut shown = fresh_in(used, category);
    shown.shuffle(rng);
    shown.truncate(count);
    used.extend(shown.iter().map(|s| key(s)));
    shown
        .into_iter()
        .map(|s| Picture {
            image: format!("/{IMAGE_DIR}/{}", s.image),
            ask: s.text.clone(),
            category: Some(s.category.clone()),
            answer: s.correct.clone(),
            also: s.also.clone(),
        })
        .collect()
}

#[cfg(test)]
#[path = "im_bilde_tests.rs"]
mod tests;
