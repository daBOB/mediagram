//! What a phone tap does: the leader's edition pick, a Time card played, or the `Decision` an
//! option index stands for.

use super::cards::Edition;
use super::live::NachtwacheGame;
use super::rules::{Decision, PendingDecision};
use crate::game::{ActionError, GameCtx};
use crate::protocol::{Action, PlayerId};

impl NachtwacheGame {
    pub(super) fn act(&mut self, ctx: &mut GameCtx, player: PlayerId, action: &Action) -> Result<(), ActionError> {
        if self.state.is_over() {
            return Err(ActionError::Ignored);
        }
        let seat = self.seat_of(player).ok_or(ActionError::Ignored)?;

        match action {
            Action::Choose { index, at } => {
                if self.choosing_edition {
                    if player != self.leader {
                        return Err(ActionError::Ignored);
                    }
                    let ed = if *index == 1 { Edition::Adult } else { Edition::Teen };
                    self.apply_edition_choice(ed, ctx.now);
                    return Ok(());
                }

                // Double-tap guard against prompt opening time
                let opens_at = if matches!(self.state.pending, Some(PendingDecision::HostObedience { .. })) {
                    self.obedience_opened_at
                } else {
                    self.ask.map(|a| a.opened_at()).unwrap_or(ctx.now)
                };
                if *at + self.cfg.early_ms < opens_at {
                    return Err(ActionError::Ignored);
                }

                let dec = self.map_choice_index(seat, *index).ok_or(ActionError::Ignored)?;
                self.state.apply_decision(dec).map_err(|_| ActionError::Ignored)?;
                self.ingest_events(ctx.now, ctx.players);
                self.sync_ask(ctx.now + self.cfg.chain_ms);
                Ok(())
            }
            Action::Cards { button, hand, table } if button == "time" => {
                if self.choosing_edition {
                    return Err(ActionError::Ignored);
                }
                let &hand_idx = hand.first().ok_or(ActionError::Ignored)?;
                let target_seat = table.and_then(|t| (usize::from(t) < self.seat_players.len()).then_some(usize::from(t)));
                self.state
                    .play_time_card(seat, usize::from(hand_idx), target_seat)
                    .map_err(|_| ActionError::NotAllowed("Diese Zeitkarte ist gerade nicht aktiv."))?;
                self.ingest_events(ctx.now, ctx.players);
                self.sync_ask(ctx.now + self.cfg.chain_ms);
                Ok(())
            }
            _ => Err(ActionError::Ignored),
        }
    }

    fn map_choice_index(&self, seat: usize, index: u8) -> Option<Decision> {
        let pending = self.state.pending.as_ref()?;
        let i = index as usize;
        match pending {
            PendingDecision::HostObedience { pending_seats, .. } => {
                pending_seats.contains(&seat).then_some(Decision::ObeyHost(seat))
            }
            PendingDecision::RollOrEscape {
                seat: s,
                in_black_hole,
                max_dice,
                can_use_escape_card,
            } if *s == seat => {
                if *in_black_hole {
                    if i == 1 && *can_use_escape_card {
                        Some(Decision::UseEscapeCard)
                    } else if i == 0 {
                        Some(Decision::RollDice(1))
                    } else {
                        None
                    }
                } else if i == 0 {
                    Some(Decision::RollDice(1))
                } else if i == 1 && *max_dice >= 2 {
                    Some(Decision::RollDice(2))
                } else {
                    None
                }
            }
            PendingDecision::ChooseMove { seat: s, options, .. } if *s == seat => {
                options.get(i).copied().map(Decision::MoveTo)
            }
            PendingDecision::ChooseFlyTarget { seat: s, targets } if *s == seat => {
                targets.get(i).copied().map(Decision::FlyTo)
            }
            PendingDecision::ChooseDuelTarget { seat: s, targets } if *s == seat => {
                targets.get(i).copied().map(Decision::PickSeat)
            }
            PendingDecision::ChooseTargetPlayer { seat: s, targets, .. } if *s == seat => {
                targets.get(i).copied().map(Decision::PickSeat)
            }
            PendingDecision::ChoosePenalty { seat: s, .. } if *s == seat => {
                (index <= 1).then_some(Decision::PickPenalty(index))
            }
            PendingDecision::ChooseRouletteNumber { picker, .. } if *picker == seat => {
                (index < 6).then_some(Decision::PickNumber(index + 1))
            }
            _ => None,
        }
    }
}
