//! Turns the rule engine's events into TV feedback: dice, piece hops, banners, the Host portal
//! and the final ranking.

use super::cards::DECK;
use super::live::NachtwacheGame;
use super::rules::{GameEvent, GameOutcome};
use crate::game::name;
use crate::protocol::{NachtwacheBanner, NachtwacheDiceRoll, ServerTime};
use crate::room_seats::Player;

const REALM_HEX: [&str; 6] = [
    "#8b5cf6", "#f97316", "#3b82f6", "#eab308", "#ef4444", "#22c55e",
];

impl NachtwacheGame {
    pub(super) fn ingest_events(&mut self, now: ServerTime, players: &[Player]) {
        let ed = self.state.config.edition;
        for ev in self.state.drain_events() {
            match ev {
                GameEvent::DiceRolled { seat, dice, total } => {
                    self.last_dice = Some(NachtwacheDiceRoll {
                        player: self.player_of(seat),
                        dice,
                        total,
                        rolled_at: now,
                    });
                }
                GameEvent::Moved { seat, from, .. } => {
                    self.prev_tiles[seat] = from;
                    self.moved_at[seat] = now;
                }
                GameEvent::KeyGained { seat, realm } => {
                    let pname = name(players, self.player_of(seat));
                    let rname = &DECK.realms[realm.index()].skin(ed).realm_name;
                    self.set_banner(
                        now,
                        "Schlüssel errungen!".into(),
                        format!("{pname} nimmt einen Schlüssel aus {rname}."),
                        REALM_HEX[realm.index()].into(),
                        None,
                    );
                }
                GameEvent::BlackKeyTaken { seat } => {
                    let pname = name(players, self.player_of(seat));
                    self.set_banner(
                        now,
                        "Der Schwarze Schlüssel!".into(),
                        format!("{pname} trägt den Fluch – ohne ihn loszuwerden, gibt es keinen Sieg!"),
                        "#dc2626".into(),
                        None,
                    );
                }
                GameEvent::BlackKeyPassed { from, to } => {
                    let a = name(players, self.player_of(from));
                    let b = name(players, self.player_of(to));
                    self.set_banner(
                        now,
                        "Fluch weitergegeben!".into(),
                        format!("{a} schiebt den Schwarzen Schlüssel an {b} ab!"),
                        "#dc2626".into(),
                        None,
                    );
                }
                GameEvent::DuelResolved { attacker, defender, roll_a, roll_d, winner } => {
                    let pa = name(players, self.player_of(attacker));
                    let pd = name(players, self.player_of(defender));
                    let pw = name(players, self.player_of(winner));
                    self.set_banner(
                        now,
                        "Duell!".into(),
                        format!("{pa} ({roll_a}) gegen {pd} ({roll_d}) – {pw} gewinnt und stiehlt einen Schlüssel!"),
                        "#f59e0b".into(),
                        None,
                    );
                }
                GameEvent::CounterStealTriggered { defender, attacker } => {
                    let pd = name(players, self.player_of(defender));
                    let pa = name(players, self.player_of(attacker));
                    self.set_banner(
                        now,
                        "Falle zugeschnappt!".into(),
                        format!("{pd} dreht den Spieß um und stiehlt stattdessen von {pa}!"),
                        "#a855f7".into(),
                        None,
                    );
                }
                GameEvent::Banished { seat, .. } => {
                    let pname = name(players, self.player_of(seat));
                    self.set_banner(
                        now,
                        "Schwarzes Loch!".into(),
                        format!("{pname} wurde ins Schwarze Loch verbannt!"),
                        "#7c3aed".into(),
                        None,
                    );
                }
                GameEvent::FateDrawn { seat, card_id } => {
                    let pname = name(players, self.player_of(seat));
                    if let Some(card) = DECK.fate_cards.iter().find(|c| c.id == card_id)
                        && !card.secret {
                            let skin = card.skin(ed);
                            self.set_banner(
                                now,
                                format!("Schicksal · {}", skin.title),
                                format!("{pname}: {}", skin.text),
                                "#ef4444".into(),
                                Some(card_id),
                            );
                        }
                }
                GameEvent::TimePlayed { seat, card_id } => {
                    let pname = name(players, self.player_of(seat));
                    if let Some(card) = DECK.time_cards.iter().find(|c| c.id == card_id) {
                        let skin = card.skin(ed);
                        self.set_banner(
                            now,
                            format!("Zeitkarte · {}", skin.title),
                            format!("{pname}: {}", skin.text),
                            "#eab308".into(),
                            Some(card_id),
                        );
                    }
                }
                GameEvent::HostAppeared(he) => {
                    let until = if he.requires_obedience {
                        now + self.cfg.obedience_ms
                    } else {
                        now + self.cfg.host_show_ms
                    };
                    self.active_host_event = Some((he, until));
                }
                GameEvent::FearDrawn { seat, drew_own, owner_seat } => {
                    let pname = name(players, self.player_of(seat));
                    let fear = &self.state.seats[owner_seat].fear_text;
                    if drew_own {
                        self.set_banner(
                            now,
                            "DIE PFORTE ÖFFNET SICH!".into(),
                            format!("{pname} zieht die eigene Angst („{fear}“) und besiegt den Nachtwächter!"),
                            "#22c55e".into(),
                            None,
                        );
                    } else {
                        self.set_banner(
                            now,
                            "Falsche Angst!".into(),
                            format!("{pname} zieht „{fear}“ – zurück zum Grabstein!"),
                            "#ef4444".into(),
                            None,
                        );
                    }
                }
                GameEvent::GameEnded(outcome) => {
                    if matches!(outcome, GameOutcome::HostWon) {
                        self.set_banner(
                            now,
                            "DIE ZEIT IST UM!".into(),
                            "00:00 – Der Nachtwächter verschlingt alle Seelen!".into(),
                            "#dc2626".into(),
                            None,
                        );
                    }
                    self.finalize_ranking(outcome);
                }
                _ => {}
            }
        }
    }

    fn set_banner(&mut self, now: ServerTime, title: String, text: String, accent: String, card_id: Option<String>) {
        self.banner = Some((
            NachtwacheBanner { title, text, accent, shown_at: now, card_id },
            now + self.cfg.banner_ms,
        ));
    }
}
