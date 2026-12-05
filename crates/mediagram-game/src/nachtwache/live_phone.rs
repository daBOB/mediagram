//! The private phone screen: own key rack, card hands and prompt, plus the labels it prints for
//! clock windows and stones.

use super::board::{TileId, TileKind, Zone};
use super::cards::{Edition, TimeTrigger, DECK};
use super::live::NachtwacheGame;
use super::rules::GameState;
use crate::game::{name, unasked, ViewCtx};
use crate::protocol::{NachtwachePhone, NachtwachePhoneCard, NachtwacheStage, PhoneScreen, PlayerId};

fn fmt_mmss(secs: u32) -> String {
    format!("{:02}:{:02}", secs / 60, secs % 60)
}

fn format_time_trigger(trigger: TimeTrigger, total_secs: u32) -> String {
    match trigger {
        TimeTrigger::Anytime => "Jederzeit".into(),
        TimeTrigger::AtPct { pct } => {
            let target = (total_secs * u32::from(pct)) / 100;
            format!("Bei {}", fmt_mmss(target))
        }
        TimeTrigger::WindowPct { high, low } => {
            let hi = (total_secs * u32::from(high)) / 100;
            let lo = (total_secs * u32::from(low)) / 100;
            format!("{} – {}", fmt_mmss(hi), fmt_mmss(lo))
        }
    }
}

pub(super) fn tile_label(state: &GameState, id: TileId, edition: Edition) -> String {
    let t = state.board.tile(id);
    if t.kind == TileKind::GateThreshold {
        return "Stein vor der Pforte".into();
    }
    let realm_str = t
        .realm
        .map(|r| DECK.realms[r.index()].skin(edition).realm_name.as_str())
        .unwrap_or("");
    let kind_str = match t.kind {
        TileKind::Blank => match t.zone {
            Zone::Spoke(_) => "Brücke nach innen",
            Zone::InnerRing => "Innerer Ring",
            _ => "Leerer Stein",
        },
        TileKind::Gravestone => "Grabstein",
        TileKind::Key => "Schlüsselstein",
        TileKind::Time => "Zeitkarte",
        TileKind::Fate => "Schicksal",
        TileKind::Duel => "Duell",
        TileKind::Fly => "Fliegen",
        TileKind::BlackHole => "Schwarzes Loch",
        TileKind::BlackKey => "Schwarzer Schlüssel",
        TileKind::GateThreshold => "Pforte",
    };
    if realm_str.is_empty() {
        kind_str.into()
    } else {
        format!("{kind_str} ({realm_str})")
    }
}

impl NachtwacheGame {
    pub(super) fn phone_view(&self, view: &ViewCtx, player: PlayerId) -> PhoneScreen {
        let Some(seat_idx) = self.seat_of(player) else {
            return unasked();
        };
        let s = &self.state.seats[seat_idx];
        let ed = self.state.config.edition;
        let skin = DECK.realms[s.realm.index()].skin(ed);
        let (prompt, options, obedience) = self.build_options_for(seat_idx, view.players);
        let (opens_at, closes_at) = if self.choosing_edition {
            self.edition_ask
                .filter(|a| a.who() == player)
                .map(|a| (a.opened_at(), a.closes_at()))
                .unwrap_or((view.now, None))
        } else if obedience {
            (self.obedience_opened_at, self.obedience_closes_at)
        } else if !options.is_empty() {
            self.ask
                .map(|a| (a.opened_at(), a.closes_at()))
                .unwrap_or((view.now, None))
        } else {
            (view.now, None)
        };

        let rem = self.state.remaining_secs;
        let tot = self.state.config.total_secs;
        let time_cards = s
            .time_hand
            .iter()
            .map(|&idx| {
                let c = &DECK.time_cards[idx];
                let cs = c.skin(ed);
                NachtwachePhoneCard {
                    id: c.id.clone(),
                    title: cs.title.clone(),
                    text: cs.text.clone(),
                    time_label: format_time_trigger(c.trigger, tot),
                    active_now: c.trigger.is_active_now(rem, tot),
                    social: c.social,
                }
            })
            .collect();

        let fate_cards = s
            .kept_fate
            .iter()
            .map(|&idx| {
                let c = &DECK.fate_cards[idx];
                let cs = c.skin(ed);
                NachtwachePhoneCard {
                    id: c.id.clone(),
                    title: cs.title.clone(),
                    text: cs.text.clone(),
                    time_label: if c.secret { "Geheim".into() } else { "Behalten".into() },
                    active_now: false,
                    social: c.social,
                }
            })
            .collect();

        let stage = if self.state.is_over() {
            NachtwacheStage::Final
        } else if self.choosing_edition {
            NachtwacheStage::ChooseEdition
        } else if self.active_host_event.is_some() {
            NachtwacheStage::HostInterrupt
        } else {
            NachtwacheStage::Playing
        };

        PhoneScreen::Nachtwache {
            phone: Box::new(NachtwachePhone {
                edition: ed,
                stage,
                total_secs: tot,
                remaining_secs: rem,
                host_phase: self.state.host.current_phase,
                my_realm: s.realm,
                my_character: skin.character_name.clone(),
                my_realm_name: skin.realm_name.clone(),
                my_number: s.number,
                is_chosen_one: self.state.chosen_one == seat_idx,
                is_my_turn: self.state.active_seat == seat_idx,
                active_name: name(view.players, self.player_of(self.state.active_seat)).into(),
                keys: s.keys,
                has_black_key: s.has_black_key,
                rack_exposed: s.rack_exposed,
                in_black_hole: s.in_black_hole,
                plague: s.plague,
                no_fly: s.no_fly,
                at_gate_ready: s.at_gate_ready,
                time_cards,
                fate_cards,
                prompt,
                options,
                opens_at,
                closes_at,
                obedience,
            }),
        }
    }
}
