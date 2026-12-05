use super::shape::{region_links, shape, RegionShape, TARGET, TARGET_LINKS};
use super::world::{small_world, World};

/// The original's graph lives in the plan's research folder, which a build outside this repo may not have.
#[test]
fn a_reference_graph_has_the_target_shape() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../plans/261124-1540-feldzug/research/reference-graph.json");
    let Ok(text) = std::fs::read_to_string(path) else { return };
    let w = World::from_json(&text).expect("the reference graph is a valid map");
    assert_eq!((w.lands.len(), w.links.len()), (42, 83));
    assert_eq!(shape(&w), TARGET.to_vec());
    assert_eq!(region_links(&w), TARGET_LINKS.to_vec());
}

#[test]
fn the_small_world_has_this_shape() {
    let w = small_world();
    let ost = RegionShape { lands: 3, bonus: 3, inside: 3, gates: 1, out: 1 };
    let west = RegionShape { lands: 3, bonus: 2, inside: 3, gates: 1, out: 1 };
    assert_eq!(shape(&w), vec![ost, west]);
    assert_eq!(region_links(&w), vec![(0, 1, 1)]);
}

#[test]
fn the_target_adds_up() {
    let lands: u32 = TARGET.iter().map(|r| u32::from(r.lands)).sum();
    let inside: u32 = TARGET.iter().map(|r| u32::from(r.inside)).sum();
    let ends: u32 = TARGET.iter().map(|r| u32::from(r.out)).sum();
    let between: u32 = TARGET_LINKS.iter().map(|&(_, _, n)| u32::from(n)).sum();
    assert_eq!((lands, inside, ends, between), (42, 69, 28, 14));
}
