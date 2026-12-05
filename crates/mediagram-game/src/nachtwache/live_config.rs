//! Live timings, lobby configuration, and Spieltisch catalogue registration for **Nachtwache**.

use super::live::NachtwacheGame;
use super::rules::RulesConfig;
use crate::catalogue::{CatalogueEntry, Kids, Need, Seats};
use crate::protocol::{GameLength, GameSpeed};

#[derive(Debug, Clone)]
pub struct NachtwacheConfig {
    pub rules: RulesConfig,
    /// Decision clock for normal prompts (scaled by lobby Tempo).
    pub ask_ms: f64,
    /// Urgent obedience window for "JA, MEIN WÄCHTER!" (scaled by lobby Tempo).
    pub obedience_ms: f64,
    /// Opening edition-choice window for the leader (defaults to Spuknacht on timeout).
    pub edition_pick_ms: f64,
    /// Anti-double-tap guard between chained prompts.
    pub chain_ms: f64,
    /// Early-tap tolerance for client clock skew.
    pub early_ms: f64,
    /// How long a TV banner stays visible.
    pub banner_ms: f64,
    /// How long a non-obedience Host appearance stays up on the portal.
    pub host_show_ms: f64,
    /// Optional deterministic seed for tests.
    pub seed: Option<u64>,
    /// Skip the opening edition-pick screen (tests).
    pub skip_edition_pick: bool,
}

impl Default for NachtwacheConfig {
    fn default() -> Self {
        Self {
            rules: RulesConfig::default(),
            ask_ms: 25_000.0,
            obedience_ms: 8_000.0,
            edition_pick_ms: 15_000.0,
            chain_ms: 350.0,
            early_ms: 150.0,
            banner_ms: 4_500.0,
            host_show_ms: 6_000.0,
            seed: None,
            skip_edition_pick: false,
        }
    }
}

impl NachtwacheConfig {
    pub fn sized(mut self, length: GameLength) -> Self {
        self.rules = RulesConfig::for_length(self.rules.edition, length);
        self
    }

    pub fn at(mut self, speed: GameSpeed) -> Self {
        self.ask_ms = speed.stretch(self.ask_ms);
        self.obedience_ms = speed.stretch(self.obedience_ms);
        self
    }
}

pub(crate) const ENTRY: CatalogueEntry = CatalogueEntry {
    name: "Nachtwache",
    seats: Seats::Range(2, 6),
    timed: true,
    sized: true,
    kids: Kids::Barred,
    board: false,
    pads: false,
    needs: Need::Nothing,
    start: |_, ctx, settings| {
        let cfg = NachtwacheConfig::default().at(settings.speed).sized(settings.length);
        Box::new(NachtwacheGame::new(cfg, ctx.players, ctx.now))
    },
};
