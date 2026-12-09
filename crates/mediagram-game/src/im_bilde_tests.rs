use std::collections::{HashMap, HashSet};
use std::path::Path;

use rand::SeedableRng;
use rand::rngs::StdRng;

use super::*;

#[test]
fn every_picture_file_is_in_the_app() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("client/public/fragen");
    assert!(SHOTS.len() >= 400, "{} pictures", SHOTS.len());
    for shot in SHOTS.iter() {
        assert!(dir.join(&shot.image).is_file(), "{} is missing", shot.image);
    }
}

#[test]
fn at_least_twenty_categories_hold_five_pictures() {
    let mut per: HashMap<&str, usize> = HashMap::new();
    for shot in SHOTS.iter() {
        *per.entry(shot.category.as_str()).or_default() += 1;
    }
    assert!(per.values().filter(|&&n| n >= 5).count() >= 20, "{per:?}");
}

#[test]
fn a_game_shows_five_pictures_of_one_category() {
    let (mut rng, mut used) = (StdRng::seed_from_u64(3), HashSet::new());
    let shown = pictures(5, &mut rng, &mut used);
    assert_eq!(shown.len(), 5);
    let categories: HashSet<_> = shown.iter().map(|p| p.category.clone()).collect();
    assert_eq!(categories.len(), 1);
    assert!(shown.iter().all(|p| p.image.starts_with("/fragen/oq-")));
    assert!(used.len() >= 5 && used.iter().all(|k| k.starts_with("bild:")), "marked as asked tonight");
}
