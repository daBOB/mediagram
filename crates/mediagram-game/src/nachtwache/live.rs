//! Live Spieltisch `Game` driver for **Nachtwache** (TV 3D scene + private phone views).
//!
//! Bridges the pure deterministic rule engine (`rules.rs`) and Host Director
//! (`host_director.rs`) to Spieltisch's `Game` trait:
//! - Opening 1-tap Edition Choice for the leader (Spuknacht 12+ vs. Blutnacht 18+)
//! - Real-time never-pausing countdown clock driven purely from `ctx.now`
//! - `Ask` + `HOUSE_GRACE_MS` absent-phone fallback via cautious bot (`bots.rs`)
//! - Strict privacy: key racks & card hands go ONLY to each player's own phone

use rand::Rng;

use super::board::TileId;
use super::host_director::HostEvent;
use super::live_config::NachtwacheConfig;
use super::rules::{GameOutcome, GameState, PendingDecision};
use crate::ask::Ask;
use crate::game::{ActionError, Game, GameCtx, ViewCtx};
use crate::protocol::{
    Action, Buzz, NachtwacheBanner, NachtwacheDiceRoll, PhoneScreen, PlayerId, Ranking, ServerTime, TvScene,
};
use crate::room_seats::Player;

pub struct NachtwacheGame {
    pub(super) cfg: NachtwacheConfig,
    /// PlayerIds in seat order (`0..seat_count`).
    pub(super) seat_players: Vec<PlayerId>,
    /// Leader player id (picks edition on Turn 0).
    pub(super) leader: PlayerId,
    pub(super) choosing_edition: bool,
    pub(super) edition_ask: Option<Ask>,
    pub(super) state: GameState,
    /// Last `ctx.now` timestamp at which 1 second was ticked off `state.remaining_secs`.
    pub(super) last_clock_tick_ms: ServerTime,
    /// Per-seat previous tile & movement timestamp for smooth 3D piece hops.
    pub(super) prev_tiles: Vec<TileId>,
    pub(super) moved_at: Vec<ServerTime>,
    /// Active single-player ask (or shared obedience deadline).
    pub(super) ask: Option<Ask>,
    pub(super) obedience_closes_at: Option<ServerTime>,
    pub(super) obedience_opened_at: ServerTime,
    /// Latest dice roll for 3D dice animation.
    pub(super) last_dice: Option<NachtwacheDiceRoll>,
    /// Latest Host interruption currently visible in the central portal.
    pub(super) active_host_event: Option<(HostEvent, ServerTime)>,
    /// Latest TV event banner (card draw, duel, key steal, fear draw).
    pub(super) banner: Option<(NachtwacheBanner, ServerTime)>,
    /// Ranking computed once `state.outcome` becomes `Some`.
    pub(super) ranking: Option<Ranking>,
}

impl NachtwacheGame {
    pub fn new(cfg: NachtwacheConfig, players: &[Player], now: ServerTime) -> Self {
        let seat_players: Vec<PlayerId> = players.iter().take(6).map(|p| p.id).collect();
        let leader = seat_players[0];
        let seed = cfg.seed.unwrap_or_else(|| rand::rng().random());
        let state = GameState::new(seed, seat_players.len(), cfg.rules.clone());
        let prev_tiles: Vec<TileId> = state.seats.iter().map(|s| s.tile).collect();
        let moved_at = vec![now; state.seats.len()];

        let choosing_edition = !cfg.skip_edition_pick;
        let edition_ask = if choosing_edition {
            Some(Ask::open(leader, now, Some(cfg.edition_pick_ms)))
        } else {
            None
        };

        let mut g = Self {
            cfg,
            seat_players,
            leader,
            choosing_edition,
            edition_ask,
            state,
            last_clock_tick_ms: now,
            prev_tiles,
            moved_at,
            ask: None,
            obedience_closes_at: None,
            obedience_opened_at: now,
            last_dice: None,
            active_host_event: None,
            banner: None,
            ranking: None,
        };
        if !g.choosing_edition {
            g.sync_ask(now);
        }
        g
    }

    pub(super) fn seat_of(&self, player: PlayerId) -> Option<usize> {
        self.seat_players.iter().position(|&id| id == player)
    }

    pub(super) fn player_of(&self, seat: usize) -> PlayerId {
        self.seat_players[seat]
    }

    pub(super) fn finalize_ranking(&mut self, outcome: GameOutcome) {
        let mut order: Vec<(usize, u8, u8, u8)> = self
            .state
            .seats
            .iter()
            .map(|s| {
                let won = matches!(outcome, GameOutcome::PlayerWon { seat, .. } if seat as usize == s.seat);
                (s.seat, u8::from(won), s.distinct_key_colors(), s.total_keys())
            })
            .collect();
        order.sort_by_key(|&(_, won, colors, keys)| std::cmp::Reverse((won, colors, keys)));
        self.ranking = Some(Ranking::in_order(
            order.into_iter().map(|(s, _, _, _)| self.player_of(s)),
        ));
    }
}

impl Game for NachtwacheGame {
    fn seats(&self) -> Option<Vec<PlayerId>> {
        Some(self.seat_players.clone())
    }

    fn on_action(&mut self, ctx: &mut GameCtx, player: PlayerId, action: &Action) -> Result<(), ActionError> {
        self.act(ctx, player, action)
    }

    fn on_tick(&mut self, ctx: &mut GameCtx) {
        self.tick(ctx);
    }

    fn phone_screen(&self, view: &ViewCtx, player: PlayerId) -> PhoneScreen {
        self.phone_view(view, player)
    }

    fn tv_scene(&self, _view: &ViewCtx) -> TvScene {
        self.tv_view()
    }

    fn ranking(&self, _players: &[Player]) -> Option<Ranking> {
        self.ranking.clone()
    }

    fn phone_buzz(&self, _view: &ViewCtx, player: PlayerId) -> Option<Buzz> {
        let seat = self.seat_of(player)?;
        if let Some(PendingDecision::HostObedience { pending_seats, .. }) = &self.state.pending
            && pending_seats.contains(&seat) {
                return Some(Buzz::Turn);
            }
        None
    }
}

#[cfg(test)]
#[path = "live_tests.rs"]
mod tests;
