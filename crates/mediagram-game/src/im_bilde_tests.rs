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
fn a_game_mixes_its_pictures_from_the_whole_pack() {
    for seed in 0..20 {
        let (mut rng, mut used) = (StdRng::seed_from_u64(seed), HashSet::new());
        let shown = pictures(8, &mut rng, &mut used);
        assert_eq!(shown.len(), 8);
        let categories: HashSet<_> = shown.iter().map(|p| p.category.clone()).collect();
        assert_eq!(categories.len(), 8, "seed {seed}: every picture from another category");
        assert!(shown.iter().all(|p| p.image.starts_with("/fragen/oq-") && !p.ask.is_empty()));
        assert!(used.len() == 8 && used.iter().all(|k| k.starts_with("bild:")), "marked as asked tonight");
    }
}

#[test]
fn no_picture_comes_twice_until_the_pack_has_run_out_and_then_it_starts_over() {
    let (mut rng, mut used) = (StdRng::seed_from_u64(1), HashSet::new());
    used.insert("spruch:Irren".to_string());
    let mut seen = HashSet::new();
    for _ in 0..SHOTS.len() / 8 {
        for picture in pictures(8, &mut rng, &mut used) {
            assert!(seen.insert(picture.image.clone()), "{} twice", picture.image);
        }
    }
    // fewer than a game's worth are left: the pictures start over, the other games' history stays
    assert_eq!(pictures(8, &mut rng, &mut used).len(), 8);
    assert!(used.contains("spruch:Irren"));
    assert_eq!(used.iter().filter(|k| k.starts_with("bild:")).count(), 8);
}
