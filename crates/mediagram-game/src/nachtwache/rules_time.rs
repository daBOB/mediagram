//! Playing a Zeitkarte (Time card) from the hand, the effects that help the player who plays
//! it, and drawing Time cards from the deck.

use rand::seq::SliceRandom;

use super::board::{Realm, TileKind};
use super::cards::DECK;
use super::rules::{GameEvent, GameState, PendingDecision};

impl GameState {
    /// Plays an active Time card from `seat`'s hand (usable at any time during its clock window!).
    pub fn play_time_card(
        &mut self,
        seat: usize,
        hand_idx: usize,
        target_seat: Option<usize>,
    ) -> Result<(), &'static str> {
        if self.is_over() {
            return Err("game is already over");
        }
        let card_idx = *self
            .seats
            .get(seat)
            .and_then(|s| s.time_hand.get(hand_idx))
            .ok_or("invalid time card index")?;
        let card = &DECK.time_cards[card_idx];
        if !card.trigger.is_active_now(self.remaining_secs, self.config.total_secs) {
            return Err("time card is not active right now");
        }

        // Remove from hand before executing
        self.seats[seat].time_hand.remove(hand_idx);
        let card_id = card.id.clone();
        let effect = card.effect.as_str();
        let target_realm = card.target_realm.and_then(|r| Realm::from_index(r as usize));
        let amount = card.amount.unwrap_or(1);

        let fallback_target = target_seat
            .filter(|&t| t < self.seats.len() && t != seat)
            .or_else(|| self.best_opponent_for(seat));

        match effect {
            "take_realm_key" => {
                if let Some(r) = target_realm {
                    self.grant_key_from_supply(seat, r);
                }
            }
            "take_current_realm_key" => {
                let r = self.board.tile(self.seats[seat].tile).realm.unwrap_or(self.seats[seat].realm);
                self.grant_key_from_supply(seat, r);
            }
            "bonus_turns" => {
                self.seats[seat].bonus_turns = self.seats[seat].bonus_turns.saturating_add(amount);
            }
            "escape_black_hole" => {
                if self.seats[seat].in_black_hole {
                    self.seats[seat].in_black_hole = false;
                    self.events.push(GameEvent::EscapedBlackHole { seat, reason: "time_card" });
                    if matches!(self.pending, Some(PendingDecision::RollOrEscape { seat: s, in_black_hole: true, .. }) if s == seat) {
                        self.open_turn_for_active();
                    }
                }
            }
            "swap_out_black_hole" => {
                if self.seats[seat].in_black_hole
                    && let Some(t) = fallback_target
                        && !self.seats[t].in_black_hole && !self.consume_immunity(t) {
                            let bh = self.seats[seat].tile;
                            let target_tile = self.seats[t].tile;
                            self.seats[seat].in_black_hole = false;
                            self.seats[seat].tile = target_tile;
                            self.seats[t].in_black_hole = true;
                            self.seats[t].tile = bh;
                            self.seats[t].black_hole_trips += 1;
                            self.events.push(GameEvent::EscapedBlackHole { seat, reason: "swap" });
                            self.events.push(GameEvent::Banished { seat: t, to: bh });
                        }
            }
            "jump_to_time_tile" => {
                if let Some(tile) = self
                    .board
                    .tiles
                    .iter()
                    .find(|t| t.realm == Some(self.seats[seat].realm) && t.kind == TileKind::Time)
                    .map(|t| t.id)
                {
                    let from = self.seats[seat].tile;
                    self.seats[seat].tile = tile;
                    self.events.push(GameEvent::Moved { seat, from, to: tile });
                }
            }
            "realm_spotlight_roll" => {
                if let Some(r) = target_realm {
                    let roll = self.roll_d6();
                    let target_num = self
                        .seats
                        .iter()
                        .find(|s| s.realm == r)
                        .map(|s| s.number)
                        .unwrap_or(self.seats[seat].number);
                    if roll == target_num || roll >= 5 {
                        self.grant_key_from_supply(seat, r);
                    }
                }
            }
            "social_middle_name_draw" => {
                // Draw 1 bonus Time card!
                self.draw_time_card(seat);
            }
            "trade_key_willing" => {
                // Swap a duplicate key (or lowest-need key) with an opponent who has a key we lack
                if let Some(t) = fallback_target {
                    let give_r = (0..6).find(|&r| self.seats[seat].keys[r] > 1)
                        .or_else(|| (0..6).find(|&r| self.seats[seat].keys[r] > 0));
                    let take_r = (0..6).find(|&r| self.seats[seat].keys[r] == 0 && self.seats[t].keys[r] > 0);
                    if let (Some(g), Some(tk)) = (give_r, take_r) {
                        self.seats[seat].keys[g] -= 1;
                        self.seats[t].keys[g] += 1;
                        self.seats[t].keys[tk] -= 1;
                        self.seats[seat].keys[tk] += 1;
                    }
                }
            }
            _ => self.strike_with_time_card(seat, card, fallback_target),
        }

        self.events.push(GameEvent::TimePlayed { seat, card_id });
        Ok(())
    }

    pub(super) fn draw_time_card(&mut self, seat: usize) {
        if self.time_deck.is_empty() {
            self.time_deck = (0..DECK.time_cards.len()).collect();
            self.time_deck.shuffle(&mut self.rng);
        }
        let card_idx = self.time_deck.remove(0);
        let card = &DECK.time_cards[card_idx];
        let expired = card.trigger.is_expired(self.remaining_secs, self.config.total_secs);
        self.events.push(GameEvent::TimeDrawn {
            seat,
            card_id: card.id.clone(),
            expired,
        });
        if expired {
            self.time_deck.push(card_idx);
        } else {
            self.seats[seat].time_hand.push(card_idx);
        }
    }
}
