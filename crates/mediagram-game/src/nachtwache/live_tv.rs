//! What the TV shows: the pieces on the 3D board, the clock, the Host portal, the latest banner
//! and the stones a player may move to.

use super::board::TileId;
use super::cards::DECK;
use super::live::NachtwacheGame;
use super::rules::PendingDecision;
use crate::protocol::{NachtwacheScene, NachtwacheStage, NachtwacheTvSeat, TvScene};

impl NachtwacheGame {
    pub(super) fn tv_view(&self) -> TvScene {
        let ed = self.state.config.edition;
        let stage = if self.state.is_over() {
            NachtwacheStage::Final
        } else if self.choosing_edition {
            NachtwacheStage::ChooseEdition
        } else if self.active_host_event.is_some() {
            NachtwacheStage::HostInterrupt
        } else {
            NachtwacheStage::Playing
        };

        let seats = self
            .state
            .seats
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let skin = DECK.realms[s.realm.index()].skin(ed);
                NachtwacheTvSeat {
                    player: self.player_of(i),
                    seat: i as u8,
                    realm: s.realm,
                    character: skin.character_name.clone(),
                    realm_name: skin.realm_name.clone(),
                    number: s.number,
                    tile: s.tile,
                    prev_tile: self.prev_tiles[i],
                    moved_at: self.moved_at[i],
                    in_black_hole: s.in_black_hole,
                    plague: s.plague,
                    bounty: s.bounty,
                    frozen: s.frozen_until_rem_secs.is_some(),
                    at_gate_ready: s.at_gate_ready,
                    exposed_keys: s.rack_exposed.then_some(s.keys),
                }
            })
            .collect();

        TvScene::Nachtwache {
            scene: NachtwacheScene {
                edition: ed,
                stage,
                total_secs: self.state.config.total_secs,
                remaining_secs: self.state.remaining_secs,
                host_phase: self.state.host.current_phase,
                chosen_one: self.player_of(self.state.chosen_one),
                active_player: self.player_of(self.state.active_seat),
                black_key_on_board: self.state.black_key_on_board,
                spotlight_realm: self.state.host.active_spotlight.map(|(r, _)| r),
                seats,
                dice: self.last_dice.clone(),
                host_event: self.active_host_event.as_ref().map(|(e, _)| e.clone()),
                banner: self.banner.as_ref().map(|(b, _)| b.clone()),
                highlight_tiles: self.highlight_tiles(),
                outcome: self.state.outcome,
            },
        }
    }

    fn highlight_tiles(&self) -> Vec<TileId> {
        match self.state.pending.as_ref() {
            Some(PendingDecision::ChooseMove { options, .. }) => options.clone(),
            Some(PendingDecision::ChooseFlyTarget { targets, .. }) => targets.clone(),
            _ => Vec::new(),
        }
    }
}
