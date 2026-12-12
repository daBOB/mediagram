use super::*;
use crate::kopfnuss::tests::night;

pub(crate) const ANA: PlayerId = 0;
pub(crate) const BEN: PlayerId = 1;
pub(crate) const CEM: PlayerId = 2;
pub(crate) const DANA: PlayerId = 3;
const NAMES: [&str; 4] = ["Ana", "Ben", "Cem", "Dana"];

pub(crate) fn people(scores: &[i32]) -> Vec<Player> {
    scores.iter().zip(0..).map(|(&score, id)| Player { score, ..Player::for_test(id, NAMES[id as usize], true) }).collect()
}

pub(crate) fn hill(players: &[Player], bag: &[(PlayerId, u8)]) -> Hill {
    Hill::new(HillConfig::default(), players, bag.iter().copied().collect(), night(), vec![HillQuiz::Folge, HillQuiz::Vokale], 5, 0.0)
}

/// Ticks in 100 ms steps from `now` until `done` holds; returns the time it did.
pub(crate) fn run(h: &mut Hill, players: &[Player], mut now: f64, done: impl Fn(&Hill) -> bool) -> f64 {
    for _ in 0..10_000 {
        if done(h) {
            return now;
        }
        now += 100.0;
        h.tick(players, now);
    }
    panic!("stuck in {:?}", h.moment);
}

pub(crate) fn puzzle_open(h: &Hill) -> bool {
    matches!(h.moment, Moment::Puzzle { .. })
}

/// The window passes with nobody throwing; returns when the first puzzle is open.
pub(crate) fn skip_window(h: &mut Hill, players: &[Player], now: f64) -> f64 {
    run(h, players, now, puzzle_open)
}

fn left_puzzle(index: u8) -> impl Fn(&Hill) -> bool {
    move |h| h.moment != Moment::Puzzle { index }
}

pub(crate) fn index(h: &Hill) -> u8 {
    let Moment::Puzzle { index } = h.moment else { panic!("no puzzle open: {:?}", h.moment) };
    index
}

/// `player` buzzes at `now` and judges themself right; returns once the puzzle is over.
pub(crate) fn solve(h: &mut Hill, players: &[Player], player: PlayerId, now: f64) -> f64 {
    let i = index(h);
    h.tap(player, 0, now).unwrap();
    h.tap(player, 0, now + 3_000.0).unwrap();
    run(h, players, now + 3_000.0, left_puzzle(i))
}

/// Nobody gets the open puzzle; returns once it is over.
pub(crate) fn let_pass(h: &mut Hill, players: &[Player], now: f64) -> f64 {
    let i = index(h);
    run(h, players, now, left_puzzle(i))
}

#[test]
fn the_hill_starts_on_the_share_of_the_leaders_points() {
    let h = hill(&people(&[14_000, 7_000, 500]), &[]);
    assert_eq!(h.steps, BTreeMap::from([(ANA, 10), (BEN, 5), (CEM, 1)]));
    assert_eq!(h.round, 1);
    assert!(matches!(h.moment, Moment::Window { .. }));
}

#[test]
fn a_round_plays_two_puzzles_of_the_quiz_drawn() {
    let h = hill(&people(&[3, 2, 1]), &[]);
    assert_eq!(h.puzzles.len(), 2);
    assert!(h.puzzles.iter().all(|p| p.quiz == h.quiz));
}

#[test]
fn without_charges_the_window_still_names_the_quiz() {
    let players = people(&[3, 2, 1]);
    let mut h = hill(&players, &[]);
    h.tick(&players, 3_999.0);
    assert!(matches!(h.moment, Moment::Window { .. }));
    h.tick(&players, 4_000.0);
    assert_eq!(h.moment, Moment::Puzzle { index: 0 });
}

#[test]
fn a_holder_who_leaves_does_not_hold_the_window() {
    let players = people(&[3, 2, 1]);
    let mut h = hill(&players, &[(BEN, 1)]);
    let mut gone = people(&[3, 2, 1]);
    gone[1] = Player { score: 2, ..Player::for_test(BEN, "Ben", false) };
    h.tick(&gone, 4_000.0);
    assert_eq!(h.moment, Moment::Puzzle { index: 0 });
}

#[test]
fn throwing_spends_a_charge_and_ausrutscher_lands_at_once() {
    let players = people(&[14_000, 7_000, 3_000]);
    let mut h = hill(&players, &[(ANA, 1)]);
    h.tap(ANA, 0, 100.0).unwrap();
    h.tap(ANA, 0, 600.0).unwrap();
    h.tick(&players, 700.0);
    assert!(matches!(h.moment, Moment::Window { .. }), "the quiz's name stays up a moment");
    h.tick(&players, 4_000.0);
    assert_eq!((h.bag[&ANA], h.steps[&BEN]), (0, 4));
    assert!(matches!(h.moment, Moment::Thrown { .. }));
}

#[test]
fn without_a_charge_there_is_nothing_to_throw() {
    let mut h = hill(&people(&[3, 2, 1]), &[(ANA, 1)]);
    assert_eq!(h.tap(CEM, 0, 100.0), Err(ActionError::Ignored));
}

