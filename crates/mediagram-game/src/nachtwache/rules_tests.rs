use super::*;
use crate::nachtwache::bots::{simulate_game, BotStyle};
use crate::nachtwache::board::GATE_THRESHOLD_ID;
use crate::nachtwache::cards::{Edition, FateEffect, DECK, DURATION_KURZ_SECS, DURATION_NORMAL_SECS};

#[test]
fn setup_initializes_realms_numbers_keys_and_gravestones() {
    let st = GameState::new(42, 4, RulesConfig::default());
    assert_eq!(st.seats.len(), 4);
    // 4 players each start with 1 key of their own realm (drawn from the 36-key supply).
    let supply_sum: u8 = st.key_supply.iter().sum();
    let held_sum: u8 = st.seats.iter().map(|s| s.total_keys()).sum();
    assert_eq!(supply_sum + held_sum, 36);
    assert!(st.black_key_on_board);
    assert_eq!(st.remaining_secs, DURATION_NORMAL_SECS);
    assert!(st.outcome.is_none());

    // Unique player numbers 1..=6 and each seat starts on its own realm's gravestone.
    let mut nums = std::collections::HashSet::new();
    for s in &st.seats {
        assert!((1..=6).contains(&s.number));
        assert!(nums.insert(s.number));
        assert_eq!(s.tile, st.board.gravestone(s.realm));
    }
}

#[test]
fn own_realm_key_auto_escapes_black_hole() {
    let mut st = GameState::new(7, 2, RulesConfig::default());
    let own_realm = st.seats[0].realm;
    st.banish_seat(0, None);
    assert!(st.seats[0].in_black_hole);

    // Grant own realm key and open seat 0's turn -> auto-escapes!
    st.seats[0].keys[own_realm.index()] = 1;
    st.active_seat = 0;
    st.open_turn_for_active();
    assert!(!st.seats[0].in_black_hole);
    assert!(matches!(
        st.pending,
        Some(PendingDecision::RollOrEscape { seat: 0, in_black_hole: false, max_dice: 2, .. })
    ));
}

#[test]
fn black_key_blocks_gate_entry_and_passes_on_co_occupancy() {
    let mut st = GameState::new(11, 2, RulesConfig::default());
    st.seats[0].keys = [1; 6];
    assert!(st.seats[0].can_enter_gate());

    // Taking Black Key blocks winning until handed off.
    st.seats[0].has_black_key = true;
    assert!(!st.seats[0].can_enter_gate());

    // Moving onto seat 1's tile hands off the Black Key!
    let dest = st.seats[1].tile;
    st.check_co_occupancy(0, dest);
    assert!(!st.seats[0].has_black_key);
    assert!(st.seats[1].has_black_key);
    assert!(st.seats[0].can_enter_gate());
}

#[test]
fn counter_steal_fate_card_reverses_key_theft() {
    let mut st = GameState::new(19, 2, RulesConfig::default());
    let attacker_realm = st.seats[0].realm;
    // Give attacker exactly 1 key and defender 1 key + the matching CounterSteal Fate card
    st.seats[0].keys = [1, 0, 0, 0, 0, 0];
    st.seats[1].keys = [0, 1, 0, 0, 0, 0];
    let counter_idx = DECK
        .fate_cards
        .iter()
        .position(|c| matches!(c.effect, FateEffect::CounterSteal { target_realm } if target_realm as usize == attacker_realm.index()))
        .expect("counter steal card exists for every realm");
    st.seats[1].kept_fate.push(counter_idx);

    st.steal_blind_key(0, 1);
    // Reversed! Defender keeps their key AND stole attacker's key!
    assert_eq!(st.seats[0].total_keys(), 0);
    assert_eq!(st.seats[1].total_keys(), 2);
    assert!(st.seats[1].kept_fate.is_empty());
    assert!(st.events.iter().any(|e| matches!(e, GameEvent::CounterStealTriggered { defender: 1, attacker: 0 })));
}

