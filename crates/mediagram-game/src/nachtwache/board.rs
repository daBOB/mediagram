//! Nachtwache's 86-stone circular 6-realm board as a typed graph:
//! - Outer ring (0..49): 6 realms × 8 stones + 1 neutral Black Key stone at index 40 (9:00).
//!   Clockwise movement only, with 6 inward exits onto the inner spokes.
//! - Inner spokes (49..67): 6 bridges × 3 stones, strictly one-way inward.
//! - Inner ring (67..85): 18 stones (6 spoke junctions + 12 intermediates), bidirectional.
//! - Gate threshold (85): the single stone before Die Pforte at 12:00 (exact roll not required).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Playable tile id (`0..86`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[ts(export, rename = "NachtwacheTileId")]
pub struct TileId(pub u8);

/// The 6 colored realms in clockwise order starting at 12 o'clock.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, rename = "NachtwacheRealm")]
pub enum Realm {
    /// 12:00 · Violet — Spukkind Lotta (Spuknacht) / Die Puppenmutter (Blutnacht)
    Purple = 0,
    /// 02:00 · Amber — Aschenhexe Maren / Die Verbrannte
    Orange = 1,
    /// 04:00 · Cold Slate — Der Nebelwolf / Der Knochenhäuter
    Blue = 2,
    /// 06:00 · Ochre — Gruftkönig Ramseth / Der Eingemauerte
    Yellow = 3,
    /// 08:00 · Crimson — Gräfin Vespera / Die Blutbraut
    Red = 4,
    /// 10:00 · Emerald — Moorwächter Jakob / Das Leichengeflecht
    Green = 5,
}

impl Realm {
    pub const ALL: [Realm; 6] = [
        Realm::Purple,
        Realm::Orange,
        Realm::Blue,
        Realm::Yellow,
        Realm::Red,
        Realm::Green,
    ];

    pub const fn index(self) -> usize {
        self as usize
    }

    pub const fn from_index(i: usize) -> Option<Realm> {
        match i {
            0 => Some(Realm::Purple),
            1 => Some(Realm::Orange),
            2 => Some(Realm::Blue),
            3 => Some(Realm::Yellow),
            4 => Some(Realm::Red),
            5 => Some(Realm::Green),
            _ => None,
        }
    }
}

/// Which structural zone of the board a stone belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, rename = "NachtwacheZone")]
pub enum Zone {
    OuterRing,
    Spoke(u8),
    InnerRing,
    GateThreshold,
}

/// What happens when a player lands on a stone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, rename = "NachtwacheTileKind")]
pub enum TileKind {
    Blank,
    Gravestone,
    Key,
    Time,
    Fate,
    Duel,
    Fly,
    BlackHole,
    BlackKey,
    GateThreshold,
}

/// One stepping stone on the board, with normalized 2D coordinates (`[-1.0, 1.0]`)
/// so the Rust rules, Blender builder, and Three.js / HTML preview share one layout.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "NachtwacheTile")]
pub struct Tile {
    pub id: TileId,
    pub zone: Zone,
    pub realm: Option<Realm>,
    pub kind: TileKind,
    /// Normalized X (`+1.0` = 3 o'clock / right).
    pub x: f32,
    /// Normalized Y (`-1.0` = 12 o'clock / top, matching canvas & XZ top-down).
    pub y: f32,
    /// Next tile clockwise (outer ring or inner ring).
    pub next_cw: Option<TileId>,
    /// Next tile counter-clockwise (inner ring only; outer ring is strictly clockwise).
    pub next_ccw: Option<TileId>,
    /// Optional one-way inward exit (outer boundary -> spoke, spoke -> inner ring, or inner -> gate).
    pub inward: Option<TileId>,
}

pub const OUTER_LEN: usize = 49;
pub const SPOKE_COUNT: usize = 6;
pub const SPOKE_STEPS: usize = 3;
pub const INNER_LEN: usize = 18;
pub const SPOKE_START: usize = OUTER_LEN; // 49
pub const INNER_START: usize = SPOKE_START + SPOKE_COUNT * SPOKE_STEPS; // 67
pub const GATE_THRESHOLD_ID: TileId = TileId((INNER_START + INNER_LEN) as u8); // 85
pub const TOTAL_TILES: usize = INNER_START + INNER_LEN + 1; // 86

/// The single neutral Black Key stone sits on the 9:00 Red/Green horizontal border.
pub const BLACK_KEY_TILE: TileId = TileId(40);

/// Outer-ring tile index from which each spoke (`0..6`) branches inward:
/// spoke 0 (11:00, Green->Purple), 1 (01:00, Purple->Orange), 2 (03:00, Orange->Blue),
/// 3 (05:00, Blue->Yellow), 4 (07:00, Yellow->Red), 5 (09:00, Red->Green = Black Key stone).
pub const SPOKE_ENTRIES: [u8; 6] = [48, 7, 15, 23, 31, 40];

/// The two inner-ring stones flanking 12 o'clock that step onto the Gate Threshold.
pub const GATE_APPROACH_TILES: [TileId; 2] = [TileId(68), TileId(69)];

/// The full Nachtwache board graph.
#[derive(Debug, Clone)]
pub struct Board {
    pub tiles: Vec<Tile>,
}

impl Board {
    pub fn tile(&self, id: TileId) -> &Tile {
        &self.tiles[id.0 as usize]
    }

    /// Gravestone starting tile for `realm`.
    pub fn gravestone(&self, realm: Realm) -> TileId {
        self.tiles
            .iter()
            .find(|t| t.realm == Some(realm) && t.kind == TileKind::Gravestone)
            .expect("every realm has one gravestone")
            .id
    }

    /// Every Fly stone on the board (6 total, 1 per realm).
    pub fn fly_tiles(&self) -> Vec<TileId> {
        self.tiles
            .iter()
            .filter(|t| t.kind == TileKind::Fly)
            .map(|t| t.id)
            .collect()
    }

    /// Both Black Hole stones on the outer ring.
    pub fn black_holes(&self) -> Vec<TileId> {
        self.tiles
            .iter()
            .filter(|t| t.kind == TileKind::BlackHole)
            .map(|t| t.id)
            .collect()
    }
}

#[cfg(test)]
#[path = "board_tests.rs"]
mod tests;
