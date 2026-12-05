//! Time card effects aimed at other players: banish, freeze, send back, skip, expose, and
//! steal keys or Time cards.

use super::board::{TileKind, Zone};
use super::cards::TimeCard;
use super::rules::{GameEvent, GameState};

impl GameState {
    pub(super) fn strike_with_time_card(&mut self, seat: usize, card: &TimeCard, fallback_target: Option<usize>) {
        let duration_pct = card.duration_pct.unwrap_or(3);
        let min_keys = card.min_keys.unwrap_or(6);

        match card.effect.as_str() {
            "banish_any" | "social_scream_banish" | "social_giggle_banish" | "social_counter_scream_banish" => {
                if let Some(t) = fallback_target
                    && !self.consume_immunity(t) {
                        self.banish_seat(t, Some(seat));
                    }
            }
            "banish_chosen" => {
                let t = self.chosen_one;
                if t != seat && !self.consume_immunity(t) {
                    self.banish_seat(t, Some(seat));
                }
            }
            "banish_player_on_key_tile" => {
                if let Some(t) = self
                    .seats
                    .iter()
                    .find(|s| s.seat != seat && self.board.tile(s.tile).kind == TileKind::Key)
                    .map(|s| s.seat)
                    && !self.consume_immunity(t) {
                        self.banish_seat(t, Some(seat));
                    }
            }
            "banish_player_on_time_tile" => {
                if let Some(t) = self
                    .seats
                    .iter()
                    .find(|s| s.seat != seat && self.board.tile(s.tile).kind == TileKind::Time)
                    .map(|s| s.seat)
                    && !self.consume_immunity(t) {
                        self.banish_seat(t, Some(seat));
                    }
            }
            "banish_rich_player" => {
                if let Some(t) = self
                    .seats
                    .iter()
                    .find(|s| s.seat != seat && s.total_keys() >= min_keys)
                    .map(|s| s.seat)
                    && !self.consume_immunity(t) {
                        self.banish_seat(t, Some(seat));
                    }
            }
            "block_key_gain_window" => {
                let dur_secs = (self.config.total_secs * u32::from(duration_pct)) / 100;
                self.block_key_gain_until = Some(self.remaining_secs.saturating_sub(dur_secs.max(15)));
            }
            "expose_rack_roll" => {
                if let Some(t) = fallback_target {
                    self.seats[t].rack_exposed = true;
                }
            }
            "freeze_even_player" => {
                let dur = (self.config.total_secs * u32::from(duration_pct)) / 100;
                let until = self.remaining_secs.saturating_sub(dur.max(20));
                if let Some(t) = self
                    .seats
                    .iter()
                    .find(|s| s.seat != seat && s.number % 2 == 0)
                    .map(|s| s.seat)
                    && !self.consume_immunity(t) {
                        self.seats[t].frozen_until_rem_secs = Some(until);
                    }
            }
            "freeze_inner_ring" => {
                let dur = (self.config.total_secs * u32::from(duration_pct)) / 100;
                let until = self.remaining_secs.saturating_sub(dur.max(20));
                if let Some(t) = self
                    .seats
                    .iter()
                    .find(|s| {
                        s.seat != seat
                            && matches!(
                                self.board.tile(s.tile).zone,
                                Zone::Spoke(_) | Zone::InnerRing | Zone::GateThreshold
                            )
                    })
                    .map(|s| s.seat)
                    && !self.consume_immunity(t) {
                        self.seats[t].frozen_until_rem_secs = Some(until);
                    }
            }
            "give_black_key_if_on_board" => {
                if self.black_key_on_board
                    && let Some(t) = fallback_target {
                        self.black_key_on_board = false;
                        self.seats[t].has_black_key = true;
                        self.events.push(GameEvent::BlackKeyTaken { seat: t });
                    }
            }
            "leader_returns_key" => {
                if let Some(leader) = self.key_leader_seat()
                    && !self.consume_immunity(leader) {
                        self.return_one_key_from(leader);
                    }
            }
            "send_runner_to_gravestone" => {
                if let Some(t) = self
                    .seats
                    .iter()
                    .find(|s| s.seat != seat && s.distinct_key_colors() >= 5)
                    .map(|s| s.seat)
                    .or(fallback_target)
                    && !self.consume_immunity(t) {
                        let grav = self.board.gravestone(self.seats[t].realm);
                        let from = self.seats[t].tile;
                        self.seats[t].tile = grav;
                        self.seats[t].at_gate_ready = false;
                        self.events.push(GameEvent::Moved { seat: t, from, to: grav });
                    }
            }
            "skip_chosen_two" => {
                let t = self.chosen_one;
                if t != seat && !self.consume_immunity(t) {
                    self.seats[t].skip_turns = self.seats[t].skip_turns.saturating_add(2);
                }
            }
            "steal_any_key" | "social_scream_key" => {
                if let Some(t) = fallback_target {
                    self.steal_blind_key(seat, t);
                }
            }
            "steal_duel_winner_key" => {
                if let Some(t) = self.last_duel_winner.filter(|&w| w != seat) {
                    self.steal_blind_key(seat, t);
                }
            }
            "steal_chosen_time_cards" => {
                let t = self.chosen_one;
                if t != seat {
                    let stolen = std::mem::take(&mut self.seats[t].time_hand);
                    self.seats[seat].time_hand.extend(stolen);
                }
            }
            "steal_highest_number_time" => {
                if let Some(t) = self
                    .seats
                    .iter()
                    .filter(|s| s.seat != seat)
                    .max_by_key(|s| s.number)
                    .map(|s| s.seat)
                {
                    let stolen = std::mem::take(&mut self.seats[t].time_hand);
                    self.seats[seat].time_hand.extend(stolen);
                }
            }
            "social_scream_time_cards" => {
                if let Some(t) = fallback_target {
                    let stolen = std::mem::take(&mut self.seats[t].time_hand);
                    self.seats[seat].time_hand.extend(stolen);
                }
            }
            "social_distract_numbers" => {
                if let Some(t) = fallback_target {
                    self.seats[t].skip_turns = self.seats[t].skip_turns.saturating_add(1);
                }
            }
            _ => {}
        }
    }
}
