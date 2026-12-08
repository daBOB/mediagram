//! The five seconds the drawer has with the word before the clock runs.

use super::*;
use crate::kritzelei::tests::{act, line, players, tick, WORDS};
use crate::protocol::{Clock, GameSpeed, KritzeleiStage};

fn game(ps: &[Player]) -> KritzeleiGame {
    KritzeleiGame::new(KritzeleiConfig::default(), WORDS.to_vec(), ps, 0.0)
}

fn tv(g: &KritzeleiGame, ps: &[Player]) -> KritzeleiStage {
    let TvScene::Kritzelei { scene } = g.tv_scene(&ViewCtx { now: 0.0, players: ps, leader: Some(0) }) else { panic!("not Kritzelei") };
    scene.stage
}

fn drawing_clock(g: &KritzeleiGame, ps: &[Player]) -> Clock {
    match tv(g, ps) {
        KritzeleiStage::Drawing { clock } => clock,
        other => panic!("not drawing: {other:?}"),
    }
}

fn strokes(g: &KritzeleiGame) -> usize {
    g.drawing().map_or(0, |(_, ops)| ops.len())
}

#[test]
fn ready_shows_the_word_for_five_seconds_before_the_clock_runs() {
    let mut ps = players(2);
    let mut g = game(&ps);
    assert_eq!(act(&mut g, &mut ps, 1_000.0, BoardAct::Ready), Ok(()));
    let look = Clock { ends_at: Some(6_000.0), left_ms: 5_000.0, total_ms: 5_000.0 };
    match g.board_screen(&ViewCtx { now: 1_000.0, players: &ps, leader: Some(0) }) {
        BoardScreen::Look { turn: 1, word, clock, .. } => assert_eq!((word.as_str(), &clock), ("Hund", &look)),
        other => panic!("expected the look, got {other:?}"),
    }
    let stage = tv(&g, &ps);
    assert_eq!(stage, KritzeleiStage::Look { clock: look });
    assert!(!serde_json::to_string(&stage).unwrap().contains("Hund"), "the TV never holds the word");
}

#[test]
fn nothing_can_be_drawn_while_the_word_is_shown() {
    let mut ps = players(2);
    let mut g = game(&ps);
    act(&mut g, &mut ps, 1_000.0, BoardAct::Ready).unwrap();
    assert_eq!(act(&mut g, &mut ps, 3_000.0, line(vec![1, 1, 2, 2])), Err(ActionError::Ignored));
    assert_eq!(act(&mut g, &mut ps, 3_500.0, BoardAct::Guessed), Err(ActionError::Ignored), "nothing to guess yet");
    assert_eq!(strokes(&g), 0);
}

#[test]
fn the_clock_starts_when_the_five_seconds_are_over() {
    let mut ps = players(2);
    let mut g = game(&ps);
    act(&mut g, &mut ps, 1_000.0, BoardAct::Ready).unwrap();
    tick(&mut g, &mut ps, 5_999.0);
    assert!(matches!(tv(&g, &ps), KritzeleiStage::Look { .. }));
    tick(&mut g, &mut ps, 6_040.0);
    let from_the_end_of_the_look = Clock { ends_at: Some(96_000.0), left_ms: 90_000.0, total_ms: 90_000.0 };
    assert_eq!(drawing_clock(&g, &ps), from_the_end_of_the_look, "not from the tick that noticed");
}

#[test]
fn a_stroke_right_at_the_end_of_the_look_counts() {
    let mut ps = players(2);
    let mut g = game(&ps);
    act(&mut g, &mut ps, 1_000.0, BoardAct::Ready).unwrap();
    assert_eq!(act(&mut g, &mut ps, 6_000.0, line(vec![1, 1, 2, 2])), Ok(()), "no tick came in between");
    assert_eq!(strokes(&g), 1);
}

#[test]
fn the_clock_waits_for_a_board_that_is_away_when_the_look_ends() {
    let mut ps = players(2);
    let mut g = game(&ps);
    act(&mut g, &mut ps, 1_000.0, BoardAct::Ready).unwrap();
    g.on_board_presence(2_000.0, false);
    tick(&mut g, &mut ps, 6_000.0);
    assert_eq!(drawing_clock(&g, &ps), Clock { ends_at: None, left_ms: 90_000.0, total_ms: 90_000.0 });
    g.on_board_presence(9_000.0, true);
    assert_eq!(drawing_clock(&g, &ps).ends_at, Some(99_000.0));
}

#[test]
fn the_tempo_does_not_stretch_the_look() {
    let relaxed = KritzeleiConfig::default().at(GameSpeed::Relaxed);
    assert!(relaxed.draw_ms > KritzeleiConfig::default().draw_ms, "the tempo is applied");
    assert_eq!(relaxed.look_ms, 5_000.0);
}
