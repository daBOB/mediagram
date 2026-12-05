//! Builds the 86-stone board: outer ring, six one-way spokes, inner ring and the Gate Threshold.

use super::board::{
    Board, Realm, Tile, TileId, TileKind, Zone, GATE_APPROACH_TILES, GATE_THRESHOLD_ID, INNER_LEN, INNER_START,
    OUTER_LEN, SPOKE_COUNT, SPOKE_ENTRIES, SPOKE_START, SPOKE_STEPS, TOTAL_TILES,
};
use super::board_layout::REALM_SEQUENCES;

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
            for (step, &radius) in spoke_radii.iter().enumerate().take(SPOKE_STEPS) {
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
                    x: radius * angle.cos(),
                    y: radius * angle.sin(),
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
}
