//! Pure deterministic rule engine for **Nachtwache** (2–6 players, two editions).
//!
//! Models the entire Atmosfear-inspired real-time horror board game cleanly:
//! - 86-stone board graph (`board.rs`) + 50 Fate cards + 48 adaptive Time cards (`cards.rs`)
//! - 36 keys (6 colors × 6 supply) + 1 cursed Black Key (hidden racks on phones!)
//! - 1-or-2 dice choice per turn, Gravestone rolls, Duels (with blind key steals & secret
//!   counter-traps), Fly jumps, Black Hole escape (own-color auto-escape, roll own number,
//!   or escape card), Fate & adaptive Time card resolution, Host Director interruptions,
//!   and the central Gate Fear-draw finale against the never-pausing countdown clock.

use rand::rngs::StdRng;
use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::board::{Board, Realm, TileId, TileKind, Zone, BLACK_KEY_TILE, GATE_THRESHOLD_ID};
use super::cards::{
    Edition, FateEffect, DECK, DURATION_KURZ_SECS, DURATION_LANG_SECS, DURATION_NORMAL_SECS,
};
use super::host_director::{remaining_pct, HostBeat, HostDirector, HostEvent, HostEventKind};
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
            GameLength::Normal => (DURATION_NORMAL_SECS, 1),
            GameLength::Long => (DURATION_LANG_SECS, 0),
        };
        Self { edition, total_secs, starting_keys, ..Self::default() }
    }
}

/// One seated player's complete state (keys & cards stay private on their phone).
#[derive(Debug, Clone)]
pub struct SeatState {
    pub seat: usize,
    pub realm: Realm,
    /// Blindly drawn player number `1..=6` (visible to everyone).
    pub number: u8,
    pub tile: TileId,
    /// Collected keys per realm color (`0..6`). Private unless `rack_exposed` is true.
    pub keys: [u8; 6],
    /// Holding the cursed Black Key prevents winning until lost in a Duel or handed off.
    pub has_black_key: bool,
    pub in_black_hole: bool,
    pub skip_turns: u8,
    pub bonus_turns: u8,
    /// Frozen by a Time card while `remaining_secs > until`.
    pub frozen_until_rem_secs: Option<u32>,
    /// *Die Seuche*: cannot use Fly stones and rolls max 1 die until passed on by landing on another player.
    pub plague: bool,
    /// *Abgestürzt*: cannot use Fly stones for the rest of the game.
    pub no_fly: bool,
    /// *Harte Strafe*: anyone who banishes or steals a key from this player gains 1 bonus turn.
    pub bounty: bool,
    pub rack_exposed: bool,
    /// Indices into `DECK.fate_cards` kept in hand (escape, immunity, counter-steal, gravestone trap, startle).
    pub kept_fate: Vec<usize>,
    /// Indices into `DECK.time_cards` currently held in hand.
    pub time_hand: Vec<usize>,
    /// True once the player landed on Gate Threshold; next turn draws a Fear slip!
    pub at_gate_ready: bool,
    /// Fear slips already drawn (and eliminated for this player) on earlier Gate attempts.
    pub tried_fears: Vec<usize>,
    pub fear_text: String,
    /// Stats for balance reporting & end-of-game awards.
    pub duels_won: u16,
    pub black_hole_trips: u16,
    pub fear_draws: u16,
}

impl SeatState {
    pub fn distinct_key_colors(&self) -> u8 {
        self.keys.iter().filter(|&&c| c > 0).count() as u8
    }

    pub fn total_keys(&self) -> u8 {
        self.keys.iter().sum()
    }

    pub fn can_enter_gate(&self) -> bool {
        self.distinct_key_colors() == 6 && !self.has_black_key
    }

    pub fn has_any_stealable(&self) -> bool {
        self.total_keys() > 0 || self.has_black_key
    }

    pub fn has_escape_fate(&self) -> Option<usize> {
        self.kept_fate.iter().position(|&idx| {
            matches!(DECK.fate_cards[idx].effect, FateEffect::EscapeBlackHole { .. })
        })
    }

    pub fn has_immunity_fate(&self) -> Option<usize> {
        self.kept_fate.iter().position(|&idx| {
            matches!(DECK.fate_cards[idx].effect, FateEffect::Immunity { .. })
        })
    }

    pub fn counter_steal_for(&self, attacker_realm: Realm) -> Option<usize> {
        self.kept_fate.iter().position(|&idx| {
            matches!(
                DECK.fate_cards[idx].effect,
                FateEffect::CounterSteal { target_realm } if target_realm as usize == attacker_realm.index()
            )
        })
    }

    pub fn gravestone_steal_for(&self, visitor_realm: Realm) -> Option<usize> {
        self.kept_fate.iter().position(|&idx| {
            matches!(
                DECK.fate_cards[idx].effect,
                FateEffect::GravestoneStealTime { target_realm } if target_realm as usize == visitor_realm.index()
            )
        })
    }
}

/// How the game ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export, rename = "NachtwacheOutcome")]
pub enum GameOutcome {
    /// `seat` drew their own Fear slip at the Gate with all 6 keys and no Black Key!
    PlayerWon { seat: u8, remaining_secs: u32 },
    /// The countdown clock hit `00:00` — Der Nachtwächter wins!
    HostWon,
}

