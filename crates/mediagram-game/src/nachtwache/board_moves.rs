//! Movement on the board: legal destinations for a roll, stepping back along the outer ring,
//! and the nearest Black Hole.

use std::collections::{BTreeSet, VecDeque};

use super::board::{Board, TileId, Zone, GATE_THRESHOLD_ID, INNER_START, OUTER_LEN, SPOKE_COUNT, SPOKE_ENTRIES};

impl Board {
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
                    if dir != InnerDir::Ccw
                        && let Some(cw) = t.next_cw {
                            queue.push_back((cw, rem - 1, InnerDir::Cw));
                        }
                    if dir != InnerDir::Cw
                        && let Some(ccw) = t.next_ccw {
                            queue.push_back((ccw, rem - 1, InnerDir::Ccw));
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
