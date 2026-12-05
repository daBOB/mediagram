//! How a bot rates a stone: whether it is worth a 1-die roll, and the score that picks its move.

use super::board::{TileId, TileKind, Zone, GATE_THRESHOLD_ID};
use super::bots::BotStyle;
use super::rules::GameState;

pub(super) fn is_high_value_tile(state: &GameState, seat: usize, tid: TileId, style: BotStyle) -> bool {
    let s = &state.seats[seat];
    if tid == GATE_THRESHOLD_ID && s.can_enter_gate() {
        return true;
    }
    let tile = state.board.tile(tid);
    match tile.kind {
        TileKind::Key => tile
            .realm
            .is_some_and(|r| s.keys[r.index()] == 0 && state.key_supply[r.index()] > 0),
        TileKind::Fly if !s.no_fly && !s.plague && s.distinct_key_colors() < 6 => true,
        TileKind::Duel if style == BotStyle::Aggressive && s.has_any_stealable() => true,
        _ => false,
    }
}

pub(super) fn score_tile(state: &GameState, seat: usize, tid: TileId, style: BotStyle) -> i32 {
    let s = &state.seats[seat];
    let tile = state.board.tile(tid);

    // Highest priority: enter Gate Threshold when eligible!
    if tid == GATE_THRESHOLD_ID && s.can_enter_gate() {
        return 10_000;
    }

    // If eligible for the Gate, sprint straight inward toward Gate Threshold!
    if s.can_enter_gate() {
        let gate = state.board.tile(GATE_THRESHOLD_ID);
        let dist = ((tile.x - gate.x).powi(2) + (tile.y - gate.y).powi(2)).sqrt();
        let zone_bonus = match tile.zone {
            Zone::GateThreshold => 10_000,
            Zone::InnerRing => 2_500,
            Zone::Spoke(_) => 1_800,
            Zone::OuterRing => 0,
        };
        return zone_bonus - (dist * 500.0) as i32;
    }

    // Still collecting keys (or trying to shed Black Key): avoid entering inner spokes prematurely!
    let mut score: i32 = match tile.zone {
        Zone::OuterRing => 100,
        Zone::Spoke(_) => -900,
        Zone::InnerRing => -1_200,
        Zone::GateThreshold => -1_500,
    };

    // Passing off the Black Key or Plague onto another player is huge!
    let has_other_occupant = state
        .seats
        .iter()
        .any(|o| o.seat != seat && o.tile == tid && !o.in_black_hole);
    if has_other_occupant && s.has_black_key {
        score += 2_200;
    }
    if has_other_occupant && s.plague {
        score += 800;
    }

    match tile.kind {
        TileKind::Key => {
            if let Some(r) = tile.realm
                && state.key_supply[r.index()] > 0 {
                    score += if s.keys[r.index()] == 0 { 1_600 } else { 220 };
                }
        }
        TileKind::Fly if !s.no_fly && !s.plague => score += 950,
        TileKind::Time => score += match style {
            BotStyle::Cautious => 520,
            BotStyle::Balanced => 620,
            BotStyle::Aggressive => 550,
        },
        TileKind::Duel => {
            if s.has_black_key {
                score += 1_100; // Great way to offload the Black Key!
            } else if s.has_any_stealable() {
                score += match style {
                    BotStyle::Cautious => 120,
                    BotStyle::Balanced => 480,
                    BotStyle::Aggressive => 980,
                };
            }
        }
        TileKind::Fate => score += match style {
            BotStyle::Cautious => 80,
            BotStyle::Balanced => 260,
            BotStyle::Aggressive => 440,
        },
        TileKind::Gravestone => score += 280,
        TileKind::BlackHole => score -= 3_000,
        TileKind::BlackKey if state.black_key_on_board => score -= 2_500,
        _ => {}
    }

    score
}
