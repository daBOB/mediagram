use std::collections::HashSet;

use rand::SeedableRng;
use rand::rngs::StdRng;

use super::*;

#[test]
fn ids_are_unique_and_every_entry_has_a_picture_and_an_answer() {
    assert!(REBUSES.len() >= 300, "{} entries", REBUSES.len());
    let ids: HashSet<&str> = REBUSES.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids.len(), REBUSES.len(), "an id stands twice");
    for r in REBUSES.iter() {
        assert!(!r.answer.trim().is_empty() && r.image.ends_with(".webp"), "{}: no answer or no picture", r.id);
    }
}

#[test]
fn a_game_repeats_no_picture_tonight_until_the_pack_ran_out() {
    let (mut rng, mut used) = (StdRng::seed_from_u64(1), HashSet::new());
    let first: HashSet<String> = pictures(5, &mut rng, &mut used).into_iter().map(|p| p.image).collect();
    let second: HashSet<String> = pictures(5, &mut rng, &mut used).into_iter().map(|p| p.image).collect();
    assert_eq!((first.len(), second.len()), (5, 5));
    assert!(first.is_disjoint(&second));
    let picture = &pictures(1, &mut rng, &mut used)[0];
    assert_eq!((picture.ask.as_str(), picture.category.as_ref()), ("Welcher Begriff steckt im Bild?", None));
    assert!(picture.image.starts_with("/fragen/es-"));
    // Spent: the pack starts over, the other packs' history stays.
    used.insert("lw:x".into());
    used.extend(REBUSES.iter().map(|r| format!("eul:{}", r.id)));
    assert_eq!(pictures(5, &mut rng, &mut used).len(), 5);
    assert!(used.contains("lw:x"));
}
