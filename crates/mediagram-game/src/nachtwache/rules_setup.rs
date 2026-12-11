//! Match setup: the tunable `RulesConfig`, and `GameState::new`, which seats the realms,
//! player numbers and starting keys and shuffles the decks.

use rand::rngs::StdRng;
use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};

use super::board::{Board, Realm};
use super::cards::{Edition, DECK, DURATION_KURZ_SECS, DURATION_LANG_SECS, DURATION_NORMAL_SECS};
use super::host_director::HostDirector;
use super::rules::{GameState, SeatState};
use crate::protocol::GameLength;

/// Tunable rule parameters (used by both the live game and the simulator).
#[derive(Debug, Clone)]
pub struct RulesConfig {
    pub edition: Edition,
    pub total_secs: u32,
    /// Keys of each color available on the board at start (classic: 6).
    pub keys_per_realm: u8,
    /// Number of distinct starting keys each player receives at setup (0 = classic hard, 1 = own realm, 2 = Kurz sprint).
    pub starting_keys: u8,
    /// If true, holding a key of your own realm color auto-frees you from a Black Hole on your turn.
    pub own_key_escapes_black_hole: bool,
}

impl Default for RulesConfig {
    fn default() -> Self {
        Self {
            edition: Edition::Teen,
            total_secs: DURATION_NORMAL_SECS,
            keys_per_realm: 6,
            starting_keys: 1,
            own_key_escapes_black_hole: true,
        }
    }
}

impl RulesConfig {
    pub fn for_length(edition: Edition, length: GameLength) -> Self {
        let (total_secs, starting_keys) = match length {
            GameLength::Short => (DURATION_KURZ_SECS, 2),
            GameLength::Normal | GameLength::Exactly(_) => (DURATION_NORMAL_SECS, 1),
            GameLength::Long => (DURATION_LANG_SECS, 0),
        };
        Self { edition, total_secs, starting_keys, ..Self::default() }
    }
}

impl GameState {
    /// Creates a new deterministic match for `player_count` (`2..=6`) players.
    pub fn new(seed: u64, player_count: usize, config: RulesConfig) -> Self {
        assert!((2..=6).contains(&player_count), "Nachtwache supports 2–6 players");
        let mut rng = StdRng::seed_from_u64(seed);
        let board = Board::build();

        // Blindly shuffle player numbers 1..=6 and assign unique numbers to seats.
        let mut numbers: Vec<u8> = (1..=6).collect();
        numbers.shuffle(&mut rng);

        // Assign distinct realms (evenly spaced around the board for 2–3 players, sequential for 4–6).
        let realm_indices: Vec<usize> = match player_count {
            2 => vec![0, 3],
            3 => vec![0, 2, 4],
            _ => (0..player_count).collect(),
        };

        let mut key_supply = [config.keys_per_realm; 6];
        let eff_start_keys = config.starting_keys.saturating_add(u8::from(player_count >= 5)).min(5);
        let mut seats = Vec::with_capacity(player_count);
        for (seat_idx, &r_idx) in realm_indices.iter().enumerate() {
            let realm = Realm::from_index(r_idx).expect("valid realm");
            let grav = board.gravestone(realm);
            let default_fear = format!("Angst von Spieler {}", seat_idx + 1);
            let mut keys = [0u8; 6];
            for k_off in 0..usize::from(eff_start_keys) {
                let kr = (r_idx + k_off) % 6;
                if key_supply[kr] > 0 {
                    key_supply[kr] -= 1;
                    keys[kr] += 1;
                }
            }
            seats.push(SeatState {
                seat: seat_idx,
                realm,
                number: numbers[seat_idx],
                tile: grav,
                keys,
                has_black_key: false,
                in_black_hole: false,
                skip_turns: 0,
                bonus_turns: 0,
                frozen_until_rem_secs: None,
                plague: false,
                no_fly: false,
                bounty: false,
                rack_exposed: false,
                kept_fate: Vec::new(),
                time_hand: Vec::new(),
                at_gate_ready: false,
                tried_fears: Vec::new(),
                fear_text: default_fear,
                duels_won: 0,
                black_hole_trips: 0,
                fear_draws: 0,
            });
        }

        let mut fate_deck: Vec<usize> = (0..DECK.fate_cards.len()).collect();
        fate_deck.shuffle(&mut rng);
        let mut time_deck: Vec<usize> = (0..DECK.time_cards.len()).collect();
        time_deck.shuffle(&mut rng);

        let chosen_one = rng.random_range(0..player_count);
        let fear_bowl: Vec<usize> = (0..player_count).collect();
        let total_secs = config.total_secs;

        let mut state = Self {
            config,
            board,
            seats,
            key_supply,
            black_key_on_board: true,
            chosen_one,
            active_seat: 0,
            remaining_secs: total_secs,
            block_key_gain_until: None,
            last_duel_winner: None,
            turn_number: 1,
            pending: None,
            outcome: None,
            host: HostDirector::new(),
            events: Vec::new(),
            fate_deck,
            time_deck,
            fear_bowl,
            rng,
        };
        state.open_turn_for_active();
        state
    }
}
