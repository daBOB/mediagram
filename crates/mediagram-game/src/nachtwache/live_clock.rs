//! The never-pausing countdown, the ask and obedience windows it opens, and the House bot that
//! answers for an absent phone.

use super::bots::{decide, BotStyle};
use super::cards::Edition;
use super::live::NachtwacheGame;
use super::rules::{Decision, PendingDecision};
use crate::ask::Ask;
use crate::game::GameCtx;
use crate::protocol::ServerTime;

impl NachtwacheGame {
    fn acting_seat(&self) -> Option<usize> {
        match self.state.pending.as_ref()? {
            PendingDecision::RollOrEscape { seat, .. }
            | PendingDecision::ChooseMove { seat, .. }
            | PendingDecision::ChooseFlyTarget { seat, .. }
            | PendingDecision::ChooseDuelTarget { seat, .. }
            | PendingDecision::ChooseTargetPlayer { seat, .. }
            | PendingDecision::ChoosePenalty { seat, .. } => Some(*seat),
            PendingDecision::ChooseRouletteNumber { picker, .. } => Some(*picker),
            PendingDecision::HostObedience { .. } => None,
        }
    }

    pub(super) fn sync_ask(&mut self, open_at: ServerTime) {
        if self.state.is_over() {
            self.ask = None;
            self.obedience_closes_at = None;
            return;
        }
        if matches!(self.state.pending, Some(PendingDecision::HostObedience { .. })) {
            self.ask = None;
            if self.obedience_closes_at.is_none() {
                self.obedience_opened_at = open_at;
                self.obedience_closes_at = Some(open_at + self.cfg.obedience_ms);
            }
        } else {
            self.obedience_closes_at = None;
            self.ask = self
                .acting_seat()
                .map(|s| Ask::open(self.player_of(s), open_at, Some(self.cfg.ask_ms)));
        }
    }

    pub(super) fn apply_edition_choice(&mut self, edition: Edition, now: ServerTime) {
        self.choosing_edition = false;
        self.edition_ask = None;
        self.state.config.edition = edition;
        self.last_clock_tick_ms = now;
        self.sync_ask(now + self.cfg.chain_ms);
    }

    pub(super) fn tick(&mut self, ctx: &mut GameCtx) {
        if self.state.is_over() {
            return;
        }

        // Clear expired TV banners and finished Host portal appearances
        if let Some((_, until)) = &self.banner
            && ctx.now >= *until {
                self.banner = None;
            }
        if let Some((ev, until)) = &self.active_host_event
            && !ev.requires_obedience && ctx.now >= *until {
                self.active_host_event = None;
            }

        if self.choosing_edition {
            if self.edition_ask.is_some_and(|a| a.house_decides(ctx)) {
                self.apply_edition_choice(Edition::Teen, ctx.now);
            }
            return;
        }

        // Advance real-time countdown clock in whole seconds (never pauses during play!)
        let elapsed_ms = ctx.now - self.last_clock_tick_ms;
        if elapsed_ms >= 1000.0 {
            let secs = (elapsed_ms / 1000.0).floor() as u32;
            self.last_clock_tick_ms += f64::from(secs) * 1000.0;
            self.state.advance_clock(secs);
            self.ingest_events(ctx.now, ctx.players);
            if self.state.is_over() {
                self.sync_ask(ctx.now);
                return;
            }
            // If a Host interruption took over pending, sync the new ask/obedience window
            if matches!(self.state.pending, Some(PendingDecision::HostObedience { .. })) && self.obedience_closes_at.is_none() {
                self.sync_ask(ctx.now);
            }
        }

        // Handle Host Obedience deadline
        if let Some(deadline) = self.obedience_closes_at
            && ctx.now >= deadline {
                let _ = self.state.apply_decision(Decision::FinishHostObedience);
                self.active_host_event = None;
                self.ingest_events(ctx.now, ctx.players);
                self.sync_ask(ctx.now + self.cfg.chain_ms);
                return;
            }

        // Handle absent-player grace or ask clock expiry via cautious House bot
        if self.ask.is_some_and(|a| a.house_decides(ctx))
            && self.state.pending.is_some() {
                let dec = decide(&self.state, BotStyle::Cautious);
                let _ = self.state.apply_decision(dec);
                self.ingest_events(ctx.now, ctx.players);
                self.sync_ask(ctx.now + self.cfg.chain_ms);
            }
    }
}
