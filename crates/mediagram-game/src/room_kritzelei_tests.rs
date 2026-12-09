use std::sync::Arc;
use super::sketch::{board_act, board_hello, tv_hello};
use super::tests::{action, cfg, hello};
use super::*;
use crate::protocol::{BoardAct, DrawOp, GameKind, GameLength, GameSpeed, KritzeleiStage, QuizMode, TvScene, TvView};
use crate::titles::TitlePool;

fn kritzelei_room() -> Room {
    let factory = crate::factory::game_factory(Arc::new(TitlePool::new(vec![], false)), Arc::new(Vec::new()), None, Arc::default(), None);
    Room::new(cfg(8), factory)
}

fn stage(r: &mut Room, tv: ConnId) -> KritzeleiStage {
    match r.view_for(tv, 0.0) {
        Some(ServerMsg::Tv { view: TvView { scene: TvScene::Kritzelei { scene }, .. } }) => scene.stage,
        other => panic!("expected the Kritzelei scene, got {other:?}"),
    }
}

#[test]
fn a_room_with_a_board_plays_kritzelei_to_the_final_screen() {
    let mut r = kritzelei_room();
    hello(&mut r, 1, "Ana", None);
    hello(&mut r, 2, "Ben", None);
    board_hello(&mut r, 3, None);
    tv_hello(&mut r, 4);
    let configure = Action::Configure { game: GameKind::Kritzelei, quiz_mode: QuizMode::Mixed, speed: GameSpeed::Normal, length: GameLength::Normal, kids_only: false, show_hideouts: true };
    assert!(action(&mut r, 1, configure).is_empty());
    assert!(action(&mut r, 4, Action::StartGame).is_empty());
    assert!(r.in_game());

    // Two players draw twice each, so four turns.
    let mut now = 0.0;
    for turn in 1..=4 {
        assert_eq!(stage(&mut r, 4), KritzeleiStage::Handover, "turn {turn}");
        assert!(board_act(&mut r, 3, BoardAct::Ready).is_empty());
        assert!(matches!(stage(&mut r, 4), KritzeleiStage::Look { .. }), "the drawer reads the word first");
        now += 5_000.0;
        r.tick(now);
        let op = DrawOp::Line { color: 0, width: 0, points: vec![10, 20, 30, 40] };
        assert!(board_act(&mut r, 3, BoardAct::Draw { op }).is_empty());
        assert!(board_act(&mut r, 3, BoardAct::Pick { player: Some(if turn % 2 == 1 { 1 } else { 0 }) }).is_empty());
        assert!(matches!(stage(&mut r, 4), KritzeleiStage::Reveal { .. }));
        now += 7_000.0;
        r.tick(now);
    }
    assert_eq!(stage(&mut r, 4), KritzeleiStage::Final);
    assert!(r.players().iter().all(|p| p.score > 0));
}

fn topic_of_started_game(kids_only: bool) -> Option<String> {
    let mut r = kritzelei_room();
    hello(&mut r, 1, "Ana", None);
    hello(&mut r, 2, "Ben", None);
    board_hello(&mut r, 3, None);
    tv_hello(&mut r, 4);
    let configure = Action::Configure { game: GameKind::Kritzelei, quiz_mode: QuizMode::Mixed, speed: GameSpeed::Normal, length: GameLength::Normal, kids_only, show_hideouts: true };
    assert!(action(&mut r, 1, configure).is_empty());
    assert!(action(&mut r, 4, Action::StartGame).is_empty());
    match r.view_for(4, 0.0) {
        Some(ServerMsg::Tv { view: TvView { scene: TvScene::Kritzelei { scene }, .. } }) => scene.topic,
        other => panic!("expected the Kritzelei scene, got {other:?}"),
    }
}

#[test]
fn a_normal_game_plays_one_topic_and_a_kids_game_none() {
    assert!(topic_of_started_game(false).is_some_and(|t| crate::kritzelei_topics::TOPICS.iter().any(|(n, _)| *n == t)));
    assert_eq!(topic_of_started_game(true), None);
}

#[test]
fn a_board_back_on_a_new_connection_gets_its_seconds_to_say_who_got_it_again() {
    let mut r = kritzelei_room();
    hello(&mut r, 1, "Ana", None);
    hello(&mut r, 2, "Ben", None);
    let ServerMsg::Welcome { token, .. } = board_hello(&mut r, 3, None) else { panic!("the board was not welcomed") };
    tv_hello(&mut r, 4);
    let configure = Action::Configure { game: GameKind::Kritzelei, quiz_mode: QuizMode::Mixed, speed: GameSpeed::Normal, length: GameLength::Normal, kids_only: false, show_hideouts: true };
    assert!(action(&mut r, 1, configure).is_empty());
    assert!(action(&mut r, 4, Action::StartGame).is_empty());
    assert!(board_act(&mut r, 3, BoardAct::Ready).is_empty());
    r.tick(5_000.0);
    r.tick(95_001.0);
    assert!(matches!(stage(&mut r, 4), KritzeleiStage::Picking { .. }), "the time is up");
    // The tablet's Wi-Fi dropped; it says hello on a new socket before the box noticed the old one was dead.
    r.connect(5, false);
    let again = ClientMsg::Hello { role: Role::Board, name: None, token, avatar: None, pad: None };
    r.handle(5, &serde_json::to_string(&again).unwrap(), 99_000.0);
    r.tick(100_001.0);
    assert!(matches!(stage(&mut r, 4), KritzeleiStage::Picking { .. }), "the first five seconds ran out while nobody could tap");
    r.tick(104_000.0);
    assert!(matches!(stage(&mut r, 4), KritzeleiStage::Reveal { guesser: None, .. }));
}
