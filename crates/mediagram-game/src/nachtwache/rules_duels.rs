//! Duels and blind key steals, including the secret counter-steal trap that reverses them.

use rand::Rng;

use super::board::Realm;
use super::rules::{GameEvent, GameState};

impl GameState {
    pub(super) fn resolve_duel(&mut self, attacker: usize, defender: usize) {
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

    pub(super) fn steal_blind_key(&mut self, thief: usize, victim: usize) {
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
        for (r, &count) in self.seats[loser].keys.iter().enumerate().take(6) {
            for _ in 0..count {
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
}
