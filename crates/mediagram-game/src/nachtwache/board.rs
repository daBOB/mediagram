//! Nachtwache's 86-stone circular 6-realm board as a typed graph:
//! - Outer ring (0..49): 6 realms × 8 stones + 1 neutral Black Key stone at index 40 (9:00).
//!   Clockwise movement only, with 6 inward exits onto the inner spokes.
//! - Inner spokes (49..67): 6 bridges × 3 stones, strictly one-way inward.
//! - Inner ring (67..85): 18 stones (6 spoke junctions + 12 intermediates), bidirectional.
//! - Gate threshold (85): the single stone before Die Pforte at 12:00 (exact roll not required).

use std::collections::{BTreeSet, VecDeque};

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

/// Exact clockwise outer-ring sequences transcribed from `PXL_20261122_211151879.jpg`.
const REALM_SEQUENCES: [(Realm, [TileKind; 8]); 6] = [
    (
        Realm::Purple,
        [
            TileKind::Fly,
            TileKind::Key,
            TileKind::Blank,
            TileKind::Time,
            TileKind::Gravestone,
            TileKind::Duel,
            TileKind::Blank,
            TileKind::Blank,
        ],
    ),
    (
        Realm::Orange,
        [
            TileKind::Fly,
            TileKind::Blank,
            TileKind::Fate,
            TileKind::Gravestone,
            TileKind::Duel,
            TileKind::Key,
            TileKind::Time,
            TileKind::Blank,
        ],
    ),
    (
        Realm::Blue,
        [
            TileKind::BlackHole,
            TileKind::Fly,
            TileKind::Blank,
            TileKind::Key,
            TileKind::Gravestone,
            TileKind::Time,
            TileKind::Duel,
            TileKind::Blank,
        ],
    ),
    (
        Realm::Yellow,
        [
            TileKind::Fly,
            TileKind::Fate,
            TileKind::Key,
            TileKind::Blank,
            TileKind::Gravestone,
            TileKind::Duel,
            TileKind::Time,
            TileKind::Blank,
        ],
    ),
    (
        Realm::Red,
        [
            TileKind::Fly,
            TileKind::Duel,
            TileKind::Blank,
            TileKind::Gravestone,
            TileKind::Key,
            TileKind::Time,
            TileKind::Blank,
            TileKind::BlackHole,
        ],
    ),
    (
        Realm::Green,
        [
            TileKind::Fate,
            TileKind::Key,
            TileKind::Fly,
            TileKind::Gravestone,
            TileKind::Time,
            TileKind::Blank,
            TileKind::Duel,
            TileKind::Blank,
        ],
    ),
];

/// The full Nachtwache board graph.
#[derive(Debug, Clone)]
pub struct Board {
    pub tiles: Vec<Tile>,
}

