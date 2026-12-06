//! Full-game simulator: bots play a match with realistic phone turn times, for `nachtwache-sim`
//! and the rules tests.

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use super::bots::{decide, BotStyle, STYLES};
use super::cards::DECK;
use super::rules::{Decision, GameOutcome, GameState, PendingDecision, RulesConfig};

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
            if let Some(hidx) = playable
                && state.play_time_card(seat_idx, hidx, None).is_ok() {
                    time_cards_played += 1;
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
