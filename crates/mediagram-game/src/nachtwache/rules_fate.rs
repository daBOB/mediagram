//! Drawing a Schicksalkarte (Fate card): kept cards go to the hand, every other card takes
//! effect at once.

use rand::seq::SliceRandom;

use super::board::Realm;
use super::cards::{FateEffect, DECK};
use super::rules::{GameEvent, GameState, PendingDecision, PenaltyVariant, TargetReason};

impl GameState {
    pub(super) fn draw_and_resolve_fate(&mut self, seat: usize) {
        if self.fate_deck.is_empty() {
            self.fate_deck = (0..DECK.fate_cards.len()).collect();
            self.fate_deck.shuffle(&mut self.rng);
        }
        let card_idx = self.fate_deck.remove(0);
        let card = &DECK.fate_cards[card_idx];
        let card_id = card.id.clone();
        let effect = card.effect.clone();
        let keep = card.keep;
        self.events.push(GameEvent::FateDrawn { seat, card_id });

        if keep {
            self.seats[seat].kept_fate.push(card_idx);
            self.advance_turn();
            return;
        }

        // Immediate Fate effects (card returns to bottom of Fate deck)
        self.fate_deck.push(card_idx);
        let n = self.seats.len();
        let left = (seat + 1) % n;
        let right = (seat + n - 1) % n;

        match effect {
            FateEffect::NumberBonusTurns { player_number, turns } => {
                if let Some(target) = self.seats.iter().find(|s| s.number == player_number).map(|s| s.seat) {
                    self.seats[target].bonus_turns = self.seats[target].bonus_turns.saturating_add(turns);
                }
                self.advance_turn();
            }
            FateEffect::AllReturnRealmKey { target_realm, skip_if_missing } => {
                if let Some(realm) = Realm::from_index(target_realm as usize) {
                    for s_idx in 0..n {
                        if self.seats[s_idx].keys[realm.index()] > 0 {
                            self.seats[s_idx].keys[realm.index()] -= 1;
                            self.key_supply[realm.index()] += 1;
                            self.events.push(GameEvent::KeyReturned { seat: s_idx, realm });
                        } else if !self.consume_immunity(s_idx) {
                            self.seats[s_idx].skip_turns = self.seats[s_idx].skip_turns.saturating_add(skip_if_missing);
                        }
                    }
                }
                self.advance_turn();
            }
            FateEffect::NumberRoulette { picker, variant } => {
                let picker_seat = if picker == "left" { left } else { right };
                self.pending = Some(PendingDecision::ChooseRouletteNumber {
                    picker: picker_seat,
                    variant,
                });
            }
            FateEffect::BurnKeysEachPlayer => {
                for s_idx in 0..n {
                    if let Some(r) = self.pick_key_to_remove(s_idx) {
                        self.seats[s_idx].keys[r.index()] -= 1;
                        self.events.push(GameEvent::KeyReturned { seat: s_idx, realm: r });
                    }
                }
                self.advance_turn();
            }
            FateEffect::BurnKeysEachRealm => {
                for supply in &mut self.key_supply {
                    *supply = supply.saturating_sub(1);
                }
                self.advance_turn();
            }
            FateEffect::ReturnOnePlayerKey => self.fate_return_one_player_key(seat),
            FateEffect::CursePlague => {
                self.seats[seat].plague = true;
                self.advance_turn();
            }
            FateEffect::CurseNoFlyRight => {
                if !self.consume_immunity(right) {
                    self.seats[right].no_fly = true;
                }
                self.advance_turn();
            }
            FateEffect::BountyMark => {
                let targets: Vec<usize> = (0..n).filter(|&i| i != seat).collect();
                self.pending = Some(PendingDecision::ChooseTargetPlayer {
                    seat,
                    reason: TargetReason::BountyMark,
                    targets,
                });
            }
            FateEffect::PassBlackKeyInner => self.fate_pass_black_key_inner(seat),
            FateEffect::AllToDuel => self.fate_all_to_duel(n),
            FateEffect::LeftNeighborsDuel => {
                let a = (seat + 1) % n;
                let b = (seat + 2) % n;
                if a != b && !self.seats[a].in_black_hole && !self.seats[b].in_black_hole {
                    self.resolve_duel(a, b);
                }
                self.advance_turn();
            }
            FateEffect::RightAndLeft => {
                if !self.consume_immunity(left) {
                    self.banish_seat(left, Some(seat));
                }
                if right != left && !self.consume_immunity(right) {
                    let grav = self.board.gravestone(self.seats[right].realm);
                    let from = self.seats[right].tile;
                    self.seats[right].tile = grav;
                    self.events.push(GameEvent::Moved { seat: right, from, to: grav });
                }
                self.advance_turn();
            }
            FateEffect::BanishAny => self.fate_banish_any(seat),
            FateEffect::BanishSelf => {
                if !self.consume_immunity(seat) {
                    self.banish_seat(seat, None);
                }
                self.advance_turn();
            }
            FateEffect::AllBackSteps { steps } => {
                for s_idx in 0..n {
                    if !self.seats[s_idx].in_black_hole {
                        let from = self.seats[s_idx].tile;
                        let to = self.board.step_backwards_outer(from, steps as usize);
                        self.seats[s_idx].tile = to;
                        self.seats[s_idx].at_gate_ready = false;
                        self.events.push(GameEvent::Moved { seat: s_idx, from, to });
                    }
                }
                self.advance_turn();
            }
            FateEffect::ChoiceAllPenalty { variant } => {
                let pv = if variant == "reveal_or_roll_keys" {
                    PenaltyVariant::RevealOrRollKeys
                } else {
                    PenaltyVariant::GravestoneOrKey
                };
                let order: Vec<usize> = (0..n).map(|k| (seat + k) % n).collect();
                let first = order[0];
                let rest = order[1..].to_vec();
                self.pending = Some(PendingDecision::ChoosePenalty {
                    seat: first,
                    variant: pv,
                    remaining_seats: rest,
                });
            }
            FateEffect::DiceTrial { variant } => self.fate_dice_trial(seat, variant),
            // Keep-only effects already returned early above
            FateEffect::EscapeBlackHole { .. }
            | FateEffect::Immunity { .. }
            | FateEffect::CounterSteal { .. }
            | FateEffect::SocialStartleStealKey
            | FateEffect::GravestoneStealTime { .. } => {
                self.advance_turn();
            }
        }
    }
}