/// What player input the engine is waiting on right now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PendingDecision {
    /// Active player chooses 1 or 2 dice to roll (or Black Hole escape action).
    RollOrEscape {
        seat: usize,
        in_black_hole: bool,
        max_dice: u8,
        can_use_escape_card: bool,
    },
    /// Active player chooses a destination tile from the legal moves for `roll`.
    ChooseMove {
        seat: usize,
        roll: u8,
        options: Vec<TileId>,
    },
    /// Active player landed on a Fly stone and chooses which other Fly stone to jump to.
    ChooseFlyTarget {
        seat: usize,
        targets: Vec<TileId>,
    },
    /// Active player landed on a Duel stone and chooses an opponent to challenge.
    ChooseDuelTarget {
        seat: usize,
        targets: Vec<usize>,
    },
    /// Fate card or Host Decree asks `seat` to choose a target player.
    ChooseTargetPlayer {
        seat: usize,
        reason: TargetReason,
        targets: Vec<usize>,
    },
    /// Fate card "Qual der Wahl" asks `seat` to choose option A (0) or option B (1).
    ChoosePenalty {
        seat: usize,
        variant: PenaltyVariant,
        remaining_seats: Vec<usize>,
    },
    /// Fate card "Nummer wählen" asks `picker` to call a number `1..=6`.
    ChooseRouletteNumber {
        picker: usize,
        variant: u8,
    },
    /// Host Obedience Check: all listed seats must respond (slowest / missed gets punished).
    HostObedience {
        event: HostEvent,
        pending_seats: Vec<usize>,
        responded_order: Vec<usize>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetReason {
    BanishToBlackHole,
    ReturnOneKey,
    BountyMark,
    PassBlackKeyInner,
    ChosenOneBanish,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PenaltyVariant {
    /// 0: return to own gravestone & skip 1 turn · 1: return 1 key to board
    GravestoneOrKey,
    /// 0: expose key rack permanently · 1: roll 1 die & return up to that many keys
    RevealOrRollKeys,
}

/// Player decision sent to `GameState::apply_decision`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    /// Roll `1` or `2` dice (ignored when in Black Hole — always 1 die).
    RollDice(u8),
    /// Spend a kept Escape Fate card to leave the Black Hole immediately.
    UseEscapeCard,
    /// Move to one of the legal `TileId`s.
    MoveTo(TileId),
    /// Jump to one of the other Fly stones.
    FlyTo(TileId),
    /// Pick a target seat (for Duel, Banish, ReturnKey, Bounty, PassBlackKey, ChosenOne).
    PickSeat(usize),
    /// Pick option `0` or `1` on a ChoiceAllPenalty Fate card.
    PickPenalty(u8),
    /// Call a number `1..=6` on a NumberRoulette Fate card.
    PickNumber(u8),
    /// Tap "JA, MEIN WÄCHTER!" during a Host Obedience Check.
    ObeyHost(usize),
    /// Timeout/resolve a Host Obedience Check (punishes non-responders, or slowest if everyone answered).
    FinishHostObedience,
}

/// Concise event emitted by state transitions (drives TV banners, animations, sound cues, & sim telemetry).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameEvent {
    DiceRolled { seat: usize, dice: Vec<u8>, total: u8 },
    Moved { seat: usize, from: TileId, to: TileId },
    KeyGained { seat: usize, realm: Realm },
    KeyReturned { seat: usize, realm: Realm },
    KeyStolen { winner: usize, loser: usize, realm: Option<Realm>, was_black_key: bool },
    CounterStealTriggered { defender: usize, attacker: usize },
    BlackKeyTaken { seat: usize },
    BlackKeyPassed { from: usize, to: usize },
    PlaguePassed { from: usize, to: usize },
    DuelResolved { attacker: usize, defender: usize, roll_a: u8, roll_d: u8, winner: usize },
    Banished { seat: usize, to: TileId },
    EscapedBlackHole { seat: usize, reason: &'static str },
    FateDrawn { seat: usize, card_id: String },
    TimeDrawn { seat: usize, card_id: String, expired: bool },
    TimePlayed { seat: usize, card_id: String },
    HostAppeared(HostEvent),
    FearDrawn { seat: usize, drew_own: bool, owner_seat: usize },
    GameEnded(GameOutcome),
}

/// Complete authoritative game state for one Nachtwache match.
#[derive(Debug, Clone)]
pub struct GameState {
    pub config: RulesConfig,
    pub board: Board,
    pub seats: Vec<SeatState>,
    pub key_supply: [u8; 6],
    pub black_key_on_board: bool,
    pub chosen_one: usize,
    pub active_seat: usize,
    pub remaining_secs: u32,
    /// Global Time-card effect: while `remaining_secs >= until`, nobody can take keys from the board.
    pub block_key_gain_until: Option<u32>,
    /// Last duel winner & stolen realm (for `steal_duel_winner_key` Time card).
    pub last_duel_winner: Option<usize>,
    pub turn_number: u32,
    pub pending: Option<PendingDecision>,
    pub outcome: Option<GameOutcome>,
    pub host: HostDirector,
    pub events: Vec<GameEvent>,
    /// Shuffled deck queues (indices into `DECK.fate_cards` / `DECK.time_cards`).
    fate_deck: Vec<usize>,
    time_deck: Vec<usize>,
    /// Remaining fear slips in the central Gate bowl (seat indices).
    fear_bowl: Vec<usize>,
    rng: StdRng,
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

    pub fn set_fear_text(&mut self, seat: usize, text: String) {
        if let Some(s) = self.seats.get_mut(seat) {
            if !text.trim().is_empty() {
                s.fear_text = text.trim().to_string();
            }
        }
    }

    pub fn remaining_pct(&self) -> u8 {
        remaining_pct(self.remaining_secs, self.config.total_secs)
    }

    pub fn is_over(&self) -> bool {
        self.outcome.is_some()
    }

    pub fn drain_events(&mut self) -> Vec<GameEvent> {
        std::mem::take(&mut self.events)
    }

    /// Advances the real-time countdown clock by `elapsed_secs`.
    /// Prunes expired Time cards, triggers Host interruptions when due, and ends the game at `00:00`.
    pub fn advance_clock(&mut self, elapsed_secs: u32) {
        if self.is_over() || elapsed_secs == 0 {
            return;
        }
        self.remaining_secs = self.remaining_secs.saturating_sub(elapsed_secs);

        // Expire global block_key_gain window
        if let Some(until) = self.block_key_gain_until {
            if self.remaining_secs < until {
                self.block_key_gain_until = None;
            }
        }

        // Unfreeze seats whose freeze clock expired & prune expired Time cards from hands
        let rem = self.remaining_secs;
        let tot = self.config.total_secs;
        for s in &mut self.seats {
            if let Some(until) = s.frozen_until_rem_secs {
                if rem <= until {
                    s.frozen_until_rem_secs = None;
                }
            }
            s.time_hand.retain(|&idx| !DECK.time_cards[idx].trigger.is_expired(rem, tot));
        }

        if self.remaining_secs == 0 {
            let out = GameOutcome::HostWon;
            self.outcome = Some(out);
            self.pending = None;
            self.events.push(GameEvent::GameEnded(out));
            return;
        }

        // Only trigger a new Host interruption when not already inside a Host Obedience check
        if !matches!(self.pending, Some(PendingDecision::HostObedience { .. })) {
            if let Some(beat) = self.host.poll(self.remaining_secs, self.config.total_secs) {
                self.trigger_host_beat(beat);
            }
        }
    }

    fn trigger_host_beat(&mut self, beat: &'static HostBeat) {
        let phase = self.host.current_phase;
        let line = HostDirector::line_for(beat, self.config.edition).to_string();
        let mut affected = Vec::new();

        match beat.kind {
            HostEventKind::OpeningChosenOne => {
                affected.push(self.chosen_one as u8);
            }
            HostEventKind::ObedienceCheck => {
                let eligible: Vec<usize> = self
                    .seats
                    .iter()
                    .filter(|s| !s.in_black_hole)
                    .map(|s| s.seat)
                    .collect();
                if !eligible.is_empty() {
                    affected = eligible.iter().map(|&i| i as u8).collect();
                    let ev = HostEvent {
                        phase,
                        kind: beat.kind,
                        line: line.clone(),
                        affected_seats: affected.clone(),
                        requires_obedience: true,
                    };
                    self.events.push(GameEvent::HostAppeared(ev.clone()));
                    self.pending = Some(PendingDecision::HostObedience {
                        event: ev,
                        pending_seats: eligible,
                        responded_order: Vec::new(),
                    });
                    return;
                }
            }
            HostEventKind::InnerRingReckoning => {
                let trespassers: Vec<usize> = self
                    .seats
                    .iter()
                    .filter(|s| {
                        !s.in_black_hole
                            && !s.can_enter_gate()
                            && matches!(
                                self.board.tile(s.tile).zone,
                                Zone::Spoke(_) | Zone::InnerRing
                            )
                    })
                    .map(|s| s.seat)
                    .collect();
                for s_idx in trespassers {
                    if self.consume_immunity(s_idx) {
                        continue;
                    }
                    affected.push(s_idx as u8);
                    self.banish_seat(s_idx, None);
                }
            }
            HostEventKind::BlackHoleAmnesty => {
                for s_idx in 0..self.seats.len() {
                    if self.seats[s_idx].in_black_hole {
                        self.seats[s_idx].in_black_hole = false;
                        affected.push(s_idx as u8);
                        self.events.push(GameEvent::EscapedBlackHole {
                            seat: s_idx,
                            reason: "host_amnesty",
                        });
                    }
                }
            }
            HostEventKind::BanishNumber { number } => {
                if let Some(target) = self
                    .seats
                    .iter()
                    .find(|s| s.number == number && !s.in_black_hole)
                    .map(|s| s.seat)
                {
                    if !self.consume_immunity(target) {
                        affected.push(target as u8);
                        self.banish_seat(target, None);
                    }
                }
            }
            HostEventKind::RealmSpotlight { realm } => {
                // Anyone standing in `realm` (or its home character if empty) gets 1 key of `realm`!
                // Plus on Green (Phase 4 10%), also free any Black Hole prisoners so the finale races!
                if realm == Realm::Green {
                    for s_idx in 0..self.seats.len() {
                        if self.seats[s_idx].in_black_hole {
                            self.seats[s_idx].in_black_hole = false;
                            self.events.push(GameEvent::EscapedBlackHole {
                                seat: s_idx,
                                reason: "host_amnesty",
                            });
                        }
                    }
                }
                let mut recipients: Vec<usize> = self
                    .seats
                    .iter()
                    .filter(|s| !s.in_black_hole && self.board.tile(s.tile).realm == Some(realm))
                    .map(|s| s.seat)
                    .collect();
                if recipients.is_empty() {
                    if let Some(owner) = self.seats.iter().find(|s| s.realm == realm).map(|s| s.seat) {
                        recipients.push(owner);
                    }
                }
                for r_seat in recipients {
                    if self.grant_key_from_supply(r_seat, realm) {
                        affected.push(r_seat as u8);
                    }
                }
            }
            HostEventKind::UnderdogGift => {
                let min_k = self.seats.iter().map(|s| s.distinct_key_colors()).min().unwrap_or(0);
                let underdogs: Vec<usize> = self
                    .seats
                    .iter()
                    .filter(|s| s.distinct_key_colors() == min_k)
                    .map(|s| s.seat)
                    .collect();
                for u_seat in underdogs {
                    if let Some(r_idx) = (0..6).find(|&r| self.seats[u_seat].keys[r] == 0 && self.key_supply[r] > 0) {
                        if self.grant_key_from_supply(u_seat, Realm::from_index(r_idx).unwrap()) {
                            affected.push(u_seat as u8);
                        }
                    }
                }
            }
            HostEventKind::ChosenOneBanish => {
                let targets: Vec<usize> = self
                    .seats
                    .iter()
                    .filter(|s| s.seat != self.chosen_one && !s.in_black_hole)
                    .map(|s| s.seat)
                    .collect();
                affected.push(self.chosen_one as u8);
                let ev = HostEvent {
                    phase,
                    kind: beat.kind,
                    line,
                    affected_seats: affected,
                    requires_obedience: false,
                };
                self.events.push(GameEvent::HostAppeared(ev));
                if !targets.is_empty() {
                    self.pending = Some(PendingDecision::ChooseTargetPlayer {
                        seat: self.chosen_one,
                        reason: TargetReason::ChosenOneBanish,
                        targets,
                    });
                }
                return;
            }
            HostEventKind::LeaderKeyTax => {
                if let Some(leader) = self.key_leader_seat() {
                    if !self.consume_immunity(leader) && self.return_one_key_from(leader).is_some() {
                        affected.push(leader as u8);
                    }
                }
            }
            HostEventKind::PassTheCurse => {
                let n = self.seats.len();
                let gifts: Vec<Option<usize>> = (0..n)
                    .map(|i| self.seats[i].time_hand.pop())
                    .collect();
                for (i, gift) in gifts.into_iter().enumerate() {
                    if let Some(card) = gift {
                        self.seats[(i + 1) % n].time_hand.push(card);
                    }
                }
                self.chosen_one = (self.chosen_one + 1) % n;
                affected.push(self.chosen_one as u8);
            }
            HostEventKind::FinalWarning => {}
        }

        self.events.push(GameEvent::HostAppeared(HostEvent {
            phase,
            kind: beat.kind,
            line,
            affected_seats: affected,
            requires_obedience: false,
        }));
    }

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
            ) => {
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
            (
                PendingDecision::ChoosePenalty {
                    seat,
                    variant,
                    mut remaining_seats,
                },
                Decision::PickPenalty(choice),
            ) => {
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
                Ok(())
            }
            (
                PendingDecision::ChooseRouletteNumber { picker, variant },
                Decision::PickNumber(num),
            ) => {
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

    /// Plays an active Time card from `seat`'s hand (usable at any time during its clock window!).
    pub fn play_time_card(
        &mut self,
        seat: usize,
        hand_idx: usize,
        target_seat: Option<usize>,
    ) -> Result<(), &'static str> {
        if self.is_over() {
            return Err("game is already over");
        }
        let card_idx = *self
            .seats
            .get(seat)
            .and_then(|s| s.time_hand.get(hand_idx))
            .ok_or("invalid time card index")?;
        let card = &DECK.time_cards[card_idx];
        if !card.trigger.is_active_now(self.remaining_secs, self.config.total_secs) {
            return Err("time card is not active right now");
        }

        // Remove from hand before executing
        self.seats[seat].time_hand.remove(hand_idx);
        let card_id = card.id.clone();
        let effect = card.effect.as_str();
        let target_realm = card.target_realm.and_then(|r| Realm::from_index(r as usize));
        let amount = card.amount.unwrap_or(1);
        let duration_pct = card.duration_pct.unwrap_or(3);
        let min_keys = card.min_keys.unwrap_or(6);

        let fallback_target = target_seat
            .filter(|&t| t < self.seats.len() && t != seat)
            .or_else(|| self.best_opponent_for(seat));

        match effect {
            "take_realm_key" => {
                if let Some(r) = target_realm {
                    self.grant_key_from_supply(seat, r);
                }
            }
            "take_current_realm_key" => {
                let r = self.board.tile(self.seats[seat].tile).realm.unwrap_or(self.seats[seat].realm);
                self.grant_key_from_supply(seat, r);
            }
            "bonus_turns" => {
                self.seats[seat].bonus_turns = self.seats[seat].bonus_turns.saturating_add(amount);
            }
            "escape_black_hole" => {
                if self.seats[seat].in_black_hole {
                    self.seats[seat].in_black_hole = false;
                    self.events.push(GameEvent::EscapedBlackHole { seat, reason: "time_card" });
                    if matches!(self.pending, Some(PendingDecision::RollOrEscape { seat: s, in_black_hole: true, .. }) if s == seat) {
                        self.open_turn_for_active();
                    }
                }
            }
            "swap_out_black_hole" => {
                if self.seats[seat].in_black_hole {
                    if let Some(t) = fallback_target {
                        if !self.seats[t].in_black_hole && !self.consume_immunity(t) {
                            let bh = self.seats[seat].tile;
                            let target_tile = self.seats[t].tile;
                            self.seats[seat].in_black_hole = false;
                            self.seats[seat].tile = target_tile;
                            self.seats[t].in_black_hole = true;
                            self.seats[t].tile = bh;
                            self.seats[t].black_hole_trips += 1;
                            self.events.push(GameEvent::EscapedBlackHole { seat, reason: "swap" });
                            self.events.push(GameEvent::Banished { seat: t, to: bh });
                        }
                    }
                }
            }
            "banish_any" | "social_scream_banish" | "social_giggle_banish" | "social_counter_scream_banish" => {
                if let Some(t) = fallback_target {
                    if !self.consume_immunity(t) {
                        self.banish_seat(t, Some(seat));
                    }
                }
            }
            "banish_chosen" => {
                let t = self.chosen_one;
                if t != seat && !self.consume_immunity(t) {
                    self.banish_seat(t, Some(seat));
                }
            }
            "banish_player_on_key_tile" => {
                if let Some(t) = self
                    .seats
                    .iter()
                    .find(|s| s.seat != seat && self.board.tile(s.tile).kind == TileKind::Key)
                    .map(|s| s.seat)
                {
                    if !self.consume_immunity(t) {
                        self.banish_seat(t, Some(seat));
                    }
                }
            }
            "banish_player_on_time_tile" => {
                if let Some(t) = self
                    .seats
                    .iter()
                    .find(|s| s.seat != seat && self.board.tile(s.tile).kind == TileKind::Time)
                    .map(|s| s.seat)
                {
                    if !self.consume_immunity(t) {
                        self.banish_seat(t, Some(seat));
                    }
                }
            }
            "banish_rich_player" => {
                if let Some(t) = self
                    .seats
                    .iter()
                    .find(|s| s.seat != seat && s.total_keys() >= min_keys)
                    .map(|s| s.seat)
                {
                    if !self.consume_immunity(t) {
                        self.banish_seat(t, Some(seat));
                    }
                }
            }
            "block_key_gain_window" => {
                let dur_secs = (self.config.total_secs * u32::from(duration_pct)) / 100;
                self.block_key_gain_until = Some(self.remaining_secs.saturating_sub(dur_secs.max(15)));
            }
            "expose_rack_roll" => {
                if let Some(t) = fallback_target {
                    self.seats[t].rack_exposed = true;
                }
            }
            "freeze_even_player" => {
                let dur = (self.config.total_secs * u32::from(duration_pct)) / 100;
                let until = self.remaining_secs.saturating_sub(dur.max(20));
                if let Some(t) = self
                    .seats
                    .iter()
                    .find(|s| s.seat != seat && s.number % 2 == 0)
                    .map(|s| s.seat)
                {
                    if !self.consume_immunity(t) {
                        self.seats[t].frozen_until_rem_secs = Some(until);
                    }
                }
            }
            "freeze_inner_ring" => {
                let dur = (self.config.total_secs * u32::from(duration_pct)) / 100;
                let until = self.remaining_secs.saturating_sub(dur.max(20));
                if let Some(t) = self
                    .seats
                    .iter()
                    .find(|s| {
                        s.seat != seat
                            && matches!(
                                self.board.tile(s.tile).zone,
                                Zone::Spoke(_) | Zone::InnerRing | Zone::GateThreshold
                            )
                    })
                    .map(|s| s.seat)
                {
                    if !self.consume_immunity(t) {
                        self.seats[t].frozen_until_rem_secs = Some(until);
                    }
                }
            }
            "give_black_key_if_on_board" => {
                if self.black_key_on_board {
                    if let Some(t) = fallback_target {
                        self.black_key_on_board = false;
                        self.seats[t].has_black_key = true;
                        self.events.push(GameEvent::BlackKeyTaken { seat: t });
                    }
                }
            }
            "jump_to_time_tile" => {
                if let Some(tile) = self
                    .board
                    .tiles
                    .iter()
                    .find(|t| t.realm == Some(self.seats[seat].realm) && t.kind == TileKind::Time)
                    .map(|t| t.id)
                {
                    let from = self.seats[seat].tile;
                    self.seats[seat].tile = tile;
                    self.events.push(GameEvent::Moved { seat, from, to: tile });
                }
            }
            "leader_returns_key" => {
                if let Some(leader) = self.key_leader_seat() {
                    if !self.consume_immunity(leader) {
                        self.return_one_key_from(leader);
                    }
                }
            }
            "realm_spotlight_roll" => {
                if let Some(r) = target_realm {
                    let roll = self.roll_d6();
                    let target_num = self
                        .seats
                        .iter()
                        .find(|s| s.realm == r)
                        .map(|s| s.number)
                        .unwrap_or(self.seats[seat].number);
                    if roll == target_num || roll >= 5 {
                        self.grant_key_from_supply(seat, r);
                    }
                }
            }
            "send_runner_to_gravestone" => {
                if let Some(t) = self
                    .seats
                    .iter()
                    .find(|s| s.seat != seat && s.distinct_key_colors() >= 5)
                    .map(|s| s.seat)
                    .or(fallback_target)
                {
                    if !self.consume_immunity(t) {
                        let grav = self.board.gravestone(self.seats[t].realm);
                        let from = self.seats[t].tile;
                        self.seats[t].tile = grav;
                        self.seats[t].at_gate_ready = false;
                        self.events.push(GameEvent::Moved { seat: t, from, to: grav });
                    }
                }
            }
            "skip_chosen_two" => {
                let t = self.chosen_one;
                if t != seat && !self.consume_immunity(t) {
                    self.seats[t].skip_turns = self.seats[t].skip_turns.saturating_add(2);
                }
            }
            "steal_any_key" | "social_scream_key" => {
                if let Some(t) = fallback_target {
                    self.steal_blind_key(seat, t);
                }
            }
            "steal_duel_winner_key" => {
                if let Some(t) = self.last_duel_winner.filter(|&w| w != seat) {
                    self.steal_blind_key(seat, t);
                }
            }
            "steal_chosen_time_cards" => {
                let t = self.chosen_one;
                if t != seat {
                    let stolen = std::mem::take(&mut self.seats[t].time_hand);
                    self.seats[seat].time_hand.extend(stolen);
                }
            }
            "steal_highest_number_time" => {
                if let Some(t) = self
                    .seats
                    .iter()
                    .filter(|s| s.seat != seat)
                    .max_by_key(|s| s.number)
                    .map(|s| s.seat)
                {
                    let stolen = std::mem::take(&mut self.seats[t].time_hand);
                    self.seats[seat].time_hand.extend(stolen);
                }
            }
            "social_scream_time_cards" => {
                if let Some(t) = fallback_target {
                    let stolen = std::mem::take(&mut self.seats[t].time_hand);
                    self.seats[seat].time_hand.extend(stolen);
                }
            }
            "social_distract_numbers" => {
                if let Some(t) = fallback_target {
                    self.seats[t].skip_turns = self.seats[t].skip_turns.saturating_add(1);
                }
            }
            "social_middle_name_draw" => {
                // Draw 1 bonus Time card!
                self.draw_time_card(seat);
            }
            "trade_key_willing" => {
                // Swap a duplicate key (or lowest-need key) with an opponent who has a key we lack
                if let Some(t) = fallback_target {
                    let give_r = (0..6).find(|&r| self.seats[seat].keys[r] > 1)
                        .or_else(|| (0..6).find(|&r| self.seats[seat].keys[r] > 0));
                    let take_r = (0..6).find(|&r| self.seats[seat].keys[r] == 0 && self.seats[t].keys[r] > 0);
                    if let (Some(g), Some(tk)) = (give_r, take_r) {
                        self.seats[seat].keys[g] -= 1;
                        self.seats[t].keys[g] += 1;
                        self.seats[t].keys[tk] -= 1;
                        self.seats[seat].keys[tk] += 1;
                    }
                }
            }
            _ => {}
        }

        self.events.push(GameEvent::TimePlayed { seat, card_id });
        Ok(())
    }

    // ------------------------------------------------------------------ internals

    fn open_turn_for_active(&mut self) {
        if self.is_over() {
            return;
        }
        // Skip seats that are frozen or have skip_turns (guard against infinite loop if everyone is skipped).
        let n = self.seats.len();
        for _ in 0..n {
            let s = &mut self.seats[self.active_seat];
            if s.skip_turns > 0 {
                s.skip_turns -= 1;
                self.active_seat = (self.active_seat + 1) % n;
                continue;
            }
            if let Some(until) = s.frozen_until_rem_secs {
                if self.remaining_secs > until {
                    self.active_seat = (self.active_seat + 1) % n;
                    continue;
                }
                s.frozen_until_rem_secs = None;
            }
            break;
        }

        let seat = self.active_seat;

        // Finale check: if standing ready on Gate Threshold with all 6 keys & no Black Key -> draw a Fear slip!
        if self.seats[seat].at_gate_ready {
            if self.seats[seat].can_enter_gate() && self.seats[seat].tile == GATE_THRESHOLD_ID {
                self.resolve_fear_draw(seat);
                return;
            } else {
                self.seats[seat].at_gate_ready = false;
            }
        }

        // Black Hole check: holding a key of your own realm color auto-escapes on your turn!
        if self.seats[seat].in_black_hole {
            let own_r = self.seats[seat].realm.index();
            if self.config.own_key_escapes_black_hole && self.seats[seat].keys[own_r] > 0 {
                self.seats[seat].in_black_hole = false;
                self.events.push(GameEvent::EscapedBlackHole {
                    seat,
                    reason: "own_realm_key",
                });
            }
        }

        let s = &self.seats[seat];
        let max_dice = if s.plague || s.in_black_hole { 1 } else { 2 };
        let can_use_escape_card = s.in_black_hole && s.has_escape_fate().is_some();
        self.pending = Some(PendingDecision::RollOrEscape {
            seat,
            in_black_hole: s.in_black_hole,
            max_dice,
            can_use_escape_card,
        });
    }

    fn resolve_fear_draw(&mut self, seat: usize) {
        self.seats[seat].fear_draws += 1;
        // Draw from slips this player has not yet eliminated (escalating tension on every Gate trip!).
        let pool: Vec<usize> = self
            .fear_bowl
            .iter()
            .copied()
            .filter(|id| !self.seats[seat].tried_fears.contains(id))
            .collect();
        let draw_pool = if pool.is_empty() { &self.fear_bowl } else { &pool };
        let idx = self.rng.random_range(0..draw_pool.len());
        let owner_seat = draw_pool[idx];
        let drew_own = owner_seat == seat;
        self.events.push(GameEvent::FearDrawn { seat, drew_own, owner_seat });

        if drew_own {
            let out = GameOutcome::PlayerWon {
                seat: seat as u8,
                remaining_secs: self.remaining_secs,
            };
            self.outcome = Some(out);
            self.pending = None;
            self.events.push(GameEvent::GameEnded(out));
        } else {
            self.seats[seat].tried_fears.push(owner_seat);
            // Bounce back to own Gravestone (keeping all 6 keys!)
            let grav = self.board.gravestone(self.seats[seat].realm);
            let from = self.seats[seat].tile;
            self.seats[seat].tile = grav;
            self.seats[seat].at_gate_ready = false;
            self.events.push(GameEvent::Moved { seat, from, to: grav });
            self.advance_turn();
        }
    }

    fn start_move_choice(&mut self, seat: usize, roll: u8) {
        let from = self.seats[seat].tile;
        let can_gate = self.seats[seat].can_enter_gate();
        let options = self.board.reachable(from, roll, can_gate);
        if options.len() == 1 {
            self.complete_move(seat, options[0]);
        } else {
            self.pending = Some(PendingDecision::ChooseMove { seat, roll, options });
        }
    }

    fn complete_move(&mut self, seat: usize, dest: TileId) {
        let from = self.seats[seat].tile;
        self.seats[seat].tile = dest;
        self.events.push(GameEvent::Moved { seat, from, to: dest });

        self.check_co_occupancy(seat, dest);

        let tile = self.board.tile(dest).clone();
        match tile.kind {
            TileKind::Blank => self.advance_turn(),
            TileKind::GateThreshold => {
                self.seats[seat].at_gate_ready = true;
                self.advance_turn();
            }
            TileKind::Key => {
                if let Some(realm) = tile.realm {
                    self.grant_key_from_supply(seat, realm);
                }
                self.advance_turn();
            }
            TileKind::BlackKey => {
                if self.black_key_on_board {
                    self.black_key_on_board = false;
                    self.seats[seat].has_black_key = true;
                    self.events.push(GameEvent::BlackKeyTaken { seat });
                }
                self.advance_turn();
            }
            TileKind::BlackHole => {
                if !self.consume_immunity(seat) {
                    self.banish_seat(seat, None);
                }
                self.advance_turn();
            }
            TileKind::Gravestone => {
                if let Some(realm) = tile.realm {
                    if realm == self.seats[seat].realm {
                        // Own gravestone: roll 1 die; roll own number -> gain 1 key of own realm
                        let r = self.roll_d6();
                        self.events.push(GameEvent::DiceRolled { seat, dice: vec![r], total: r });
                        if r == self.seats[seat].number {
                            self.grant_key_from_supply(seat, realm);
                        }
                    } else if let Some(owner) = self.seats.iter().find(|s| s.realm == realm).map(|s| s.seat) {
                        // Check secret Gravestone Time-Card Steal trap!
                        let visitor_realm = self.seats[seat].realm;
                        if let Some(pos) = self.seats[owner].gravestone_steal_for(visitor_realm) {
                            let card_idx = self.seats[owner].kept_fate.remove(pos);
                            self.fate_deck.push(card_idx);
                            let stolen = std::mem::take(&mut self.seats[seat].time_hand);
                            self.seats[owner].time_hand.extend(stolen);
                        }
                        // Roll 1 die; roll owner's number -> steal 1 blind key from owner
                        let r = self.roll_d6();
                        self.events.push(GameEvent::DiceRolled { seat, dice: vec![r], total: r });
                        if r == self.seats[owner].number {
                            self.steal_blind_key(seat, owner);
                        }
                    }
                }
                self.advance_turn();
            }
            TileKind::Fly => {
                if !self.seats[seat].no_fly && !self.seats[seat].plague {
                    let targets: Vec<TileId> = self
                        .board
                        .fly_tiles()
                        .into_iter()
                        .filter(|&id| id != dest)
                        .collect();
                    if !targets.is_empty() {
                        self.pending = Some(PendingDecision::ChooseFlyTarget { seat, targets });
                        return;
                    }
                }
                self.advance_turn();
            }
            TileKind::Duel => {
                if self.seats[seat].has_any_stealable() {
                    let targets: Vec<usize> = self
                        .seats
                        .iter()
                        .filter(|s| s.seat != seat && !s.in_black_hole && s.has_any_stealable())
                        .map(|s| s.seat)
                        .collect();
                    if !targets.is_empty() {
                        self.pending = Some(PendingDecision::ChooseDuelTarget { seat, targets });
                        return;
                    }
                }
                self.advance_turn();
            }
            TileKind::Time => {
                self.draw_time_card(seat);
                self.advance_turn();
            }
            TileKind::Fate => {
                self.draw_and_resolve_fate(seat);
            }
        }
    }

    fn check_co_occupancy(&mut self, mover: usize, dest: TileId) {
        let others: Vec<usize> = self
            .seats
            .iter()
            .filter(|s| s.seat != mover && s.tile == dest && !s.in_black_hole)
            .map(|s| s.seat)
            .collect();
        if let Some(&other) = others.first() {
            if self.seats[mover].has_black_key {
                self.seats[mover].has_black_key = false;
                self.seats[other].has_black_key = true;
                self.events.push(GameEvent::BlackKeyPassed { from: mover, to: other });
            }
            if self.seats[mover].plague {
                self.seats[mover].plague = false;
                self.seats[other].plague = true;
                self.events.push(GameEvent::PlaguePassed { from: mover, to: other });
            }
        }
    }

    fn draw_time_card(&mut self, seat: usize) {
        if self.time_deck.is_empty() {
            self.time_deck = (0..DECK.time_cards.len()).collect();
            self.time_deck.shuffle(&mut self.rng);
        }
        let card_idx = self.time_deck.remove(0);
        let card = &DECK.time_cards[card_idx];
        let expired = card.trigger.is_expired(self.remaining_secs, self.config.total_secs);
        self.events.push(GameEvent::TimeDrawn {
            seat,
            card_id: card.id.clone(),
            expired,
        });
        if expired {
            self.time_deck.push(card_idx);
        } else {
            self.seats[seat].time_hand.push(card_idx);
        }
    }

    fn draw_and_resolve_fate(&mut self, seat: usize) {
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
            FateEffect::ReturnOnePlayerKey => {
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
            FateEffect::PassBlackKeyInner => {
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
            FateEffect::AllToDuel => {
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
            FateEffect::BanishAny => {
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
            FateEffect::DiceTrial { variant } => {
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

    fn resolve_duel(&mut self, attacker: usize, defender: usize) {
        let (mut ra, mut rd) = (self.roll_d6(), self.roll_d6());
        for _ in 0..6 {
            if ra != rd {
                break;
            }
            ra = self.roll_d6();
            rd = self.roll_d6();
        }
        let winner = if ra >= rd { attacker } else { defender };
        let loser = if winner == attacker { defender } else { attacker };
        self.seats[winner].duels_won += 1;
        self.last_duel_winner = Some(winner);
        self.events.push(GameEvent::DuelResolved {
            attacker,
            defender,
            roll_a: ra,
            roll_d: rd,
            winner,
        });
        self.steal_blind_key(winner, loser);
    }

    fn steal_blind_key(&mut self, thief: usize, victim: usize) {
        if thief == victim {
            return;
        }
        // Check secret Character Counter-Steal Fate card first!
        let thief_realm = self.seats[thief].realm;
        if let Some(pos) = self.seats[victim].counter_steal_for(thief_realm) {
            let card_idx = self.seats[victim].kept_fate.remove(pos);
            self.fate_deck.push(card_idx);
            self.events.push(GameEvent::CounterStealTriggered {
                defender: victim,
                attacker: thief,
            });
            // Reversed! Victim steals a blind key from the thief instead!
            self.transfer_random_key(victim, thief);
            return;
        }
        if self.consume_immunity(victim) {
            return;
        }
        self.transfer_random_key(thief, victim);
        if self.seats[victim].bounty {
            self.seats[thief].bonus_turns = self.seats[thief].bonus_turns.saturating_add(1);
        }
    }

    fn transfer_random_key(&mut self, winner: usize, loser: usize) {
        let mut pool: Vec<Option<Realm>> = Vec::new();
        for r in 0..6 {
            for _ in 0..self.seats[loser].keys[r] {
                pool.push(Some(Realm::from_index(r).unwrap()));
            }
        }
        if self.seats[loser].has_black_key {
            pool.push(None); // None represents the cursed Black Key!
        }
        if pool.is_empty() {
            return;
        }
        let pick = pool[self.rng.random_range(0..pool.len())];
        match pick {
            Some(realm) => {
                self.seats[loser].keys[realm.index()] -= 1;
                self.seats[winner].keys[realm.index()] += 1;
                self.events.push(GameEvent::KeyStolen {
                    winner,
                    loser,
                    realm: Some(realm),
                    was_black_key: false,
                });
            }
            None => {
                self.seats[loser].has_black_key = false;
                self.seats[winner].has_black_key = true;
                self.events.push(GameEvent::KeyStolen {
                    winner,
                    loser,
                    realm: None,
                    was_black_key: true,
                });
            }
        }
    }

    fn grant_key_from_supply(&mut self, seat: usize, realm: Realm) -> bool {
        if let Some(until) = self.block_key_gain_until {
            if self.remaining_secs >= until {
                return false;
            }
        }
        let idx = realm.index();
        if self.key_supply[idx] == 0 {
            return false;
        }
        self.key_supply[idx] -= 1;
        self.seats[seat].keys[idx] += 1;
        self.events.push(GameEvent::KeyGained { seat, realm });
        true
    }

    fn pick_key_to_remove(&self, seat: usize) -> Option<Realm> {
        // Prefer returning a duplicate key first; otherwise return any held key.
        (0..6)
            .find(|&r| self.seats[seat].keys[r] > 1)
            .or_else(|| (0..6).find(|&r| self.seats[seat].keys[r] > 0))
            .and_then(Realm::from_index)
    }

    fn return_one_key_from(&mut self, seat: usize) -> Option<Realm> {
        let realm = self.pick_key_to_remove(seat)?;
        self.seats[seat].keys[realm.index()] -= 1;
        self.key_supply[realm.index()] += 1;
        self.events.push(GameEvent::KeyReturned { seat, realm });
        Some(realm)
    }

    fn banish_seat(&mut self, seat: usize, attacker: Option<usize>) {
        let bh = self.board.nearest_black_hole(self.seats[seat].tile);
        self.seats[seat].tile = bh;
        self.seats[seat].in_black_hole = true;
        self.seats[seat].at_gate_ready = false;
        self.seats[seat].black_hole_trips += 1;
        self.events.push(GameEvent::Banished { seat, to: bh });
        if let Some(att) = attacker {
            if att != seat && self.seats[seat].bounty {
                self.seats[att].bonus_turns = self.seats[att].bonus_turns.saturating_add(1);
            }
        }
    }

    fn consume_immunity(&mut self, seat: usize) -> bool {
        if let Some(pos) = self.seats[seat].has_immunity_fate() {
            let card_idx = self.seats[seat].kept_fate.remove(pos);
            self.recycle_kept_fate(seat, card_idx);
            true
        } else {
            false
        }
    }

    fn recycle_kept_fate(&mut self, seat: usize, card_idx: usize) {
        let n = self.seats.len();
        let pass_after = match &DECK.fate_cards[card_idx].effect {
            FateEffect::EscapeBlackHole { pass_after } | FateEffect::Immunity { pass_after } => {
                pass_after.as_str()
            }
            _ => "discard",
        };
        match pass_after {
            "left" => self.seats[(seat + 1) % n].kept_fate.push(card_idx),
            "right" => self.seats[(seat + n - 1) % n].kept_fate.push(card_idx),
            _ => self.fate_deck.push(card_idx),
        }
    }

    fn key_leader_seat(&self) -> Option<usize> {
        self.seats
            .iter()
            .filter(|s| s.total_keys() > 0)
            .max_by_key(|s| (s.distinct_key_colors(), s.total_keys()))
            .map(|s| s.seat)
    }

    fn best_opponent_for(&self, seat: usize) -> Option<usize> {
        self.seats
            .iter()
            .filter(|s| s.seat != seat)
            .max_by_key(|s| (s.distinct_key_colors(), s.total_keys(), !s.in_black_hole))
            .map(|s| s.seat)
    }

    fn advance_turn(&mut self) {
        if self.is_over() {
            return;
        }
        self.turn_number += 1;
        if self.seats[self.active_seat].bonus_turns > 0 {
            self.seats[self.active_seat].bonus_turns -= 1;
        } else {
            self.active_seat = (self.active_seat + 1) % self.seats.len();
        }
        self.open_turn_for_active();
    }

    fn roll_d6(&mut self) -> u8 {
        self.rng.random_range(1..=6)
    }

    /// Expose helper for bots/views to check the Black Key stone id.
    pub fn black_key_tile() -> TileId {
        BLACK_KEY_TILE
    }
}

#[cfg(test)]
#[path = "rules_tests.rs"]
mod tests;
