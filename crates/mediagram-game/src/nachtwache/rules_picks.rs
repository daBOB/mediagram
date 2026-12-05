//! Carrying out the picks a Fate card or Host decree asks for: a target player, a penalty
//! option, or a called number.

use super::rules::{GameEvent, GameState, PenaltyVariant, PendingDecision, TargetReason};

impl GameState {
    pub(super) fn pick_target(
        &mut self,
        seat: usize,
        reason: TargetReason,
        targets: Vec<usize>,
        target: usize,
    ) -> Result<(), &'static str> {
        if !targets.contains(&target) {
            self.pending = Some(PendingDecision::ChooseTargetPlayer {
                seat,
                reason,
                targets,
            });
            return Err("illegal target seat");
        }
        match reason {
            TargetReason::BanishToBlackHole | TargetReason::ChosenOneBanish => {
                if !self.consume_immunity(target) {
                    self.banish_seat(target, Some(seat));
                }
            }
            TargetReason::ReturnOneKey => {
                if !self.consume_immunity(target) {
                    self.return_one_key_from(target);
                }
            }
            TargetReason::BountyMark => {
                self.seats[target].bounty = true;
            }
            TargetReason::PassBlackKeyInner => {
                if self.seats[seat].has_black_key {
                    self.seats[seat].has_black_key = false;
                    self.seats[target].has_black_key = true;
                    self.events.push(GameEvent::BlackKeyPassed { from: seat, to: target });
                }
            }
        }
        if reason == TargetReason::ChosenOneBanish {
            // Resume current active player's turn!
            self.open_turn_for_active();
        } else {
            self.advance_turn();
        }
        Ok(())
    }

    pub(super) fn pick_penalty(
        &mut self,
        seat: usize,
        variant: PenaltyVariant,
        mut remaining_seats: Vec<usize>,
        choice: u8,
    ) {
        match (variant, choice) {
            (PenaltyVariant::GravestoneOrKey, 0) => {
                let grav = self.board.gravestone(self.seats[seat].realm);
                let from = self.seats[seat].tile;
                self.seats[seat].tile = grav;
                self.seats[seat].skip_turns = self.seats[seat].skip_turns.saturating_add(1);
                self.events.push(GameEvent::Moved { seat, from, to: grav });
            }
            (PenaltyVariant::GravestoneOrKey, _) => {
                if self.return_one_key_from(seat).is_none() {
                    self.seats[seat].skip_turns = self.seats[seat].skip_turns.saturating_add(1);
                }
            }
            (PenaltyVariant::RevealOrRollKeys, 0) => {
                self.seats[seat].rack_exposed = true;
            }
            (PenaltyVariant::RevealOrRollKeys, _) => {
                let r = self.roll_d6();
                for _ in 0..r {
                    if self.return_one_key_from(seat).is_none() {
                        break;
                    }
                }
            }
        }
        if let Some(next_s) = remaining_seats.first().copied() {
            remaining_seats.remove(0);
            self.pending = Some(PendingDecision::ChoosePenalty {
                seat: next_s,
                variant,
                remaining_seats,
            });
        } else {
            self.advance_turn();
        }
    }

    pub(super) fn pick_roulette_number(&mut self, picker: usize, variant: u8, num: u8) {
        let target_num = num.clamp(1, 6);
        if let Some(victim) = self.seats.iter().find(|s| s.number == target_num).map(|s| s.seat) {
            match variant {
                1 => {
                    if !self.consume_immunity(victim) {
                        self.banish_seat(victim, Some(picker));
                    }
                }
                2 => {
                    let grav = self.board.gravestone(self.seats[victim].realm);
                    let from = self.seats[victim].tile;
                    self.seats[victim].tile = grav;
                    self.seats[victim].skip_turns = self.seats[victim].skip_turns.saturating_add(1);
                    self.events.push(GameEvent::Moved { seat: victim, from, to: grav });
                }
                _ => {
                    // Variant 3: lucky! Victim gets 2 bonus turns!
                    self.seats[victim].bonus_turns = self.seats[victim].bonus_turns.saturating_add(2);
                }
            }
        }
        self.advance_turn();
    }
}
