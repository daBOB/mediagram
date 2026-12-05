//! Turn flow: the countdown clock, which seat's turn opens next (skips, freezes, Black Hole
//! escape), and the Fear draw at the Gate that can end the game.

use rand::Rng;

use super::board::GATE_THRESHOLD_ID;
use super::cards::DECK;
use super::rules::{GameEvent, GameOutcome, GameState, PendingDecision};

impl GameState {
    /// Advances the real-time countdown clock by `elapsed_secs`.
    /// Prunes expired Time cards, triggers Host interruptions when due, and ends the game at `00:00`.
    pub fn advance_clock(&mut self, elapsed_secs: u32) {
        if self.is_over() || elapsed_secs == 0 {
            return;
        }
        self.remaining_secs = self.remaining_secs.saturating_sub(elapsed_secs);

        // Expire global block_key_gain window
        if let Some(until) = self.block_key_gain_until
            && self.remaining_secs < until {
                self.block_key_gain_until = None;
            }

        // Unfreeze seats whose freeze clock expired & prune expired Time cards from hands
        let rem = self.remaining_secs;
        let tot = self.config.total_secs;
        for s in &mut self.seats {
            if let Some(until) = s.frozen_until_rem_secs
                && rem <= until {
                    s.frozen_until_rem_secs = None;
                }
            s.time_hand.retain(|&idx| !DECK.time_cards[idx].trigger.is_expired(rem, tot));
        }

        if self.remaining_secs == 0 {
            let out = GameOutcome::HostWon;
            self.outcome = Some(out);
            self.pending = None;
            self.events.push(GameEvent::GameEnded(out));
            return;
        }

        // Only trigger a new Host interruption when not already inside a Host Obedience check
        if !matches!(self.pending, Some(PendingDecision::HostObedience { .. }))
            && let Some(beat) = self.host.poll(self.remaining_secs, self.config.total_secs) {
                self.trigger_host_beat(beat);
            }
    }

    pub(super) fn open_turn_for_active(&mut self) {
        if self.is_over() {
            return;
        }
        // Skip seats that are frozen or have skip_turns (guard against infinite loop if everyone is skipped).
        let n = self.seats.len();
        for _ in 0..n {
            let s = &mut self.seats[self.active_seat];
            if s.skip_turns > 0 {
                s.skip_turns -= 1;
                self.active_seat = (self.active_seat + 1) % n;
                continue;
            }
            if let Some(until) = s.frozen_until_rem_secs {
                if self.remaining_secs > until {
                    self.active_seat = (self.active_seat + 1) % n;
                    continue;
                }
                s.frozen_until_rem_secs = None;
            }
            break;
        }

        let seat = self.active_seat;

        // Finale check: if standing ready on Gate Threshold with all 6 keys & no Black Key -> draw a Fear slip!
        if self.seats[seat].at_gate_ready {
            if self.seats[seat].can_enter_gate() && self.seats[seat].tile == GATE_THRESHOLD_ID {
                self.resolve_fear_draw(seat);
                return;
            } else {
                self.seats[seat].at_gate_ready = false;
            }
        }

        // Black Hole check: holding a key of your own realm color auto-escapes on your turn!
        if self.seats[seat].in_black_hole {
            let own_r = self.seats[seat].realm.index();
            if self.config.own_key_escapes_black_hole && self.seats[seat].keys[own_r] > 0 {
                self.seats[seat].in_black_hole = false;
                self.events.push(GameEvent::EscapedBlackHole {
                    seat,
                    reason: "own_realm_key",
                });
            }
        }

        let s = &self.seats[seat];
        let max_dice = if s.plague || s.in_black_hole { 1 } else { 2 };
        let can_use_escape_card = s.in_black_hole && s.has_escape_fate().is_some();
        self.pending = Some(PendingDecision::RollOrEscape {
            seat,
            in_black_hole: s.in_black_hole,
            max_dice,
            can_use_escape_card,
        });
    }

    fn resolve_fear_draw(&mut self, seat: usize) {
        self.seats[seat].fear_draws += 1;
        // Draw from slips this player has not yet eliminated (escalating tension on every Gate trip!).
        let pool: Vec<usize> = self
            .fear_bowl
            .iter()
            .copied()
            .filter(|id| !self.seats[seat].tried_fears.contains(id))
            .collect();
        let draw_pool = if pool.is_empty() { &self.fear_bowl } else { &pool };
        let idx = self.rng.random_range(0..draw_pool.len());
        let owner_seat = draw_pool[idx];
        let drew_own = owner_seat == seat;
        self.events.push(GameEvent::FearDrawn { seat, drew_own, owner_seat });

        if drew_own {
            let out = GameOutcome::PlayerWon {
                seat: seat as u8,
                remaining_secs: self.remaining_secs,
            };
            self.outcome = Some(out);
            self.pending = None;
            self.events.push(GameEvent::GameEnded(out));
        } else {
            self.seats[seat].tried_fears.push(owner_seat);
            // Bounce back to own Gravestone (keeping all 6 keys!)
            let grav = self.board.gravestone(self.seats[seat].realm);
            let from = self.seats[seat].tile;
            self.seats[seat].tile = grav;
            self.seats[seat].at_gate_ready = false;
            self.events.push(GameEvent::Moved { seat, from, to: grav });
            self.advance_turn();
        }
    }

    pub(super) fn advance_turn(&mut self) {
        if self.is_over() {
            return;
        }
        self.turn_number += 1;
        if self.seats[self.active_seat].bonus_turns > 0 {
            self.seats[self.active_seat].bonus_turns -= 1;
        } else {
            self.active_seat = (self.active_seat + 1) % self.seats.len();
        }
        self.open_turn_for_active();
    }

    pub(super) fn roll_d6(&mut self) -> u8 {
        self.rng.random_range(1..=6)
    }
}