#[test]
fn a_lone_scorer_climbs_two() {
    let players = people(&[14_000, 7_000, 500]);
    let mut h = hill(&players, &[]);
    let now = skip_window(&mut h, &players, 0.0);
    let now = solve(&mut h, &players, ANA, now + 1_000.0);
    let_pass(&mut h, &players, now);
    assert!(matches!(h.moment, Moment::Moved { .. }));
    assert_eq!(h.steps, BTreeMap::from([(ANA, 12), (BEN, 5), (CEM, 1)]));
}

#[test]
fn first_and_second_climb_two_and_one() {
    let players = people(&[14_000, 7_000, 500]);
    let mut h = hill(&players, &[]);
    let now = skip_window(&mut h, &players, 0.0);
    let now = solve(&mut h, &players, ANA, now + 1_000.0);
    solve(&mut h, &players, BEN, now + 31_000.0);
    assert_eq!(h.steps, BTreeMap::from([(ANA, 12), (BEN, 6), (CEM, 1)]));
}

#[test]
fn a_bremsklotz_from_the_window_slows_this_rounds_climb() {
    let players = people(&[14_000, 7_000, 500]);
    let mut h = hill(&players, &[(BEN, 1)]);
    h.tap(BEN, 1, 100.0).unwrap();
    h.tap(BEN, 0, 600.0).unwrap();
    let now = run(&mut h, &players, 600.0, puzzle_open);
    let now = solve(&mut h, &players, ANA, now + 1_000.0);
    let_pass(&mut h, &players, now);
    assert_eq!(h.steps[&ANA], 11);
}

#[test]
fn level_at_the_top_goes_to_the_guess() {
    let players = people(&[14_000, 7_000, 500]);
    let mut h = hill(&players, &[]);
    let now = skip_window(&mut h, &players, 0.0);
    let now = solve(&mut h, &players, ANA, now + 1_000.0);
    let now = solve(&mut h, &players, BEN, now + 1_000.0);
    assert!(matches!(h.moment, Moment::Guess { a: ANA, b: BEN, .. }), "{:?}", h.moment);
    let answer = h.estimate.as_ref().expect("an estimate").hundredths;
    h.estimate(ANA, answer + 900, now + 1_000.0).unwrap();
    h.estimate(BEN, answer.saturating_sub(600).max(1), now + 2_000.0).unwrap();
    run(&mut h, &players, now + 2_000.0, |h| matches!(h.moment, Moment::Moved { .. }));
    assert_eq!((h.steps[&BEN], h.steps[&ANA]), (7, 11), "Ben is closer: first");
}

#[test]
fn only_the_two_guessers_may_send() {
    let players = people(&[14_000, 7_000, 500]);
    let mut h = hill(&players, &[]);
    let now = skip_window(&mut h, &players, 0.0);
    let now = solve(&mut h, &players, ANA, now + 1_000.0);
    let now = solve(&mut h, &players, BEN, now + 1_000.0);
    assert_eq!(h.estimate(CEM, 100, now), Err(ActionError::Ignored));
    assert_eq!(h.estimate(ANA, 100, now), Ok(()));
    assert_eq!(h.estimate(ANA, 200, now), Err(ActionError::Ignored), "one estimate each");
    assert_eq!(h.estimate(BEN, 0, now), Err(ActionError::Ignored), "nothing typed");
}

#[test]
fn the_first_to_the_top_ends_the_hill() {
    let players = people(&[14_000, 7_000, 500]);
    let mut h = hill(&players, &[]);
    h.steps.insert(ANA, 19);
    let now = skip_window(&mut h, &players, 0.0);
    let now = solve(&mut h, &players, ANA, now + 1_000.0);
    let now = let_pass(&mut h, &players, now);
    assert_eq!((h.winner, h.steps[&ANA]), (Some(ANA), 20));
    run(&mut h, &players, now, |h| h.moment == Moment::Top);
}

#[test]
fn who_joins_starts_on_step_1_next_round() {
    let players = people(&[3, 2, 1]);
    let mut h = hill(&players, &[]);
    let now = skip_window(&mut h, &players, 0.0);
    let now = let_pass(&mut h, &players, now);
    let now = let_pass(&mut h, &players, now);
    let four = people(&[3, 2, 1, 0]);
    run(&mut h, &four, now, |h| h.round == 2);
    assert_eq!(h.steps.get(&DANA), Some(&1));
}

#[test]
fn a_late_tap_from_the_window_cannot_buzz_the_first_puzzle() {
    let players = people(&[3, 2, 1]);
    let mut h = hill(&players, &[]);
    h.tick(&players, 4_000.0);
    assert_eq!(h.moment, Moment::Puzzle { index: 0 });
    assert_eq!(h.tap(ANA, 0, 4_050.0), Err(ActionError::Ignored), "the buzzers open a moment after the window");
    // like any press before the opening it locks her a second, and a press while locked starts the second again;
    // nobody buzzes the first clue that fast anyway
    assert_eq!(h.tap(ANA, 0, 4_400.0), Err(ActionError::Ignored));
    assert_eq!(h.tap(ANA, 0, 5_500.0), Ok(()));
}
