//! The longer immediate Fate effects, each carried out for the seat that drew the card.

use super::board::{Realm, TileKind, Zone};
use super::rules::{GameEvent, GameState, PendingDecision, TargetReason};

impl GameState {
    pub(super) fn fate_return_one_player_key(&mut self, seat: usize) {
        let targets: Vec<usize> = self
            .seats
            .iter()
            .filter(|s| s.seat != seat && s.total_keys() > 0)
            .map(|s| s.seat)
            .collect();
        if targets.is_empty() {
            self.advance_turn();
        } else {
            self.pending = Some(PendingDecision::ChooseTargetPlayer {
                seat,
                reason: TargetReason::ReturnOneKey,
                targets,
            });
        }
    }

    pub(super) fn fate_pass_black_key_inner(&mut self, seat: usize) {
        if self.seats[seat].has_black_key {
            let inner: Vec<usize> = self
                .seats
                .iter()
                .filter(|s| {
                    s.seat != seat
                        && matches!(
                            self.board.tile(s.tile).zone,
                            Zone::Spoke(_) | Zone::InnerRing | Zone::GateThreshold
                        )
                })
                .map(|s| s.seat)
                .collect();
            if !inner.is_empty() {
                self.pending = Some(PendingDecision::ChooseTargetPlayer {
                    seat,
                    reason: TargetReason::PassBlackKeyInner,
                    targets: inner,
                });
                return;
            }
        }
        self.advance_turn();
    }

    pub(super) fn fate_all_to_duel(&mut self, n: usize) {
        for s_idx in 0..n {
            if !self.seats[s_idx].in_black_hole {
                let realm = self.seats[s_idx].realm;
                if let Some(duel_tile) = self
                    .board
                    .tiles
                    .iter()
                    .find(|t| t.realm == Some(realm) && t.kind == TileKind::Duel)
                    .map(|t| t.id)
                {
                    let from = self.seats[s_idx].tile;
                    self.seats[s_idx].tile = duel_tile;
                    self.events.push(GameEvent::Moved { seat: s_idx, from, to: duel_tile });
                }
            }
        }
        self.advance_turn();
    }

    pub(super) fn fate_banish_any(&mut self, seat: usize) {
        let targets: Vec<usize> = self
            .seats
            .iter()
            .filter(|s| s.seat != seat && !s.in_black_hole)
            .map(|s| s.seat)
            .collect();
        if targets.is_empty() {
            self.advance_turn();
        } else {
            self.pending = Some(PendingDecision::ChooseTargetPlayer {
                seat,
                reason: TargetReason::BanishToBlackHole,
                targets,
            });
        }
    }

    pub(super) fn fate_dice_trial(&mut self, seat: usize, variant: String) {
        match variant.as_str() {
            "roll_own_for_key" => {
                let r = self.roll_d6();
                self.events.push(GameEvent::DiceRolled { seat, dice: vec![r], total: r });
                if r == self.seats[seat].number {
                    let realm = self.seats[seat].realm;
                    self.grant_key_from_supply(seat, realm);
                }
            }
            "odd_even" => {
                let r = self.roll_d6();
                self.events.push(GameEvent::DiceRolled { seat, dice: vec![r], total: r });
                if r % 2 == 1 {
                    self.seats[seat].bonus_turns = self.seats[seat].bonus_turns.saturating_add(2);
                } else if !self.consume_immunity(seat) {
                    self.seats[seat].skip_turns = self.seats[seat].skip_turns.saturating_add(2);
                }
            }
            "two_dice_seven" => {
                let d1 = self.roll_d6();
                let d2 = self.roll_d6();
                let tot = d1 + d2;
                self.events.push(GameEvent::DiceRolled { seat, dice: vec![d1, d2], total: tot });
                if tot >= 7 {
                    // Grant any needed realm key from supply!
                    let wanted = (0..6)
                        .find(|&r| self.seats[seat].keys[r] == 0 && self.key_supply[r] > 0)
                        .unwrap_or(self.seats[seat].realm.index());
                    self.grant_key_from_supply(seat, Realm::from_index(wanted).unwrap());
                } else if !self.consume_immunity(seat) {
                    self.banish_seat(seat, None);
                }
            }
            _ => {}
        }
        self.advance_turn();
    }
}