#[test]
fn host_clock_progresses_four_phases_and_wins_at_zero() {
    let mut st = GameState::new(99, 3, RulesConfig {
        edition: Edition::Adult,
        total_secs: DURATION_KURZ_SECS,
        ..RulesConfig::default()
    });
    assert_eq!(st.host.current_phase, 1);

    // Advance into Phase 2 (65% remaining)
    st.advance_clock(DURATION_KURZ_SECS * 35 / 100);
    assert_eq!(st.host.current_phase, 2);

    // Finish any pending obedience check if triggered
    if matches!(st.pending, Some(PendingDecision::HostObedience { .. })) {
        let _ = st.apply_decision(Decision::FinishHostObedience);
    }

    // Advance into Phase 4 (10% remaining)
    st.advance_clock(DURATION_KURZ_SECS * 55 / 100);
    assert_eq!(st.host.current_phase, 4);

    // Hit 00:00 -> Host wins!
    st.advance_clock(DURATION_KURZ_SECS);
    assert_eq!(st.remaining_secs, 0);
    assert_eq!(st.outcome, Some(GameOutcome::HostWon));
}

#[test]
fn adaptive_time_card_plays_in_window_and_expires_after() {
    let mut st = GameState::new(23, 2, RulesConfig {
        total_secs: DURATION_KURZ_SECS,
        ..RulesConfig::default()
    });
    // Find a bonus_turns Time card with a window or AtPct
    let card_idx = DECK
        .time_cards
        .iter()
        .position(|c| c.effect == "bonus_turns")
        .expect("bonus_turns time card exists");
    let trig = DECK.time_cards[card_idx].trigger;
    let (hi, lo) = trig.window_secs(DURATION_KURZ_SECS).expect("timed trigger");

    st.seats[0].time_hand.push(card_idx);
    // Before window -> rejected
    st.remaining_secs = (hi + 50).min(DURATION_KURZ_SECS);
    assert!(st.play_time_card(0, 0, None).is_err());

    // Inside window -> succeeds & grants bonus turns!
    st.remaining_secs = (hi + lo) / 2;
    assert!(st.play_time_card(0, 0, None).is_ok());
    assert!(st.seats[0].bonus_turns >= 2);
    assert!(st.seats[0].time_hand.is_empty());

    // Put another copy in hand and pass past `lo` -> auto-pruned by advance_clock!
    st.seats[0].time_hand.push(card_idx);
    st.remaining_secs = lo + 5;
    st.advance_clock(10);
    assert!(st.seats[0].time_hand.is_empty());
}

#[test]
fn gate_threshold_fear_draw_wins_or_bounces_keeping_keys() {
    let mut st = GameState::new(5, 2, RulesConfig::default());
    st.seats[0].keys = [1; 6];
    st.seats[0].tile = GATE_THRESHOLD_ID;
    st.seats[0].at_gate_ready = true;
    // Force only seat 0's fear in bowl to verify win path cleanly
    st.fear_bowl = vec![0];
    st.active_seat = 0;
    st.open_turn_for_active();
    assert!(matches!(st.outcome, Some(GameOutcome::PlayerWon { seat: 0, .. })));

    // Verify wrong-fear bounce back to gravestone keeping all 6 keys!
    let mut st2 = GameState::new(5, 2, RulesConfig::default());
    st2.seats[0].keys = [1; 6];
    st2.seats[0].tile = GATE_THRESHOLD_ID;
    st2.seats[0].at_gate_ready = true;
    st2.fear_bowl = vec![1]; // guaranteed NOT seat 0's fear
    st2.active_seat = 0;
    st2.open_turn_for_active();
    assert!(st2.outcome.is_none());
    assert_eq!(st2.seats[0].tile, st2.board.gravestone(st2.seats[0].realm));
    assert_eq!(st2.seats[0].distinct_key_colors(), 6);
    assert!(!st2.seats[0].at_gate_ready);
}

#[test]
fn bots_complete_games_cleanly_for_two_to_six_players() {
    for n in 2..=6 {
        let rec = simulate_game(100 + n as u64, n, RulesConfig::default());
        assert!(rec.turns > 5);
        assert!(rec.host_events >= 1);
        assert!(rec.styles.iter().all(|s| matches!(s, BotStyle::Cautious | BotStyle::Balanced | BotStyle::Aggressive)));
    }
}
