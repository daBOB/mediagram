//! Preisfrage: an odd article shows on the TV, everyone types its price on
//! their phone, and the closer a guess either way, the more it scores. Each
//! article opens with the article alone, then the keypads, then the reveal.

use std::collections::{BTreeMap, BTreeSet};

use crate::articles::{Article, MAX_CENTS};
pub use crate::preisfrage_config::PreisfrageConfig;
use crate::game::{ActionError, Game, GameCtx, ViewCtx};
use crate::preisfrage_rules::{round_rows, standings};
use crate::protocol::{Action, PhoneScreen, Placed, PlayerId, PriceRow, PriceStanding, Ranking, ServerTime, TvScene};
use crate::room_seats::Player;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Stage {
    /// The article shows at once; guesses count from `opens_at`.
    Guessing { opens_at: ServerTime, closes_at: ServerTime },
    Reveal { ends_at: ServerTime },
    Final,
}

pub struct PreisfrageGame {
    pub(crate) cfg: PreisfrageConfig,
    pub(crate) articles: Vec<Article>,
    /// When the prices were read, as the reveal shows it.
    pub(crate) checked: String,
    pub(crate) index: usize,
    pub(crate) stage: Stage,
    /// Who plays the current article: whoever was here when it opened.
    pub(crate) playing: BTreeSet<PlayerId>,
    pub(crate) guesses: BTreeMap<PlayerId, u32>,
    /// The current article's result, from its reveal on.
    pub(crate) rows: Vec<PriceRow>,
    pub(crate) totals: BTreeMap<PlayerId, u32>,
    pub(crate) booked: Vec<crate::points_book::Booked>,
}

impl PreisfrageGame {
    /// Prices up to `cfg.rounds` of `articles` in the order given.
    pub(crate) fn new(cfg: PreisfrageConfig, articles: Vec<Article>, checked: String, players: &[Player], now: ServerTime) -> Self {
        let articles: Vec<Article> = articles.into_iter().take(cfg.rounds).collect();
        let mut game = Self {
            cfg,
            articles,
            checked,
            index: 0,
            stage: Stage::Final,
            playing: BTreeSet::new(),
            guesses: BTreeMap::new(),
            rows: Vec::new(),
            totals: players.iter().map(|p| (p.id, 0)).collect(),
            booked: Vec::new(),
        };
        // Never empty from the factory, which the lobby stops without articles.
        if !game.articles.is_empty() {
            game.open(players, now);
        }
        game
    }

    pub(crate) fn article(&self) -> Option<&Article> {
        self.articles.get(self.index)
    }

    /// The standings follow the room's scores, which the admin's corrections change too.
    fn sync_totals(&mut self, players: &[Player]) {
        for p in players {
            if let Some(t) = self.totals.get_mut(&p.id) {
                *t = u32::try_from(p.score.max(0)).unwrap_or(0);
            }
        }
    }

    pub(crate) fn standings(&self) -> Vec<PriceStanding> {
        standings(&self.totals.iter().map(|(&p, &t)| (p, t)).collect::<Vec<_>>())
    }

    fn open(&mut self, players: &[Player], now: ServerTime) {
        self.guesses.clear();
        self.rows.clear();
        self.playing = players.iter().filter(|p| p.connected()).map(|p| p.id).collect();
        let opens_at = now + self.cfg.intro_ms;
        self.stage = Stage::Guessing { opens_at, closes_at: opens_at + self.cfg.guess_ms };
    }

    fn reveal(&mut self, players: &mut [Player], now: ServerTime) {
        let price = self.article().map_or(0, |a| a.cents);
        let guesses: Vec<(PlayerId, Option<u32>)> = self.playing.iter().map(|&p| (p, self.guesses.get(&p).copied())).collect();
        self.rows = round_rows(price, &guesses, self.cfg.exact_bonus);
        // each round's points are added, so a correction by the admin stays in the score
        for row in &self.rows {
            if let Some(p) = players.iter_mut().find(|p| p.id == row.player) {
                p.score += i32::try_from(row.points).unwrap_or(i32::MAX);
            }
        }
        self.sync_totals(players);
        let awards = self.rows.iter().map(|r| (r.player, i32::try_from(r.points).unwrap_or(i32::MAX))).collect();
        let label = self.article().map_or_else(|| format!("Artikel {}", self.index + 1), |a| a.name.clone());
        self.booked.push(crate::points_book::Booked::Question(crate::points_book::Question { label, awards, ..Default::default() }));
        self.stage = Stage::Reveal { ends_at: now + self.cfg.reveal_ms };
    }
}

impl Game for PreisfrageGame {
    fn sim_answer(&self, _view: &ViewCtx, _player: PlayerId) -> Option<crate::sim_answer::SimAnswer> {
        self.article().map(|a| crate::sim_answer::SimAnswer::Cents(a.cents))
    }

    fn on_action(&mut self, ctx: &mut GameCtx, player: PlayerId, action: &Action) -> Result<(), ActionError> {
        let Action::GuessPrice { cents } = *action else { return Err(ActionError::Ignored) };
        let Stage::Guessing { opens_at, .. } = self.stage else { return Err(ActionError::Ignored) };
        if ctx.now < opens_at || !self.playing.contains(&player) || self.guesses.contains_key(&player) {
            return Err(ActionError::Ignored);
        }
        if !(1..=MAX_CENTS).contains(&cents) {
            return Err(ActionError::NotAllowed("Das ist kein Preis."));
        }
        self.guesses.insert(player, cents);
        Ok(())
    }

    fn take_booked(&mut self) -> Vec<crate::points_book::Booked> {
        std::mem::take(&mut self.booked)
    }

    fn on_tick(&mut self, ctx: &mut GameCtx) {
        self.sync_totals(ctx.players);
        let now = ctx.now;
        match self.stage {
            Stage::Guessing { opens_at, closes_at } => {
                // Only players of this article who are here hold it open.
                let waiting =
                    ctx.players.iter().any(|p| p.connected() && self.playing.contains(&p.id) && !self.guesses.contains_key(&p.id));
                if now >= closes_at || (now >= opens_at && !waiting) {
                    self.reveal(ctx.players, now);
                }
            }
            Stage::Reveal { ends_at } if now >= ends_at => {
                if self.index + 1 < self.articles.len() {
                    self.index += 1;
                    self.open(ctx.players, now);
                } else {
                    self.stage = Stage::Final;
                }
            }
            _ => {}
        }
    }

    fn phone_screen(&self, _view: &ViewCtx, player: PlayerId) -> PhoneScreen {
        self.phone_view(player)
    }

    fn tv_scene(&self, _view: &ViewCtx) -> TvScene {
        self.tv_view()
    }

    fn ranking(&self, _players: &[Player]) -> Option<Ranking> {
        let Stage::Final = self.stage else { return None };
        let places = self.standings().into_iter().map(|s| Placed { player: s.player, place: s.place }).collect();
        Some(Ranking { places, side: false, hide_points: false })
    }
}

#[cfg(test)]
#[path = "preisfrage_tests.rs"]
pub(crate) mod tests;
