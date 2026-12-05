//! Bot strategies and full-game simulator for **Nachtwache**.
//!
//! Used both to tune pacing & Host pressure across Kurz (30m) / Normal (60m) / Lang (90m)
//! via `nachtwache-sim` AND as the cautious House fallback when a player disconnects.

use super::board::TileKind;
use super::bots_scoring::{is_high_value_tile, score_tile};
use super::rules::{Decision, GameState, PendingDecision, TargetReason};

pub use super::bots_sim::{simulate_game, SimRecord};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BotStyle {
    Cautious,
    Balanced,
    Aggressive,
}

pub const STYLES: [BotStyle; 3] = [BotStyle::Cautious, BotStyle::Balanced, BotStyle::Aggressive];

/// Chooses the next `Decision` for a bot playing `style`.
pub fn decide(state: &GameState, style: BotStyle) -> Decision {
    let pending = state.pending.as_ref().expect("decide called with pending decision");
    match pending {
        PendingDecision::RollOrEscape {
            seat,
            in_black_hole,
            max_dice,
            can_use_escape_card,
        } => {
            if *in_black_hole {
                if *can_use_escape_card {
                    return Decision::UseEscapeCard;
                }
                return Decision::RollDice(1);
            }
            if *max_dice == 1 {
                return Decision::RollDice(1);
            }
            let s = &state.seats[*seat];
            // Smart 1-die vs 2-dice choice:
            // - If close to a needed Key stone or Gate Threshold (within 1..=6 steps), roll 1 die!
            // - Otherwise roll 2 dice to race around the board faster!
            let can_gate = s.can_enter_gate();
            let one_die_hit = (1..=6).any(|steps| {
                state
                    .board
                    .reachable(s.tile, steps, can_gate)
                    .into_iter()
                    .any(|tid| is_high_value_tile(state, *seat, tid, style))
            });
            if one_die_hit {
                Decision::RollDice(1)
            } else {
                Decision::RollDice(2)
            }
        }
        PendingDecision::ChooseMove { seat, options, .. } => {
            let best = options
                .iter()
                .copied()
                .max_by_key(|&tid| score_tile(state, *seat, tid, style))
                .unwrap_or(options[0]);
            Decision::MoveTo(best)
        }
        PendingDecision::ChooseFlyTarget { seat, targets } => {
            // Fly to the realm whose key we still need (and is in supply)!
            let best = targets
                .iter()
                .copied()
                .max_by_key(|&tid| {
                    let s = &state.seats[*seat];
                    let realm = state.board.tile(tid).realm;
                    let needs = realm.is_some_and(|r| s.keys[r.index()] == 0 && state.key_supply[r.index()] > 0);
                    let mut sc = if needs { 100 } else { 0 };
                    // Also check if a needed key is just 1-4 steps clockwise from this Fly stone
                    let mut cur = tid;
                    for d in 1..=5 {
                        if let Some(nxt) = state.board.tile(cur).next_cw {
                            cur = nxt;
                            let t = state.board.tile(cur);
                            if t.kind == TileKind::Key
                                && let Some(r) = t.realm
                                    && s.keys[r.index()] == 0 && state.key_supply[r.index()] > 0 {
                                        sc += 60 - d * 6;
                                    }
                        }
                    }
                    sc
                })
                .unwrap_or(targets[0]);
            Decision::FlyTo(best)
        }
        PendingDecision::ChooseDuelTarget { seat, targets } => {
            let me = &state.seats[*seat];
            let best = targets
                .iter()
                .copied()
                .max_by_key(|&t| {
                    let opp = &state.seats[t];
                    // Prefer opponents who hold a key color we lack (or if we hold Black Key, anyone!)
                    let has_needed = (0..6).any(|r| me.keys[r] == 0 && opp.keys[r] > 0);
                    (
                        if me.has_black_key { 1 } else { 0 },
                        if has_needed { 2 } else { 0 },
                        opp.distinct_key_colors(),
                        opp.total_keys(),
                    )
                })
                .unwrap_or(targets[0]);
            Decision::PickSeat(best)
        }
        PendingDecision::ChooseTargetPlayer { reason, targets, .. } => {
            let best = targets
                .iter()
                .copied()
                .max_by_key(|&t| {
                    let opp = &state.seats[t];
                    match reason {
                        TargetReason::PassBlackKeyInner | TargetReason::BanishToBlackHole | TargetReason::ChosenOneBanish | TargetReason::ReturnOneKey | TargetReason::BountyMark => {
                            (opp.distinct_key_colors(), opp.total_keys(), !opp.in_black_hole)
                        }
                    }
                })
                .unwrap_or(targets[0]);
            Decision::PickSeat(best)
        }
        PendingDecision::ChoosePenalty { seat, .. } => {
            let me = &state.seats[*seat];
            // If we have a duplicate key, returning 1 key is painless; otherwise keep keys!
            let has_dup = me.keys.iter().any(|&c| c > 1);
            Decision::PickPenalty(if has_dup { 1 } else { 0 })
        }
        PendingDecision::ChooseRouletteNumber { picker, variant } => {
            let my_num = state.seats[*picker].number;
            if *variant == 3 {
                // Lucky variant: pick own number!
                Decision::PickNumber(my_num)
            } else {
                // Punishment variant: pick the key leader's number!
                let num = state
                    .seats
                    .iter()
                    .filter(|s| s.seat != *picker)
                    .max_by_key(|s| (s.distinct_key_colors(), s.total_keys()))
                    .map(|s| s.number)
                    .unwrap_or(my_num);
                Decision::PickNumber(num)
            }
        }
        PendingDecision::HostObedience { pending_seats, .. } => {
            if let Some(&first) = pending_seats.first() {
                Decision::ObeyHost(first)
            } else {
                Decision::FinishHostObedience
            }
        }
    }
}
