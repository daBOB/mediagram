use rand::rngs::StdRng;
use rand::SeedableRng;

use super::battle::losses;
use super::cards::{Card, Design};
use super::table::{Occupy, Table};
use super::table_tests::{give, table};
use super::Illegal;

/// Seat 0 holds the west (lands 0–2), seat 1 the east (3–5), 3 armies each, all armies placed.
pub(super) fn at_war() -> Table {
    let mut t = table(3);
    give(&mut t, 0, &[0, 1, 2], 3);
    give(&mut t, 1, &[3, 4, 5], 3);
    t.reserve = vec![0; 3];
    t.placed = true;
    t
}

fn rng() -> StdRng {
    StdRng::seed_from_u64(11)
}

#[test]
fn highest_first_and_ties_go_to_the_defender() {
    assert_eq!(losses(&[6, 3, 2], &[5, 3]), (1, 1));
    assert_eq!(losses(&[5], &[5]), (1, 0));
    assert_eq!(losses(&[1, 6, 4], &[2, 3]), (0, 2));
    assert_eq!(losses(&[2, 1, 1], &[6, 5]), (2, 0));
    assert_eq!(losses(&[6], &[5, 1]), (0, 1));
    assert_eq!(losses(&[4, 4, 4], &[4]), (1, 0));
}

#[test]
fn dice_allowed_by_the_armies_there() {
    let mut t = at_war();
    let attack: Vec<u8> = [1, 2, 3, 4, 9].iter().map(|&n| { t.armies[2] = n; t.attack_dice(2) }).collect();
    assert_eq!(attack, vec![0, 1, 2, 3, 3]);
    let defend: Vec<u8> = [1, 2, 7].iter().map(|&n| { t.armies[3] = n; t.defend_dice(3) }).collect();
    assert_eq!(defend, vec![1, 2, 2]);
    t.armies[2] = 3;
    assert_eq!(t.attack(0, 2, 3, 3, &mut rng()), Err(Illegal::TooMany));
    t.armies[3] = 1;
    assert_eq!(t.attack_with(0, 2, 3, &[6], &[1, 1]), Err(Illegal::TooMany), "two defence dice on one army");
    t.armies[2] = 1;
    assert_eq!(t.attack(0, 2, 3, 1, &mut rng()), Err(Illegal::TooFew));
}

#[test]
fn attack_needs_a_link_and_an_enemy() {
    let mut t = at_war();
    assert_eq!(t.attack(0, 0, 3, 1, &mut rng()), Err(Illegal::NotLinked));
    assert_eq!(t.attack(0, 3, 2, 1, &mut rng()), Err(Illegal::NotYours));
    assert_eq!(t.attack(0, 0, 1, 1, &mut rng()), Err(Illegal::OwnLand));
    assert_eq!(t.attack(0, 9, 3, 1, &mut rng()), Err(Illegal::NoSuchLand));
}

#[test]
fn new_armies_are_placed_before_the_first_attack() {
    let mut t = at_war();
    t.reserve[0] = 2;
    assert_eq!(t.attack(0, 2, 3, 1, &mut rng()), Err(Illegal::NotNow));
}

#[test]
fn the_last_army_falls_and_the_attacker_moves_in() {
    let mut t = at_war();
    t.armies[2] = 4;
    t.armies[3] = 1;
    let b = t.attack_with(0, 2, 3, &[6, 5, 4], &[1]).unwrap();
    assert_eq!((b.lost, b.captured, b.eliminated), ((0, 1), true, None));
    assert_eq!(t.owner[3], Some(0));
    assert_eq!(t.occupying, Some(Occupy { from: 2, to: 3, min: 3 }));
    assert!(t.captured);
    assert_eq!(t.attack(0, 1, 2, 1, &mut rng()), Err(Illegal::MustOccupy));
    assert_eq!(t.occupy(2), Err(Illegal::TooFew));
    assert_eq!(t.occupy(4), Err(Illegal::TooMany));
    assert_eq!(t.occupy(3), Ok(()));
    assert_eq!((t.armies[2], t.armies[3], t.occupying), (1, 3, None));
    assert_eq!(t.occupy(1), Err(Illegal::NotNow));
}

#[test]
fn a_battle_that_takes_nothing_only_costs_armies() {
    let mut t = at_war();
    let b = t.attack_with(0, 2, 3, &[2, 2], &[5, 1]).unwrap();
    assert_eq!((b.lost, b.captured), ((1, 1), false));
    assert_eq!((t.armies[2], t.armies[3], t.owner[3], t.occupying), (2, 2, Some(1), None));
}

#[test]
fn taking_the_last_land_wins_the_cards() {
    let mut t = at_war();
    give(&mut t, 0, &[4, 5], 3);
    t.armies[2] = 4;
    t.armies[3] = 1;
    t.hands[0] = vec![Card::Land { land: 2, design: Design::Cannon }, Card::Land { land: 4, design: Design::Soldier }];
    t.hands[1] = vec![Card::Wild, Card::Wild, Card::Land { land: 0, design: Design::Soldier }, Card::Land { land: 1, design: Design::Rider }];
    let b = t.attack_with(0, 2, 3, &[6], &[1]).unwrap();
    assert_eq!(b.eliminated, Some(1));
    assert_eq!((t.hands[0].len(), t.hands[1].len()), (6, 0));
    assert!(t.trading_down && t.must_trade(0));
    t.occupy(1).unwrap();
    t.trade(0, [2, 3, 0]).unwrap();
    assert!(!t.must_trade(0) && !t.trading_down);
    assert_eq!(t.trade(0, [0, 1, 2]), Err(Illegal::NotNow));

    let mut t = at_war();
    give(&mut t, 0, &[4, 5], 3);
    t.armies[3] = 1;
    t.hands[0] = vec![Card::Wild];
    t.hands[1] = vec![Card::Land { land: 0, design: Design::Soldier }; 3];
    t.attack_with(0, 2, 3, &[6], &[1]).unwrap();
    assert_eq!(t.hands[0].len(), 4);
    assert!(!t.trading_down && !t.must_trade(0));
    assert_eq!(t.trade(0, [1, 2, 3]), Err(Illegal::NotNow));
}
