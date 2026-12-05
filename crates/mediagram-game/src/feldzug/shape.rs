//! A map's structure as numbers, and the original board's: per region its size, value, links inside, the
//! territories that have a way out and the links out; and how many links join each pair of regions. Our map
//! keeps the original's structure with its own shapes and names (user, 2026-11-25).

use super::world::World;

/// One region's structure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegionShape {
    /// Its territories.
    pub lands: u8,
    /// What holding it pays (R11).
    pub bonus: u8,
    /// Links between two of its own territories.
    pub inside: u8,
    /// Its territories with a link out of it: the ways in.
    pub gates: u8,
    /// Links from it to other regions.
    pub out: u8,
}

const fn region(lands: u8, bonus: u8, inside: u8, gates: u8, out: u8) -> RegionShape {
    RegionShape { lands, bonus, inside, gates, out }
}

/// The original board's regions in [`shape`]'s order (research file, "Structure of the original's board").
pub const TARGET: [RegionShape; 6] =
    [region(12, 7, 22, 5, 8), region(9, 5, 16, 3, 3), region(7, 5, 12, 4, 8), region(6, 3, 9, 3, 6), region(4, 2, 5, 2, 2), region(4, 2, 5, 1, 1)];

/// The original's links between regions: (position in [`TARGET`], position in [`TARGET`], links).
pub const TARGET_LINKS: [(u8, u8, u8); 8] = [(0, 1, 1), (0, 2, 4), (0, 3, 2), (0, 5, 1), (1, 2, 1), (1, 4, 1), (2, 3, 3), (3, 4, 1)];

fn by_region(world: &World) -> Vec<RegionShape> {
    let of = |l: u8| world.lands[usize::from(l)].region;
    (0..world.regions.len() as u8)
        .map(|r| {
            let lands = world.lands_in(r).count() as u8;
            let inside = world.links.iter().filter(|&&(a, b)| of(a) == r && of(b) == r).count() as u8;
            let outward: Vec<u8> = world.links.iter().filter_map(|&(a, b)| match (of(a) == r, of(b) == r) {
                (true, false) => Some(a),
                (false, true) => Some(b),
                _ => None,
            }).collect();
            let mut gates = outward.clone();
            gates.sort_unstable();
            gates.dedup();
            region(lands, world.regions[usize::from(r)].bonus, inside, gates.len() as u8, outward.len() as u8)
        })
        .collect()
}

/// Region indices in the order [`TARGET`] uses: most territories first, then most links out, then highest bonus.
fn order(shapes: &[RegionShape]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..shapes.len()).collect();
    order.sort_by_key(|&r| std::cmp::Reverse((shapes[r].lands, shapes[r].out, shapes[r].bonus)));
    order
}

/// The map's region indices in the order of [`TARGET`], so two maps' regions can be compared one by one.
pub fn region_order(world: &World) -> Vec<usize> {
    order(&by_region(world))
}

/// The map's regions as numbers, in the order of [`TARGET`].
pub fn shape(world: &World) -> Vec<RegionShape> {
    let shapes = by_region(world);
    order(&shapes).into_iter().map(|r| shapes[r]).collect()
}

/// Links between each pair of regions that touch, by their positions in [`shape`]: (first, second, links), first < second.
pub fn region_links(world: &World) -> Vec<(u8, u8, u8)> {
    let order = order(&by_region(world));
    let mut rank = vec![0u8; order.len()];
    for (position, &r) in order.iter().enumerate() {
        rank[r] = position as u8;
    }
    let mut counts = std::collections::BTreeMap::new();
    for &(a, b) in &world.links {
        let (ra, rb) = (rank[usize::from(world.lands[usize::from(a)].region)], rank[usize::from(world.lands[usize::from(b)].region)]);
        if ra != rb {
            *counts.entry((ra.min(rb), ra.max(rb))).or_insert(0u8) += 1;
        }
    }
    counts.into_iter().map(|((a, b), n)| (a, b, n)).collect()
}
