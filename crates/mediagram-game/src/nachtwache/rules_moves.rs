//! Moving a piece: choosing among the legal stones, what each kind of stone does on landing,
//! and passing the Black Key or the Plague to whoever already stands there.

use super::board::{TileId, TileKind};
use super::rules::{GameEvent, GameState, PendingDecision};

impl GameState {
    pub(super) fn start_move_choice(&mut self, seat: usize, roll: u8) {
        let from = self.seats[seat].tile;
        let can_gate = self.seats[seat].can_enter_gate();
        let options = self.board.reachable(from, roll, can_gate);
        if options.len() == 1 {
            self.complete_move(seat, options[0]);
        } else {
            self.pending = Some(PendingDecision::ChooseMove { seat, roll, options });
        }
    }

    pub(super) fn complete_move(&mut self, seat: usize, dest: TileId) {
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

    pub(super) fn check_co_occupancy(&mut self, mover: usize, dest: TileId) {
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
}
