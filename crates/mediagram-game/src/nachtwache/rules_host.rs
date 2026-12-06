//! Host interruptions: what each scheduled beat of Der Nachtwächter does to the table.

use super::board::{Realm, Zone};
use super::host_director::{HostBeat, HostDirector, HostEvent, HostEventKind};
use super::rules::{GameEvent, GameState, PendingDecision, TargetReason};

impl GameState {
    pub(super) fn trigger_host_beat(&mut self, beat: &'static HostBeat) {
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
                    && !self.consume_immunity(target) {
                        affected.push(target as u8);
                        self.banish_seat(target, None);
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
                if recipients.is_empty()
                    && let Some(owner) = self.seats.iter().find(|s| s.realm == realm).map(|s| s.seat) {
                        recipients.push(owner);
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
                    if let Some(r_idx) = (0..6).find(|&r| self.seats[u_seat].keys[r] == 0 && self.key_supply[r] > 0)
                        && self.grant_key_from_supply(u_seat, Realm::from_index(r_idx).unwrap()) {
                            affected.push(u_seat as u8);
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
                if let Some(leader) = self.key_leader_seat()
                    && !self.consume_immunity(leader) && self.return_one_key_from(leader).is_some() {
                        affected.push(leader as u8);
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
}
