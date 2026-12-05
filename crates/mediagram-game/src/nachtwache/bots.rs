//! Bot strategies and full-game simulator for **Nachtwache**.
//!
//! Used both to tune pacing & Host pressure across Kurz (30m) / Normal (60m) / Lang (90m)
//! via `nachtwache-sim` AND as the cautious House fallback when a player disconnects.

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use super::board::{TileId, TileKind, Zone, GATE_THRESHOLD_ID};
use super::cards::DECK;
use super::rules::{Decision, GameOutcome, GameState, PendingDecision, RulesConfig, TargetReason};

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
                            if t.kind == TileKind::Key {
                                if let Some(r) = t.realm {
                                    if s.keys[r.index()] == 0 && state.key_supply[r.index()] > 0 {
                                        sc += 60 - d * 6;
                                    }
                                }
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

fn is_high_value_tile(state: &GameState, seat: usize, tid: TileId, style: BotStyle) -> bool {
    let s = &state.seats[seat];
    if tid == GATE_THRESHOLD_ID && s.can_enter_gate() {
        return true;
    }
    let tile = state.board.tile(tid);
    match tile.kind {
        TileKind::Key => tile
            .realm
            .is_some_and(|r| s.keys[r.index()] == 0 && state.key_supply[r.index()] > 0),
        TileKind::Fly if !s.no_fly && !s.plague && s.distinct_key_colors() < 6 => true,
        TileKind::Duel if style == BotStyle::Aggressive && s.has_any_stealable() => true,
        _ => false,
    }
}

fn score_tile(state: &GameState, seat: usize, tid: TileId, style: BotStyle) -> i32 {
    let s = &state.seats[seat];
    let tile = state.board.tile(tid);

    // Highest priority: enter Gate Threshold when eligible!
    if tid == GATE_THRESHOLD_ID && s.can_enter_gate() {
        return 10_000;
    }

    // If eligible for the Gate, sprint straight inward toward Gate Threshold!
    if s.can_enter_gate() {
        let gate = state.board.tile(GATE_THRESHOLD_ID);
        let dist = ((tile.x - gate.x).powi(2) + (tile.y - gate.y).powi(2)).sqrt();
        let zone_bonus = match tile.zone {
            Zone::GateThreshold => 10_000,
            Zone::InnerRing => 2_500,
            Zone::Spoke(_) => 1_800,
            Zone::OuterRing => 0,
        };
        return zone_bonus - (dist * 500.0) as i32;
    }

    // Still collecting keys (or trying to shed Black Key): avoid entering inner spokes prematurely!
    let mut score: i32 = match tile.zone {
        Zone::OuterRing => 100,
        Zone::Spoke(_) => -900,
        Zone::InnerRing => -1_200,
        Zone::GateThreshold => -1_500,
    };

    // Passing off the Black Key or Plague onto another player is huge!
    let has_other_occupant = state
        .seats
        .iter()
        .any(|o| o.seat != seat && o.tile == tid && !o.in_black_hole);
    if has_other_occupant && s.has_black_key {
        score += 2_200;
    }
    if has_other_occupant && s.plague {
        score += 800;
    }

    match tile.kind {
        TileKind::Key => {
            if let Some(r) = tile.realm {
                if state.key_supply[r.index()] > 0 {
                    score += if s.keys[r.index()] == 0 { 1_600 } else { 220 };
                }
            }
        }
        TileKind::Fly if !s.no_fly && !s.plague => score += 950,
        TileKind::Time => score += match style {
            BotStyle::Cautious => 520,
            BotStyle::Balanced => 620,
            BotStyle::Aggressive => 550,
        },
        TileKind::Duel => {
            if s.has_black_key {
                score += 1_100; // Great way to offload the Black Key!
            } else if s.has_any_stealable() {
                score += match style {
                    BotStyle::Cautious => 120,
                    BotStyle::Balanced => 480,
                    BotStyle::Aggressive => 980,
                };
            }
        }
        TileKind::Fate => score += match style {
            BotStyle::Cautious => 80,
            BotStyle::Balanced => 260,
            BotStyle::Aggressive => 440,
        },
        TileKind::Gravestone => score += 280,
        TileKind::BlackHole => score -= 3_000,
        TileKind::BlackKey if state.black_key_on_board => score -= 2_500,
        _ => {}
    }

    score
}

/// Summary metrics of one simulated Nachtwache match.
#[derive(Debug, Clone)]
pub struct SimRecord {
    pub players: usize,
    pub styles: Vec<BotStyle>,
    pub outcome: GameOutcome,
    pub turns: u32,
    pub elapsed_secs: u32,
    pub remaining_secs: u32,
    pub host_events: u32,
    pub duels: u32,
    pub black_hole_trips: u32,
    pub fear_draws: u32,
    pub time_cards_played: u32,
    pub max_distinct_keys: u8,
}

/// Plays a complete simulated match with bots and realistic human turn-time pacing.
pub fn simulate_game(seed: u64, player_count: usize, config: RulesConfig) -> SimRecord {
    let mut rng = StdRng::seed_from_u64(seed ^ 0x9E37_79B9_7F4A_7C15);
    let styles: Vec<BotStyle> = (0..player_count)
        .map(|i| STYLES[(seed as usize + i) % STYLES.len()])
        .collect();
    let total_secs = config.total_secs;
    let mut state = GameState::new(seed, player_count, config);

    let mut time_cards_played = 0u32;
    let mut duels = 0u32;
    let mut steps = 0u32;

    while !state.is_over() && steps < 4_000 {
        steps += 1;

        // Bots check if any Time card in their hand is currently active & helpful!
        let rem = state.remaining_secs;
        let tot = state.config.total_secs;
        for seat_idx in 0..player_count {
            let playable = state.seats[seat_idx].time_hand.iter().position(|&cidx| {
                let c = &DECK.time_cards[cidx];
                c.trigger.is_active_now(rem, tot)
                    && (c.effect != "escape_black_hole" || state.seats[seat_idx].in_black_hole)
                    && (c.effect != "swap_out_black_hole" || state.seats[seat_idx].in_black_hole)
            });
            if let Some(hidx) = playable {
                if state.play_time_card(seat_idx, hidx, None).is_ok() {
                    time_cards_played += 1;
                }
            }
        }

        // Advance realistic turn time when starting a new RollOrEscape (approx 11–18s per player turn,
        // scaled subtly with total_secs so Kurz/Normal/Lang feel properly paced!)
        let is_turn_start = matches!(state.pending, Some(PendingDecision::RollOrEscape { .. }));
        if let Some(PendingDecision::HostObedience { pending_seats, .. }) = &state.pending {
            // 85% of phones obey in time; ~15% fumble/miss!
            let seats_clone = pending_seats.clone();
            for s in seats_clone {
                if rng.random_bool(0.85) {
                    let _ = state.apply_decision(Decision::ObeyHost(s));
                }
            }
            if matches!(state.pending, Some(PendingDecision::HostObedience { .. })) {
                let _ = state.apply_decision(Decision::FinishHostObedience);
            }
            state.advance_clock(rng.random_range(12..=20));
            continue;
        }

        let acting_seat = match &state.pending {
            Some(PendingDecision::RollOrEscape { seat, .. })
            | Some(PendingDecision::ChooseMove { seat, .. })
            | Some(PendingDecision::ChooseFlyTarget { seat, .. })
            | Some(PendingDecision::ChooseDuelTarget { seat, .. })
            | Some(PendingDecision::ChooseTargetPlayer { seat, .. })
            | Some(PendingDecision::ChoosePenalty { seat, .. }) => *seat,
            Some(PendingDecision::ChooseRouletteNumber { picker, .. }) => *picker,
            _ => state.active_seat,
        };

        let dec = decide(&state, styles[acting_seat]);
        let _ = state.apply_decision(dec);

        for ev in state.drain_events() {
            if matches!(ev, super::rules::GameEvent::DuelResolved { .. }) {
                duels += 1;
            }
        }

        if is_turn_start && !state.is_over() {
            // Average Spieltisch living-room phone turn: ~9–12s (tap dice, tap stone, read icon)
            let turn_secs = rng.random_range(8..=12);
            state.advance_clock(turn_secs);
        }
    }

    let outcome = state.outcome.unwrap_or(GameOutcome::HostWon);
    let black_hole_trips = state.seats.iter().map(|s| u32::from(s.black_hole_trips)).sum();
    let fear_draws = state.seats.iter().map(|s| u32::from(s.fear_draws)).sum();
    let max_distinct_keys = state.seats.iter().map(|s| s.distinct_key_colors()).max().unwrap_or(0);

    SimRecord {
        players: player_count,
        styles,
        outcome,
        turns: state.turn_number,
        elapsed_secs: total_secs.saturating_sub(state.remaining_secs),
        remaining_secs: state.remaining_secs,
        host_events: state.host.events_fired,
        duels,
        black_hole_trips,
        fear_draws,
        time_cards_played,
        max_distinct_keys,
    }
}
