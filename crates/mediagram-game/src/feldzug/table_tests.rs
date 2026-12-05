use rand::rngs::StdRng;
use rand::SeedableRng;

use super::numbers::Rules;
use super::table::{land_income, Table};
use super::world::small_world;
use super::Illegal;

pub(super) fn table(players: usize) -> Table {
    Table::new(small_world(), players, Rules::default(), &mut StdRng::seed_from_u64(7))
}

/// Seat `seat` holds `lands` with `armies` each; every other land stays as it is.
pub(super) fn give(t: &mut Table, seat: u8, lands: &[u8], armies: u16) {
    for &l in lands {
        t.owner[usize::from(l)] = Some(seat);
        t.armies[usize::from(l)] = armies;
    }
}

#[test]
fn starting_armies_by_player_count() {
    for (players, armies) in [(3, 35), (4, 30), (5, 25), (6, 20)] {
        let t = table(players);
        assert_eq!(t.reserve, vec![armies; players], "{players} players");
        assert_eq!(t.neutral, None);
        assert!(t.owner.iter().all(Option::is_none));
        assert_eq!(t.deck.len(), 8);
    }
}

#[test]
fn claiming_takes_one_army_and_an_empty_land() {
    let mut t = table(3);
    assert_eq!(t.claim(0, 2), Ok(()));
    assert_eq!((t.owner[2], t.armies[2], t.reserve[0]), (Some(0), 1, 34));
    assert_eq!(t.claim(1, 2), Err(Illegal::Taken));
    assert_eq!(t.claim(0, 9), Err(Illegal::NoSuchLand));
    assert!(!t.all_claimed());
    for (seat, land) in [(1, 0), (2, 1), (0, 3), (1, 4), (2, 5)] {
        t.claim(seat, land).unwrap();
    }
    assert!(t.all_claimed());
}

#[test]
fn placing_needs_your_own_land_and_enough_armies() {
    let mut t = table(3);
    t.claim(0, 2).unwrap();
    assert_eq!(t.place(1, 2, 1), Err(Illegal::NotYours));
    assert_eq!(t.place(0, 9, 1), Err(Illegal::NoSuchLand));
    assert_eq!(t.place(0, 2, 35), Err(Illegal::TooFew));
    assert_eq!(t.place(0, 2, 4), Ok(()));
    assert_eq!((t.armies[2], t.reserve[0]), (5, 30));
}

#[test]
fn a_third_of_the_lands_but_never_under_three() {
    let rules = Rules::default();
    let got: Vec<u16> = [1, 8, 9, 11, 12, 14, 17, 42].iter().map(|&n| land_income(&rules, n)).collect();
    assert_eq!(got, vec![3, 3, 3, 3, 4, 4, 5, 14]);
}

#[test]
fn a_whole_region_pays_its_value() {
    let mut t = table(3);
    give(&mut t, 0, &[0, 1, 2, 3], 1);
    give(&mut t, 1, &[4, 5], 1);
    assert!(t.holds(0, 0) && !t.holds(0, 1));
    assert_eq!(t.income(0), 5);
    give(&mut t, 1, &[2], 1);
    assert_eq!(t.income(0), 3);
    t.reserve[0] = 0;
    t.begin_turn(0);
    assert_eq!(t.reserve[0], 3);
}
