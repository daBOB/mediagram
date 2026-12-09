//! Eulenspiegel: picture puzzles, each a word or a saying drawn literally, played as a buzzer round.
//! The puzzles are in `questions/eulenspiegel.json`; their pictures live in `client/public/fragen/`.

use std::collections::HashSet;
use std::sync::LazyLock;

use rand::rngs::StdRng;
use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use serde::Deserialize;

use crate::buzz_round::{BuzzRoundConfig, BuzzRoundGame, Picture};
use crate::catalogue::{CatalogueEntry, Kids, Need, Seats};
use crate::factory::Night;
use crate::game::{Game, GameCtx};
use crate::general::IMAGE_DIR;
use crate::host::ROOM_CAP;
use crate::protocol::LobbySettings;

pub(crate) const NAME: &str = "Eulenspiegel";
const ASK: &str = "Welcher Begriff steckt im Bild?";
const PREFIX: &str = "eul:";

/// One puzzle as written in `questions/eulenspiegel.json`.
#[derive(Debug, Deserialize)]
pub(crate) struct Rebus {
    pub id: String,
    pub image: String,
    pub answer: String,
    #[serde(default)]
    pub also: Vec<String>,
}

pub(crate) static REBUSES: LazyLock<Vec<Rebus>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../questions/eulenspiegel.json")).expect("bundled puzzles parse"));

pub(crate) const ENTRY: CatalogueEntry = CatalogueEntry {
    // Everyone buzzes for themselves, so one player can play alone.
    name: NAME, seats: Seats::Range(1, ROOM_CAP), timed: true, sized: true,
    // Nobody has checked the pictures for children.
    kids: Kids::Barred, board: false, pads: false, needs: Need::Nothing, start,
};

fn start(night: &mut Night, ctx: &mut GameCtx, settings: &LobbySettings) -> Box<dyn Game> {
    let cfg = BuzzRoundConfig::default().at(settings.speed).sized(settings.length);
    let shown = pictures(cfg.pictures, &mut StdRng::from_os_rng(), &mut night.history());
    Box::new(BuzzRoundGame::new(cfg, NAME, shown, ctx.players, ctx.now))
}

fn key(r: &Rebus) -> String {
    format!("{PREFIX}{}", r.id)
}

/// A game's `count` puzzles in random order, none shown tonight (`used`); when too few are left
/// the pack starts over, the other packs' history kept.
pub(crate) fn pictures(count: usize, rng: &mut impl Rng, used: &mut HashSet<String>) -> Vec<Picture> {
    let count = count.min(REBUSES.len());
    let mut fresh: Vec<&Rebus> = REBUSES.iter().filter(|r| !used.contains(&key(r))).collect();
    if fresh.len() < count {
        used.retain(|k| !k.starts_with(PREFIX));
        fresh = REBUSES.iter().collect();
    }
    fresh.shuffle(rng);
    fresh.truncate(count);
    used.extend(fresh.iter().map(|r| key(r)));
    fresh
        .into_iter()
        .map(|r| Picture {
            key: key(r),
            image: format!("/{IMAGE_DIR}/{}", r.image),
            ask: ASK.into(),
            category: None,
            answer: r.answer.clone(),
            also: r.also.clone(),
        })
        .collect()
}

#[cfg(test)]
#[path = "eulenspiegel_tests.rs"]
mod tests;
