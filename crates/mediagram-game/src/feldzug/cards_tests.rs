use super::cards::{deck, is_set, set_value, Card, Design};
use super::numbers::Rules;
use super::world::small_world;

fn land(design: Design) -> Card {
    Card::Land { land: 0, design }
}

#[test]
fn the_deck_is_one_card_a_land_and_two_wilds() {
    let cards = deck(&small_world());
    assert_eq!(cards.len(), 8);
    let of = |d: Design| cards.iter().filter(|c| matches!(c, Card::Land { design, .. } if *design == d)).count();
    assert_eq!((of(Design::Soldier), of(Design::Rider), of(Design::Cannon)), (2, 2, 2));
    assert_eq!(cards.iter().filter(|c| matches!(c, Card::Wild)).count(), 2);
    let lands: Vec<u8> = cards.iter().filter_map(|c| match c { Card::Land { land, .. } => Some(*land), Card::Wild => None }).collect();
    assert_eq!(lands, vec![0, 1, 2, 3, 4, 5]);
}

#[test]
fn sets_as_the_rulebook_draws_them() {
    use Design::{Cannon as C, Rider as R, Soldier as S};
    let set = |a: Option<Design>, b: Option<Design>, c: Option<Design>| {
        is_set([a, b, c].map(|d| d.map_or(Card::Wild, land)))
    };
    assert!(set(Some(S), Some(S), Some(S)));
    assert!(set(Some(S), Some(R), Some(C)));
    assert!(set(Some(S), Some(S), None));
    assert!(set(Some(S), Some(R), None));
    assert!(set(None, None, Some(S)));
    assert!(!set(Some(S), Some(S), Some(R)));
    assert!(!set(Some(R), Some(R), Some(C)));
}

#[test]
fn set_values_rise_as_printed() {
    let rules = Rules::default();
    let values: Vec<u16> = (0..9).map(|n| set_value(&rules, n)).collect();
    assert_eq!(values, vec![4, 6, 8, 10, 12, 15, 20, 25, 30]);
}
