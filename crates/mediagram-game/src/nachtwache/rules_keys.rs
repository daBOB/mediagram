//! The key supply, banishment to a Black Hole, Immunity and recycling of kept Fate cards, and
//! the seats the rules aim at (key leader, strongest opponent).

use super::board::Realm;
use super::cards::{FateEffect, DECK};
use super::rules::{GameEvent, GameState};

impl GameState {
    pub(super) fn grant_key_from_supply(&mut self, seat: usize, realm: Realm) -> bool {
        if let Some(until) = self.block_key_gain_until
            && self.remaining_secs >= until {
                return false;
            }
        let idx = realm.index();
        if self.key_supply[idx] == 0 {
            return false;
        }
        self.key_supply[idx] -= 1;
        self.seats[seat].keys[idx] += 1;
        self.events.push(GameEvent::KeyGained { seat, realm });
        true
    }

    pub(super) fn pick_key_to_remove(&self, seat: usize) -> Option<Realm> {
        // Prefer returning a duplicate key first; otherwise return any held key.
        (0..6)
            .find(|&r| self.seats[seat].keys[r] > 1)
            .or_else(|| (0..6).find(|&r| self.seats[seat].keys[r] > 0))
            .and_then(Realm::from_index)
    }

    pub(super) fn return_one_key_from(&mut self, seat: usize) -> Option<Realm> {
        let realm = self.pick_key_to_remove(seat)?;
        self.seats[seat].keys[realm.index()] -= 1;
        self.key_supply[realm.index()] += 1;
        self.events.push(GameEvent::KeyReturned { seat, realm });
        Some(realm)
    }

    pub(super) fn banish_seat(&mut self, seat: usize, attacker: Option<usize>) {
        let bh = self.board.nearest_black_hole(self.seats[seat].tile);
        self.seats[seat].tile = bh;
        self.seats[seat].in_black_hole = true;
        self.seats[seat].at_gate_ready = false;
        self.seats[seat].black_hole_trips += 1;
        self.events.push(GameEvent::Banished { seat, to: bh });
        if let Some(att) = attacker
            && att != seat && self.seats[seat].bounty {
                self.seats[att].bonus_turns = self.seats[att].bonus_turns.saturating_add(1);
            }
    }

    pub(super) fn consume_immunity(&mut self, seat: usize) -> bool {
        if let Some(pos) = self.seats[seat].has_immunity_fate() {
            let card_idx = self.seats[seat].kept_fate.remove(pos);
            self.recycle_kept_fate(seat, card_idx);
            true
        } else {
            false
        }
    }

    pub(super) fn recycle_kept_fate(&mut self, seat: usize, card_idx: usize) {
        let n = self.seats.len();
        let pass_after = match &DECK.fate_cards[card_idx].effect {
            FateEffect::EscapeBlackHole { pass_after } | FateEffect::Immunity { pass_after } => {
                pass_after.as_str()
            }
            _ => "discard",
        };
        match pass_after {
            "left" => self.seats[(seat + 1) % n].kept_fate.push(card_idx),
            "right" => self.seats[(seat + n - 1) % n].kept_fate.push(card_idx),
            _ => self.fate_deck.push(card_idx),
        }
    }

    pub(super) fn key_leader_seat(&self) -> Option<usize> {
        self.seats
            .iter()
            .filter(|s| s.total_keys() > 0)
            .max_by_key(|s| (s.distinct_key_colors(), s.total_keys()))
            .map(|s| s.seat)
    }

    pub(super) fn best_opponent_for(&self, seat: usize) -> Option<usize> {
        self.seats
            .iter()
            .filter(|s| s.seat != seat)
            .max_by_key(|s| (s.distinct_key_colors(), s.total_keys(), !s.in_black_hole))
            .map(|s| s.seat)
    }
}
