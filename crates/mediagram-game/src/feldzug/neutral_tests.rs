use super::table_tests::{give, table};
use super::Illegal;

#[test]
fn two_players_get_a_neutral_third_army() {
    let t = table(2);
    assert_eq!(t.neutral, Some(2));
    assert_eq!(t.reserve, vec![38; 3]);
    for seat in 0..3 {
        assert_eq!(t.lands_of(seat), 2, "seat {seat}");
    }
    assert!(t.all_claimed());
    assert!(t.armies.iter().all(|&a| a == 1));
    assert!(t.hands.iter().all(Vec::is_empty));
    assert_eq!(t.deck.len(), 8, "the wild cards stay in the deck");
}

#[test]
fn a_setup_turn_adds_one_to_a_neutral_land() {
    let mut t = table(2);
    let neutral_land = t.owner.iter().position(|&o| o == Some(2)).unwrap() as u8;
    let own_land = t.owner.iter().position(|&o| o == Some(0)).unwrap() as u8;
    assert_eq!(t.place_neutral(0, neutral_land), Ok(()));
    assert_eq!((t.armies[usize::from(neutral_land)], t.reserve[2]), (2, 37));
    assert_eq!(t.place_neutral(0, own_land), Err(Illegal::NotYours));
    assert_eq!(t.place_neutral(2, neutral_land), Err(Illegal::NotYours), "the neutral army places nothing itself");
}

#[test]
fn the_neutral_army_only_defends() {
    let mut t = table(2);
    give(&mut t, 0, &[0, 1, 2], 3);
    give(&mut t, 2, &[3], 3);
    give(&mut t, 1, &[4, 5], 3);
    t.reserve = vec![0; 3];
    t.placed = true;
    let b = t.attack_with(0, 2, 3, &[6, 5], &[1, 1]).unwrap();
    assert_eq!(b.lost, (0, 2));
    assert_eq!((t.next_seat(0), t.next_seat(1)), (1, 0));
}

#[test]
fn beating_the_opponent_wins_with_neutral_lands_left() {
    let mut t = table(2);
    give(&mut t, 0, &[0, 1, 2, 4, 5], 1);
    give(&mut t, 2, &[3], 1);
    assert_eq!(t.winner(), Some(0));
}
