use super::*;
use rand::SeedableRng;

fn rng() -> StdRng {
    StdRng::seed_from_u64(11)
}

fn vote(player: PlayerId, option: u8) -> (PlayerId, u8) {
    (player, option)
}

#[test]
fn majority_wins() {
    let votes = [vote(0, 2), vote(1, 2), vote(2, 0)];
    assert_eq!(resolve_category(&votes, &[2], 3, &mut rng()), 2);
}

#[test]
fn a_tie_goes_to_the_last_placed_player() {
    let votes = [vote(0, 0), vote(1, 1)];
    assert_eq!(resolve_category(&votes, &[1], 3, &mut rng()), 1);
    assert_eq!(resolve_category(&votes, &[0], 3, &mut rng()), 0);
}

#[test]
fn a_tie_last_place_stayed_out_of_is_drawn_among_the_tied() {
    let votes = [vote(0, 0), vote(1, 1), vote(2, 2), vote(3, 2), vote(4, 0)];
    // Last place (4) voted 0, which is tied with 2; 1 is out of the tie.
    assert_eq!(resolve_category(&votes, &[4], 3, &mut rng()), 0);
    let votes = [vote(0, 0), vote(1, 1)];
    for seed in 0..20 {
        let c = resolve_category(&votes, &[5], 3, &mut StdRng::seed_from_u64(seed));
        assert!(c == 0 || c == 1, "only the tied options");
    }
    let a = resolve_category(&votes, &[5], 3, &mut rng());
    assert_eq!(a, resolve_category(&votes, &[5], 3, &mut rng()), "deterministic with a seed");
}

#[test]
fn no_votes_picks_one_of_the_offered() {
    for seed in 0..20 {
        assert!(resolve_category(&[], &[0], 3, &mut StdRng::seed_from_u64(seed)) < 3);
    }
}

fn sheet() -> Sheet {
    Sheet { play: PowerPlay::Glibber, targets: vec![1, 2], vote: None, target: None, kept: false, bag_full: false, step_at: 0.0 }
}

#[test]
fn the_vote_is_category_then_target() {
    let mut s = sheet();
    assert_eq!(s.step(), Step::Vote);
    assert!(s.tap(2, 3, 100.0, 400.0, 150.0));
    assert_eq!(s.step(), Step::Target);
    assert!(s.tap(1, 3, 600.0, 400.0, 150.0));
    assert_eq!((s.vote, s.target, s.step()), (Some(2), Some(2), Step::Done));
}

#[test]
fn a_double_tap_cannot_pick_the_next_step_unseen() {
    let mut s = sheet();
    assert!(s.tap(0, 3, 100.0, 400.0, 150.0));
    assert_eq!(s.step_at, 500.0, "the target step opens a beat later");
    assert!(!s.tap(1, 3, 200.0, 400.0, 150.0), "second tap of a double tap");
    assert_eq!(s.target, None);
    assert!(s.tap(1, 3, 380.0, 400.0, 150.0), "within the early tolerance");
    assert_eq!(s.target, Some(2));
}

#[test]
fn nobody_to_throw_at_means_voting_is_all() {
    let mut s = Sheet { targets: vec![], ..sheet() };
    assert!(s.tap(0, 3, 100.0, 400.0, 150.0));
    assert_eq!(s.step(), Step::Done);
}

#[test]
fn behalten_follows_the_targets_and_ends_the_sheet() {
    let mut s = sheet();
    assert!(s.tap(0, 3, 100.0, 400.0, 150.0));
    assert!(s.tap(2, 3, 600.0, 400.0, 150.0), "the key after the two targets");
    assert!(s.kept);
    assert_eq!((s.target, s.step()), (None, Step::Done));
}

#[test]
fn a_full_bag_cannot_keep() {
    let mut s = Sheet { bag_full: true, ..sheet() };
    assert!(s.tap(0, 3, 100.0, 400.0, 150.0));
    assert!(!s.tap(2, 3, 600.0, 400.0, 150.0));
    assert_eq!((s.kept, s.step()), (false, Step::Target));
}