impl Board {
    /// Builds the verified 86-stone Nachtwache board.
    pub fn build() -> Self {
        let mut tiles = Vec::with_capacity(TOTAL_TILES);

        // 1. Outer Ring (0..49):
        // Sector start angles (radians, 0 = 3 o'clock, increasing clockwise):
        // Purple: -120°..-60°, Orange: -60°..0°, Blue: 0°..60°,
        // Yellow: 60°..120°, Red: 120°..180°, BlackKey at 180°, Green: 180°..240°
        let mut outer_specs: Vec<(Option<Realm>, TileKind, f32)> = Vec::with_capacity(OUTER_LEN);
        for (sector_idx, (realm, kinds)) in REALM_SEQUENCES.iter().enumerate() {
            // Insert the neutral Black Key stone at the 9:00 Red/Green boundary (index 40).
            if sector_idx == 5 {
                outer_specs.push((None, TileKind::BlackKey, 180.0_f32.to_radians()));
            }
            let start_deg = -120.0 + (sector_idx as f32) * 60.0;
            // Slightly inset the Red end and Green start to make clean room around the 180° Black Key stone.
            let (span_start, span_end) = match sector_idx {
                4 => (start_deg + 3.5, start_deg + 53.5),
                5 => (start_deg + 6.5, start_deg + 56.5),
                _ => (start_deg + 3.75, start_deg + 56.25),
            };
            for (slot, &kind) in kinds.iter().enumerate() {
                let t = slot as f32 / 7.0;
                let deg = span_start + t * (span_end - span_start);
                outer_specs.push((Some(*realm), kind, deg.to_radians()));
            }
        }
        debug_assert_eq!(outer_specs.len(), OUTER_LEN);

        let outer_r = 0.88_f32;
        for (i, &(realm, kind, angle)) in outer_specs.iter().enumerate() {
            let inward = SPOKE_ENTRIES
                .iter()
                .position(|&entry| entry as usize == i)
                .map(|spoke| TileId((SPOKE_START + spoke * SPOKE_STEPS) as u8));
            tiles.push(Tile {
                id: TileId(i as u8),
                zone: Zone::OuterRing,
                realm,
                kind,
                x: outer_r * angle.cos(),
                y: outer_r * angle.sin(),
                next_cw: Some(TileId(((i + 1) % OUTER_LEN) as u8)),
                next_ccw: None,
                inward,
            });
        }

        // 2. Six Inner Spokes (49..67): 3 one-way stepping stones each along -120°, -60°, 0°, 60°, 120°, 180°.
        let spoke_radii = [0.73_f32, 0.61_f32, 0.49_f32];
        for spoke in 0..SPOKE_COUNT {
            let angle = (-120.0 + (spoke as f32) * 60.0).to_radians();
            for step in 0..SPOKE_STEPS {
                let id = SPOKE_START + spoke * SPOKE_STEPS + step;
                let inward = if step + 1 < SPOKE_STEPS {
                    TileId((id + 1) as u8)
                } else {
                    TileId((INNER_START + spoke * 3) as u8)
                };
                tiles.push(Tile {
                    id: TileId(id as u8),
                    zone: Zone::Spoke(spoke as u8),
                    realm: None,
                    kind: TileKind::Blank,
                    x: spoke_radii[step] * angle.cos(),
                    y: spoke_radii[step] * angle.sin(),
                    next_cw: None,
                    next_ccw: None,
                    inward: Some(inward),
                });
            }
        }

        // 3. Inner Ring (67..85): 18 bidirectional stones at radius 0.36.
        // Junctions sit at indices 0, 3, 6, 9, 12, 15 (angles -120°, -60°, 0°, 60°, 120°, 180°).
        let inner_r = 0.36_f32;
        for i in 0..INNER_LEN {
            let id = TileId((INNER_START + i) as u8);
            let angle = (-120.0 + (i as f32) * (360.0 / INNER_LEN as f32)).to_radians();
            let next_cw = TileId((INNER_START + (i + 1) % INNER_LEN) as u8);
            let next_ccw = TileId((INNER_START + (i + INNER_LEN - 1) % INNER_LEN) as u8);
            let inward = if GATE_APPROACH_TILES.contains(&id) {
                Some(GATE_THRESHOLD_ID)
            } else {
                None
            };
            tiles.push(Tile {
                id,
                zone: Zone::InnerRing,
                realm: None,
                kind: TileKind::Blank,
                x: inner_r * angle.cos(),
                y: inner_r * angle.sin(),
                next_cw: Some(next_cw),
                next_ccw: Some(next_ccw),
                inward,
            });
        }

        // 4. Gate Threshold (85): golden stone at 12:00 (-90°), radius 0.24.
        let gate_angle = (-90.0_f32).to_radians();
        tiles.push(Tile {
            id: GATE_THRESHOLD_ID,
            zone: Zone::GateThreshold,
            realm: None,
            kind: TileKind::GateThreshold,
            x: 0.24 * gate_angle.cos(),
            y: 0.24 * gate_angle.sin(),
            next_cw: None,
            next_ccw: None,
            inward: None,
        });

        debug_assert_eq!(tiles.len(), TOTAL_TILES);
        Self { tiles }
    }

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

