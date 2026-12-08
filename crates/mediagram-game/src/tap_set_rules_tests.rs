use rand::SeedableRng;
use rand::rngs::StdRng;

use super::*;

/// Names N0..N7: N0, N1, N2 belong left, the other five right.
pub(crate) fn topics() -> Body {
    let names = (0..8).map(|i| (format!("N{i}"), u8::from(i > 2))).collect();
    Body::Topics { topics: ["Links".into(), "Rechts".into()], names }
}

/// Items I0..I4 in the right order, with the notes 1900..1904.
pub(crate) fn order() -> Body {
    Body::Order { items: (0..5).map(|i| (format!("I{i}"), format!("190{i}"))).collect() }
}

#[test]
fn the_longest_run_counts_items_in_order_compared_with_each_other() {
    let runs = [&[1, 2, 3, 4, 0][..], &[0, 1, 2, 3, 4], &[4, 3, 2, 1, 0], &[2, 0, 1], &[3], &[]].map(longest_run);
    assert_eq!(runs, [4, 5, 1, 2, 1, 0]);
}

#[test]
fn an_order_pays_200_per_item_of_its_longest_run() {
    // right order I0 I1 I2 I3 I4, tapped I1 I2 I3 I4 I0
    let sheet = Sheet { order: vec![1, 2, 3, 4, 0], taps: vec![0, 1, 2, 3, 4] };
    assert_eq!((right(&order(), &sheet), points(&order(), 4)), (4, 800));
}

#[test]
fn a_name_pays_125_under_its_topic_and_nothing_unplaced() {
    // shown N6, N0, N3 first: placed right, right, wrong; five names never placed
    let sheet = Sheet { order: vec![6, 0, 3, 1, 2, 4, 5, 7], taps: vec![1, 0, 0] };
    assert_eq!((right(&topics(), &sheet), points(&topics(), 2)), (2, 250));
}

#[test]
fn every_deal_shows_all_entries_differs_between_players_and_never_lies_solved() {
    let mut rng = StdRng::seed_from_u64(7);
    for body in [topics(), order()] {
        let deals: Vec<Vec<u8>> = (0..300).map(|_| deal(&body, &mut rng).order).collect();
        assert!(deals.iter().any(|d| *d != deals[0]));
        for mut d in deals {
            assert!(!matches!(body, Body::Order { .. }) || d != [0, 1, 2, 3, 4]);
            d.sort_unstable();
            assert_eq!(d, (0..body.len() as u8).collect::<Vec<_>>());
        }
    }
}

#[test]
fn only_the_next_step_with_a_free_pick_is_accepted() {
    let t = Sheet { order: (0..8).collect(), taps: vec![0] };
    let on = |step, pick| accepts(&topics(), &t, step, pick);
    assert_eq!([on(1, 1), on(0, 1), on(2, 0), on(1, 2)], [true, false, false, false]);
    let o = Sheet { order: vec![1, 2, 3, 4, 0], taps: vec![3] };
    let on = |step, pick| accepts(&order(), &o, step, pick);
    assert_eq!([on(1, 0), on(1, 3), on(1, 5)], [true, false, false]);
    let full = Sheet { order: vec![1, 2, 3, 4, 0], taps: vec![0, 1, 2, 3, 4] };
    assert!(!accepts(&order(), &full, 5, 0));
}
