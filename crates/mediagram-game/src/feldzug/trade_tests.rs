use rand::rngs::StdRng;
use rand::SeedableRng;

use super::cards::{Card, Design};
use super::table_tests::{give, table};
use super::Illegal;

fn card(land: u8, design: Design) -> Card {
    Card::Land { land, design }
}

#[test]
fn a_set_pays_by_how_many_were_traded_before() {
    let mut t = table(3);
    give(&mut t, 1, &[3, 4, 5], 1);
    t.hands[0] = vec![card(3, Design::Soldier), card(4, Design::Soldier), card(5, Design::Soldier)];
    t.sets_traded = 2;
    t.reserve[0] = 0;
    let traded = t.trade(0, [0, 1, 2]).unwrap();
    assert_eq!((traded.armies, traded.bonus_land), (8, None));
    assert_eq!((t.reserve[0], t.sets_traded, t.traded.len()), (8, 3, 3));
    assert!(t.hands[0].is_empty());
}

#[test]
fn not_a_set_is_refused() {
    let mut t = table(3);
    t.hands[0] = vec![card(3, Design::Soldier), card(4, Design::Soldier), card(5, Design::Rider)];
    assert_eq!(t.trade(0, [0, 1, 2]), Err(Illegal::NotASet));
    assert_eq!(t.trade(0, [0, 0, 1]), Err(Illegal::NotASet), "one card picked twice");
    assert_eq!(t.trade(0, [0, 1, 7]), Err(Illegal::NotASet), "a card the hand does not hold");
    assert_eq!((t.hands[0].len(), t.sets_traded), (3, 0));
}

#[test]
fn a_card_of_your_own_land_adds_two_there_once_a_turn() {
    let mut t = table(3);
    give(&mut t, 0, &[0, 1, 2], 1);
    give(&mut t, 1, &[3, 4, 5], 1);
    t.hands[0] = vec![card(1, Design::Soldier), card(3, Design::Soldier), card(4, Design::Soldier)];
    assert_eq!(t.trade(0, [0, 1, 2]).unwrap().bonus_land, Some(1));
    assert_eq!(t.armies[1], 3);
    t.hands[0] = vec![card(2, Design::Rider), card(5, Design::Rider), Card::Wild];
    assert_eq!(t.trade(0, [0, 1, 2]).unwrap().bonus_land, None);
    assert_eq!(t.armies[2], 1);
}

#[test]
fn two_matching_cards_pay_the_first_picked() {
    let mut t = table(3);
    give(&mut t, 0, &[0, 1, 2], 1);
    t.hands[0] = vec![card(2, Design::Soldier), card(1, Design::Soldier), card(0, Design::Soldier)];
    assert_eq!(t.trade(0, [1, 0, 2]).unwrap().bonus_land, Some(1));
    assert_eq!((t.armies[0], t.armies[1], t.armies[2]), (1, 3, 1));
}

#[test]
fn five_cards_must_trade() {
    let mut t = table(3);
    give(&mut t, 0, &[0], 1);
    t.reserve[0] = 3;
    t.hands[0] = vec![Card::Wild; 4];
    assert!(!t.must_trade(0));
    t.hands[0].push(card(3, Design::Cannon));
    assert!(t.must_trade(0));
    assert_eq!(t.place(0, 0, 1), Err(Illegal::MustTrade));
}

#[test]
fn an_empty_deck_is_refilled_from_the_traded_sets() {
    let mut t = table(3);
    let mut rng = StdRng::seed_from_u64(3);
    t.deck.clear();
    t.traded = vec![card(0, Design::Soldier), card(1, Design::Rider), Card::Wild];
    assert!(t.draw(&mut rng).is_some());
    assert_eq!((t.traded.len(), t.deck.len()), (0, 2));
    t.deck.clear();
    assert_eq!(t.draw(&mut rng), None);
}
