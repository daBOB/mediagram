use rand::rngs::StdRng;
use rand::SeedableRng;

use super::battle_tests::at_war;
use super::cards::Card;
use super::table_tests::give;
use super::Illegal;

fn rng() -> StdRng {
    StdRng::seed_from_u64(5)
}

#[test]
fn fortify_moves_once_between_two_linked_lands_of_your_own() {
    let mut t = at_war();
    t.armies[0] = 4;
    assert_eq!(t.fortify(0, 0, 1, 4), Err(Illegal::TooMany));
    assert_eq!(t.fortify(0, 0, 3, 1), Err(Illegal::NotLinked));
    assert_eq!(t.fortify(0, 2, 3, 1), Err(Illegal::NotYours));
    assert_eq!(t.fortify(0, 0, 1, 3), Ok(()));
    assert_eq!((t.armies[0], t.armies[1]), (1, 6));
    assert_eq!(t.fortify(0, 1, 2, 1), Err(Illegal::NotNow), "one move a turn");
    assert_eq!(t.attack(0, 2, 3, 1, &mut rng()), Err(Illegal::NotNow), "fortifying ends the attacks");
}

#[test]
fn a_captured_land_is_occupied_before_anything_else() {
    let mut t = at_war();
    t.armies[3] = 1;
    t.attack_with(0, 2, 3, &[6], &[1]).unwrap();
    assert_eq!(t.fortify(0, 0, 1, 1), Err(Illegal::MustOccupy));
    assert_eq!(t.end_turn(0, &mut rng()), Err(Illegal::MustOccupy));
}

#[test]
fn one_card_for_a_turn_with_a_capture() {
    let mut t = at_war();
    t.armies[2] = 9;
    t.armies[3] = 1;
    t.armies[4] = 1;
    t.attack_with(0, 2, 3, &[6], &[1]).unwrap();
    t.occupy(5).unwrap();
    t.attack_with(0, 3, 4, &[6], &[1]).unwrap();
    t.occupy(1).unwrap();
    assert!(t.end_turn(0, &mut rng()).unwrap().is_some());
    assert_eq!(t.hands[0].len(), 1);
    t.begin_turn(1);
    t.reserve[1] = 0;
    assert_eq!(t.end_turn(1, &mut rng()), Ok(None), "no capture, no card");
}

#[test]
fn a_turn_ends_only_with_every_army_placed_and_every_forced_set_traded() {
    let mut t = at_war();
    t.reserve[0] = 2;
    assert_eq!(t.end_turn(0, &mut rng()), Err(Illegal::NotNow), "armies left to place");
    t.reserve[0] = 0;
    t.placed = false;
    t.hands[0] = vec![Card::Wild; 5];
    assert_eq!(t.end_turn(0, &mut rng()), Err(Illegal::MustTrade), "5 cards at the start of the turn");
}

#[test]
fn cards_won_from_a_beaten_player_are_traded_before_fortifying_or_ending() {
    let mut t = at_war();
    give(&mut t, 0, &[4, 5], 3);
    t.armies[3] = 1;
    t.hands[1] = vec![Card::Wild; 6];
    t.attack_with(0, 2, 3, &[6], &[1]).unwrap();
    t.occupy(1).unwrap();
    assert_eq!(t.fortify(0, 0, 1, 1), Err(Illegal::MustTrade));
    assert_eq!(t.end_turn(0, &mut rng()), Err(Illegal::MustTrade));
}

#[test]
fn a_new_turn_finishes_a_forgotten_occupation() {
    let mut t = at_war();
    t.armies[2] = 5;
    t.armies[3] = 1;
    t.attack_with(0, 2, 3, &[6, 5], &[1]).unwrap();
    t.begin_turn(1);
    assert_eq!((t.armies[2], t.armies[3], t.occupying), (3, 2, None), "the least allowed moves in");
}

#[test]
fn a_sixth_card_at_the_end_waits_for_the_next_turn() {
    let mut t = at_war();
    t.hands[0] = vec![Card::Wild; 5];
    t.armies[3] = 1;
    t.attack_with(0, 2, 3, &[6], &[1]).unwrap();
    t.occupy(1).unwrap();
    t.end_turn(0, &mut rng()).unwrap();
    assert_eq!(t.hands[0].len(), 6);
    assert!(!t.trading_down && !t.must_trade(0));
    t.begin_turn(0);
    assert!(t.must_trade(0));
}

#[test]
fn turn_order_skips_who_is_out() {
    let mut t = at_war();
    give(&mut t, 2, &[5], 1);
    assert_eq!(t.next_seat(0), 1);
    give(&mut t, 0, &[3, 4], 1);
    assert!(!t.alive(1));
    assert_eq!((t.next_seat(0), t.next_seat(2)), (2, 0));
}

#[test]
fn the_last_one_standing_wins() {
    let mut t = at_war();
    assert_eq!(t.winner(), None);
    give(&mut t, 0, &[3, 4, 5], 1);
    assert_eq!(t.winner(), Some(0));
}
