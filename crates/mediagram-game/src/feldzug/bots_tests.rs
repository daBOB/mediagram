use super::battle_tests::at_war;
use super::bots::{Bot, Style};
use super::numbers::Rules;
use super::play::play;
use super::world::small_world;

#[test]
fn a_bot_only_makes_legal_moves() {
    // `play` unwraps every move a bot returns, so an illegal one panics
    for seed in 0..200 {
        let players = 2 + (seed % 5) as usize;
        play(seed, players, small_world(), Rules::default());
    }
}

#[test]
fn the_house_never_attacks() {
    let mut t = at_war();
    t.armies[2] = 20;
    t.armies[3] = 1;
    assert!(Bot { style: Style::Bold, house: false }.attack(&t, 0).is_some());
    assert_eq!(Bot { style: Style::Bold, house: true }.attack(&t, 0), None);
}

#[test]
fn a_bot_goes_for_the_last_land_of_a_region() {
    use super::table_tests::give;
    let mut t = at_war();
    give(&mut t, 0, &[0], 8);
    give(&mut t, 0, &[1], 1);
    give(&mut t, 1, &[2], 2);
    give(&mut t, 1, &[3, 5], 1);
    give(&mut t, 0, &[4], 20);
    // land 2 completes the west for seat 0; lands 3 and 5 are far weaker but take no region
    let (from, to, dice) = Bot { style: Style::Balanced, house: false }.attack(&t, 0).unwrap();
    assert_eq!((from, to, dice), (0, 2, 3));
}
