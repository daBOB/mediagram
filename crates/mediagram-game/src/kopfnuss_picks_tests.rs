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
    let bag = vec![PowerPlay::Eiszeit, PowerPlay::Glibber];
    Sheet { bag, targets: vec![1, 2], vote: None, thrown: None, passed: false, target: None, step_at: 0.0 }
}

#[test]
fn a_full_sheet_goes_vote_throw_target_done() {
    let mut s = sheet();
    assert_eq!(s.step(), Step::Vote);
    assert!(s.tap(1, 3, 100.0, 400.0, 150.0));
    assert_eq!(s.step(), Step::Throw);
    assert!(s.tap(1, 3, 600.0, 400.0, 150.0));
    assert_eq!((s.thrown, s.play(), s.step()), (Some(1), Some(PowerPlay::Glibber), Step::Target));
    assert!(s.tap(0, 3, 1100.0, 400.0, 150.0));
    assert_eq!((s.vote, s.target, s.step()), (Some(1), Some(1), Step::Done));
}

#[test]
fn a_double_tap_cannot_pick_the_next_step_unseen() {
    let mut s = sheet();
    assert!(s.tap(0, 3, 100.0, 400.0, 150.0));
    assert_eq!(s.step_at, 500.0, "the throw step opens a beat later");
    assert!(!s.tap(1, 3, 200.0, 400.0, 150.0), "second tap of a double tap");
    assert_eq!(s.thrown, None);
    assert!(s.tap(1, 3, 380.0, 400.0, 150.0), "within the early tolerance");
    assert_eq!(s.thrown, Some(1));
}

#[test]
fn nobody_to_throw_at_skips_the_throw() {
    let mut s = Sheet { targets: vec![], ..sheet() };
    assert!(s.tap(0, 3, 100.0, 400.0, 150.0));
    assert_eq!(s.step(), Step::Done);
}

#[test]
fn an_empty_bag_ends_the_sheet_at_the_vote() {
    let mut s = Sheet { bag: vec![], ..sheet() };
    assert!(s.tap(0, 3, 100.0, 400.0, 150.0));
    assert_eq!((s.step(), s.play()), (Step::Done, None));
}

#[test]
fn the_key_after_the_bag_passes() {
    let mut s = Sheet { bag: vec![PowerPlay::Eiszeit], ..sheet() };
    assert!(s.tap(0, 3, 100.0, 400.0, 150.0));
    assert!(s.tap(1, 3, 600.0, 400.0, 150.0), "the key after the one power play");
    assert!(s.passed);
    assert_eq!((s.play(), s.target, s.step()), (None, None, Step::Done));
}

#[test]
fn a_tap_past_the_pass_key_is_no_button() {
    let mut s = Sheet { bag: vec![PowerPlay::Eiszeit], ..sheet() };
    assert!(s.tap(0, 3, 100.0, 400.0, 150.0));
    assert!(!s.tap(2, 3, 600.0, 400.0, 150.0));
    assert_eq!(s.step(), Step::Throw);
}
