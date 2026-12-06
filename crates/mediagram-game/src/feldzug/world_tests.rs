use rand::rngs::StdRng;
use rand::SeedableRng;

use super::cards::{deck, Card, Design};
use super::numbers::Rules;
use super::shape::{region_links, shape, TARGET, TARGET_LINKS};
use super::table::Table;
use super::world::{small_world, world, Region, Territory, World};

#[test]
fn our_map_has_the_originals_shape() {
    let w = world();
    assert_eq!((w.lands.len(), w.links.len()), (42, 83));
    assert_eq!(shape(w), TARGET.to_vec());
    assert_eq!(region_links(w), TARGET_LINKS.to_vec());
}

/// Every territory links to the same territories as its counterpart on the original's board (user, 2026-11-28).
/// The counterparts' codes live only in the map tool's source; the original's graph in the plan's research folder.
#[test]
fn our_map_links_like_the_original_territory_to_territory() {
    let root = env!("CARGO_MANIFEST_DIR");
    let parse = |text: String| serde_json::from_str::<serde_json::Value>(&text).expect("valid JSON");
    // only a build without the plans folder skips the comparison; the map's own source must always be there
    let Ok(original) = std::fs::read_to_string(format!("{root}/../../plans/261124-1540-feldzug/research/reference-graph.json")) else {
        return;
    };
    let original = parse(original);
    let source = parse(std::fs::read_to_string(format!("{root}/tools/feldzug-map/world-source.json")).expect("the map's source"));
    let names = |v: &serde_json::Value, key: &str| -> Vec<String> {
        v["lands"].as_array().unwrap().iter().map(|l| l[key].as_str().unwrap_or_default().to_string()).collect()
    };
    let code = names(&source, "ref");
    let theirs = names(&original, "name");
    let pairs = |links: Vec<(u8, u8)>, label: &[String]| -> std::collections::BTreeSet<(String, String)> {
        links.into_iter().map(|(a, b)| {
            let (x, y) = (label[usize::from(a)].clone(), label[usize::from(b)].clone());
            if x < y { (x, y) } else { (y, x) }
        }).collect()
    };
    let original_links: Vec<(u8, u8)> = serde_json::from_value(original["links"].clone()).unwrap();
    assert_eq!(pairs(world().links.clone(), &code), pairs(original_links, &theirs));
}

#[test]
fn the_deck_has_14_of_each_figure() {
    let cards = deck(world());
    for d in [Design::Soldier, Design::Rider, Design::Cannon] {
        assert_eq!(cards.iter().filter(|c| matches!(c, Card::Land { design, .. } if *design == d)).count(), 14);
    }
}

#[test]
fn two_players_are_dealt_14_lands_each() {
    let t = Table::new(world().clone(), 2, Rules::default(), &mut StdRng::seed_from_u64(3));
    assert_eq!((t.lands_of(0), t.lands_of(1), t.lands_of(2)), (14, 14, 14));
}

fn regions() -> Vec<Region> {
    vec![Region { name: "West".into(), bonus: 2 }, Region { name: "Ost".into(), bonus: 3 }]
}

fn lands() -> Vec<Territory> {
    (0..6).map(|i| Territory { name: format!("Land {i}"), region: if i < 3 { 0 } else { 1 } }).collect()
}

const LINKS: [(u8, u8); 7] = [(0, 1), (0, 2), (1, 2), (2, 3), (3, 4), (3, 5), (4, 5)];

fn with_links(change: impl FnOnce(&mut Vec<(u8, u8)>)) -> Result<World, String> {
    let mut links = LINKS.to_vec();
    change(&mut links);
    World::new(regions(), lands(), links)
}

#[test]
fn neighbours_go_both_ways() {
    let w = small_world();
    assert_eq!(w.neighbours(2), &[0, 1, 3]);
    assert!(w.linked(3, 2));
    assert!(!w.linked(0, 3));
    assert_eq!(w.lands_in(1).collect::<Vec<_>>(), vec![3, 4, 5]);
}

#[test]
fn a_broken_map_is_refused() {
    assert!(with_links(|_| {}).is_ok());
    assert!(with_links(|l| l.push((2, 9))).is_err(), "a link to a land that does not exist");
    assert!(with_links(|l| l.push((2, 2))).is_err(), "a land linked to itself");
    assert!(with_links(|l| l.push((1, 0))).is_err(), "the same link twice");
    let mut far = lands();
    far[4].region = 5;
    assert!(World::new(regions(), far, LINKS.to_vec()).is_err(), "a land in a region that does not exist");
    let mut extra = lands();
    extra.push(Territory { name: "Einsam".into(), region: 1 });
    assert!(World::new(regions(), extra, LINKS.to_vec()).is_err(), "a land with no link");
    assert!(with_links(|l| l.retain(|&link| link != (2, 3))).is_err(), "two halves with no link between them");
    let mut empty = regions();
    empty.push(Region { name: "Leer".into(), bonus: 4 });
    assert!(World::new(empty, lands(), LINKS.to_vec()).is_err(), "a region no land lies in would pay everyone");
}

#[test]
fn reads_the_json_format() {
    let text = r#"{
        "regions": [{"name": "West", "bonus": 2}, {"name": "Ost", "bonus": 3}],
        "lands": [
            {"name": "A", "region": 0, "spot": [10, 20]}, {"name": "B", "region": 0}, {"name": "C", "region": 0},
            {"name": "D", "region": 1}, {"name": "E", "region": 1}, {"name": "F", "region": 1}
        ],
        "links": [[0, 1], [0, 2], [1, 2], [2, 3], [3, 4], [3, 5], [4, 5]]
    }"#;
    let w = World::from_json(text).expect("the small world as JSON");
    assert_eq!((w.lands.len(), w.links.len()), (6, 7));
    assert_eq!(w.regions[1].bonus, 3);
}
