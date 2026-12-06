//! `GameState::apply_decision`: checks a player's answer against the pending prompt and
//! carries it out.

use super::rules::{Decision, GameEvent, GameState, PendingDecision};

impl GameState {
    /// Applies a player's decision to the currently pending prompt.
    pub fn apply_decision(&mut self, decision: Decision) -> Result<(), &'static str> {
        if self.is_over() {
            return Err("game is already over");
        }
        let pending = self.pending.take().ok_or("no pending decision")?;
        match (pending, decision) {
            (
                PendingDecision::RollOrEscape {
                    seat,
                    in_black_hole,
                    max_dice,
                    can_use_escape_card,
                },
                Decision::UseEscapeCard,
            ) => {
                if !in_black_hole || !can_use_escape_card {
                    self.pending = Some(PendingDecision::RollOrEscape {
                        seat,
                        in_black_hole,
                        max_dice,
                        can_use_escape_card,
                    });
                    return Err("cannot use escape card right now");
                }
                if let Some(pos) = self.seats[seat].has_escape_fate() {
                    let card_idx = self.seats[seat].kept_fate.remove(pos);
                    self.recycle_kept_fate(seat, card_idx);
                    self.seats[seat].in_black_hole = false;
                    self.events.push(GameEvent::EscapedBlackHole { seat, reason: "fate_card" });
                    // Now roll normally on this turn!
                    self.open_turn_for_active();
                    Ok(())
                } else {
                    Err("no escape card in hand")
                }
            }
            (
                PendingDecision::RollOrEscape {
                    seat,
                    in_black_hole,
                    max_dice,
                    ..
                },
                Decision::RollDice(requested),
            ) => {
                if in_black_hole {
                    let r = self.roll_d6();
                    self.events.push(GameEvent::DiceRolled { seat, dice: vec![r], total: r });
                    if r == self.seats[seat].number {
                        self.seats[seat].in_black_hole = false;
                        self.events.push(GameEvent::EscapedBlackHole { seat, reason: "rolled_number" });
                        // Move `r` steps out of the Black Hole immediately!
                        self.start_move_choice(seat, r);
                    } else {
                        self.advance_turn();
                    }
                    return Ok(());
                }
                let count = requested.clamp(1, max_dice);
                let mut dice = Vec::with_capacity(count as usize);
                for _ in 0..count {
                    dice.push(self.roll_d6());
                }
                let total: u8 = dice.iter().sum();
                self.events.push(GameEvent::DiceRolled { seat, dice, total });
                self.start_move_choice(seat, total);
                Ok(())
            }
            (PendingDecision::ChooseMove { seat, options, .. }, Decision::MoveTo(dest)) => {
                if !options.contains(&dest) {
                    self.pending = Some(PendingDecision::ChooseMove { seat, roll: 0, options });
                    return Err("illegal destination tile");
                }
                self.complete_move(seat, dest);
                Ok(())
            }
            (PendingDecision::ChooseFlyTarget { seat, targets }, Decision::FlyTo(dest)) => {
                if !targets.contains(&dest) {
                    self.pending = Some(PendingDecision::ChooseFlyTarget { seat, targets });
                    return Err("illegal fly target");
                }
                let from = self.seats[seat].tile;
                self.seats[seat].tile = dest;
                self.events.push(GameEvent::Moved { seat, from, to: dest });
                self.check_co_occupancy(seat, dest);
                self.advance_turn();
                Ok(())
            }
            (PendingDecision::ChooseDuelTarget { seat, targets }, Decision::PickSeat(target)) => {
                if !targets.contains(&target) {
                    self.pending = Some(PendingDecision::ChooseDuelTarget { seat, targets });
                    return Err("illegal duel target");
                }
                self.resolve_duel(seat, target);
                self.advance_turn();
                Ok(())
            }
            (
                PendingDecision::ChooseTargetPlayer {
                    seat,
                    reason,
                    targets,
                },
                Decision::PickSeat(target),
            ) => self.pick_target(seat, reason, targets, target),
            (
                PendingDecision::ChoosePenalty {
                    seat,
                    variant,
                    remaining_seats,
                },
                Decision::PickPenalty(choice),
            ) => {
                self.pick_penalty(seat, variant, remaining_seats, choice);
                Ok(())
            }
            (
                PendingDecision::ChooseRouletteNumber { picker, variant },
                Decision::PickNumber(num),
            ) => {
                self.pick_roulette_number(picker, variant, num);
                Ok(())
            }
            (
                PendingDecision::HostObedience {
                    event,
                    mut pending_seats,
                    mut responded_order,
                },
                Decision::ObeyHost(seat),
            ) => {
                if let Some(pos) = pending_seats.iter().position(|&s| s == seat) {
                    pending_seats.remove(pos);
                    responded_order.push(seat);
                }
                if pending_seats.is_empty() {
                    // Everyone obeyed in time! Resume active turn cleanly.
                    self.open_turn_for_active();
                } else {
                    self.pending = Some(PendingDecision::HostObedience {
                        event,
                        pending_seats,
                        responded_order,
                    });
                }
                Ok(())
            }
            (
                PendingDecision::HostObedience {
                    pending_seats,
                    responded_order,
                    ..
                },
                Decision::FinishHostObedience,
            ) => {
                // Punish anyone who failed to obey in time (banish to Black Hole)
                if !pending_seats.is_empty() {
                    for s in pending_seats {
                        if !self.consume_immunity(s) {
                            self.banish_seat(s, None);
                        }
                    }
                } else if let Some(&slowest) = responded_order.last() {
                    // Optional strict punishment if clock expired right as last answered: skip
                    let _ = slowest;
                }
                self.open_turn_for_active();
                Ok(())
            }
            (other, _) => {
                self.pending = Some(other);
                Err("decision does not match pending prompt")
            }
        }
    }
}
