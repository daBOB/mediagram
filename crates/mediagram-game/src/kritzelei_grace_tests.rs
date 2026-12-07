//! The seconds the drawer has to say who got it once the time is up.

use super::*;
use crate::kritzelei::tests::{act, clock, game, pick, players, scene, tick};
use crate::protocol::{Clock, KritzeleiStage};

/// A game whose first turn has just run out of time, noticed at 90 001.
fn time_up(ps: &mut [Player]) -> KritzeleiGame {
    let mut g = game(ps);
    act(&mut g, ps, 0.0, BoardAct::Ready).unwrap();
    tick(&mut g, ps, 90_001.0);
    g
}

#[test]
fn time_up_leaves_five_seconds_to_say_who_got_it() {
    let mut ps = players(3);
    let mut g = time_up(&mut ps);
    assert!(matches!(scene(&g, &ps).stage, KritzeleiStage::Picking { .. }));
    assert_eq!(clock(&g, &ps), Clock { ends_at: Some(95_001.0), left_ms: 5_000.0, total_ms: 5_000.0 });
    assert_eq!(act(&mut g, &mut ps, 94_000.0, pick(Some(1))), Ok(()), "a shout in the last second still counts");
    assert_eq!((ps[0].score, ps[1].score, ps[2].score), (1, 2, 0));
}

#[test]
fn after_those_seconds_the_turn_ends_with_nobody() {
    let mut ps = players(3);
    let mut g = time_up(&mut ps);
    tick(&mut g, &mut ps, 95_000.0);
    assert!(matches!(scene(&g, &ps).stage, KritzeleiStage::Picking { .. }));
    tick(&mut g, &mut ps, 95_001.0);
    assert!(matches!(scene(&g, &ps).stage, KritzeleiStage::Reveal { guesser: None, .. }));
    assert!(ps.iter().all(|p| p.score == 0));
}

#[test]
fn a_list_the_drawer_opened_waits_as_long_as_they_need() {
    let mut ps = players(3);
    let mut g = game(&ps);
    act(&mut g, &mut ps, 0.0, BoardAct::Ready).unwrap();
    act(&mut g, &mut ps, 89_500.0, BoardAct::Guessed).unwrap();
    tick(&mut g, &mut ps, 200_000.0);
    assert!(matches!(scene(&g, &ps).stage, KritzeleiStage::Picking { .. }));
    assert_eq!(clock(&g, &ps), Clock { ends_at: None, left_ms: 500.0, total_ms: 90_000.0 });
}

#[test]
fn the_seconds_start_again_when_the_board_comes_back() {
    let mut ps = players(3);
    let mut g = time_up(&mut ps);
    g.on_board_presence(91_000.0, false);
    tick(&mut g, &mut ps, 99_000.0);
    assert!(matches!(scene(&g, &ps).stage, KritzeleiStage::Picking { .. }), "nobody could tap a board that was away");
    g.on_board_presence(100_000.0, true);
    assert_eq!(clock(&g, &ps).ends_at, Some(105_000.0));
    g.on_board_presence(101_000.0, true);
    assert_eq!(clock(&g, &ps).ends_at, Some(105_000.0), "back without having left");
    tick(&mut g, &mut ps, 105_000.0);
    assert!(matches!(scene(&g, &ps).stage, KritzeleiStage::Reveal { guesser: None, .. }));
}

#[test]
fn erraten_tapped_just_after_the_time_ran_out_gets_the_same_five_seconds() {
    let mut ps = players(3);
    let mut g = game(&ps);
    act(&mut g, &mut ps, 0.0, BoardAct::Ready).unwrap();
    // the clock ran out at 90 000; the tap beats the tick that would have opened the list
    assert_eq!(act(&mut g, &mut ps, 90_020.0, BoardAct::Guessed), Ok(()));
    assert_eq!(clock(&g, &ps), Clock { ends_at: Some(95_020.0), left_ms: 5_000.0, total_ms: 5_000.0 });
    tick(&mut g, &mut ps, 95_020.0);
    assert!(matches!(scene(&g, &ps).stage, KritzeleiStage::Reveal { guesser: None, .. }));
}