    /// Nearest Black Hole by Euclidean board distance (deterministic tie-break by TileId).
    pub fn nearest_black_hole(&self, from: TileId) -> TileId {
        let origin = self.tile(from);
        self.black_holes()
            .into_iter()
            .min_by(|&a, &b| {
                let ta = self.tile(a);
                let tb = self.tile(b);
                let da = (ta.x - origin.x).powi(2) + (ta.y - origin.y).powi(2);
                let db = (tb.x - origin.x).powi(2) + (tb.y - origin.y).powi(2);
                da.total_cmp(&db).then_with(|| a.cmp(&b))
            })
            .expect("board has two black holes")
    }

    /// Moves `steps` counter-clockwise along the outer ring (used by Fate card "Rückwärts!").
    /// If already on an inner zone, stays at the nearest outer boundary stone before stepping back.
    pub fn step_backwards_outer(&self, from: TileId, steps: usize) -> TileId {
        let start_outer = match self.tile(from).zone {
            Zone::OuterRing => from.0 as usize,
            Zone::Spoke(s) => SPOKE_ENTRIES[s as usize] as usize,
            Zone::InnerRing => {
                let spoke = ((from.0 as usize - INNER_START) / 3) % SPOKE_COUNT;
                SPOKE_ENTRIES[spoke] as usize
            }
            Zone::GateThreshold => 4, // Purple gravestone (12:00)
        };
        let back = (start_outer + OUTER_LEN - (steps % OUTER_LEN)) % OUTER_LEN;
        TileId(back as u8)
    }

    /// Computes all legal destination tiles reachable from `from` in `steps` (1..=12):
    /// - Outer Ring moves clockwise only, and may branch inward onto a Spoke.
    /// - Spokes move strictly inward (no reversing).
    /// - Inner Ring allows choosing clockwise OR counter-clockwise (no reversing mid-move).
    /// - Gate Threshold may be entered with **remaining steps to spare** (exact roll NOT required)
    ///   when `can_enter_gate` is true (player holds all 6 key colors and does NOT hold the Black Key).
    pub fn reachable(&self, from: TileId, steps: u8, can_enter_gate: bool) -> Vec<TileId> {
        if steps == 0 {
            return vec![from];
        }

        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
        enum InnerDir {
            Unset,
            Cw,
            Ccw,
        }

        let mut results = BTreeSet::new();
        let mut visited = BTreeSet::new();
        let mut queue = VecDeque::new();
        queue.push_back((from, steps, InnerDir::Unset));

        while let Some((curr, rem, dir)) = queue.pop_front() {
            if !visited.insert((curr, rem, dir)) {
                continue;
            }
            if rem == 0 {
                results.insert(curr);
                continue;
            }
            let t = self.tile(curr);
            match t.zone {
                Zone::OuterRing => {
                    if let Some(cw) = t.next_cw {
                        queue.push_back((cw, rem - 1, InnerDir::Unset));
                    }
                    if let Some(inward) = t.inward {
                        queue.push_back((inward, rem - 1, InnerDir::Unset));
                    }
                }
                Zone::Spoke(_) => {
                    if let Some(inward) = t.inward {
                        queue.push_back((inward, rem - 1, InnerDir::Unset));
                    }
                }
                Zone::InnerRing => {
                    if can_enter_gate && t.inward == Some(GATE_THRESHOLD_ID) {
                        // Exact roll is NOT required: landing on Gate Threshold stops the move immediately.
                        results.insert(GATE_THRESHOLD_ID);
                    }
                    if dir != InnerDir::Ccw {
                        if let Some(cw) = t.next_cw {
                            queue.push_back((cw, rem - 1, InnerDir::Cw));
                        }
                    }
                    if dir != InnerDir::Cw {
                        if let Some(ccw) = t.next_ccw {
                            queue.push_back((ccw, rem - 1, InnerDir::Ccw));
                        }
                    }
                }
                Zone::GateThreshold => {
                    // Already waiting at the Gate Threshold.
                    results.insert(GATE_THRESHOLD_ID);
                }
            }
        }

        results.into_iter().collect()
    }
}

#[cfg(test)]
#[path = "board_tests.rs"]
mod tests;
