use rand::SeedableRng;
use rand::rngs::StdRng;

use super::*;
use crate::articles::Article;
use crate::game::{Game, GameCtx, ViewCtx};
use crate::general::general_pack;
use crate::preisfrage::PreisfrageGame;
use crate::preisfrage_config::PreisfrageConfig;
use crate::quiz::Quiz;
use crate::quiz_config::{QuizConfig, Stage as QuizStage};
use crate::room_seats::Player;
use crate::tap_set::TapSetGame;
use crate::tap_set_rules::Task;
use crate::tap_set_config::TapSetConfig;
use crate::tap_set_rules::right;
use crate::tap_set_rules::tests::{order, topics};

fn duo() -> Vec<Player> {
    vec![Player::for_test(1, "Ana", true), Player::for_test(2, "Ben", true)]
}

fn view(players: &[Player]) -> ViewCtx<'_> {
    ViewCtx { now: 0.0, players, leader: None }
}

#[test]
fn the_quiz_tells_the_sim_its_right_key() {
    let players = duo();
    let mut quiz = Quiz::new(QuizConfig { rounds: 1, seed: Some(1), ..QuizConfig::default() }, general_pack().into_iter().take(1).collect(), 0.0);
    assert_eq!(quiz.sim_answer(&view(&players), 1), Some(SimAnswer::Key(quiz.round().correct)));
    quiz.stage = QuizStage::Reveal { ends_at: 9_000.0 };
    assert_eq!(quiz.sim_answer(&view(&players), 1), None, "nothing to answer at the reveal");
}

#[test]
fn preisfrage_tells_the_sim_the_price() {
    let players = duo();
    let article = Article { asin: "B000000001".into(), name: "Ding".into(), title: "Ding".into(), cents: 2990, reviews: 0 };
    let game = PreisfrageGame::new(PreisfrageConfig::default(), vec![article], "12.11.".into(), &players, 0.0);
    assert_eq!(game.sim_answer(&view(&players), 1), Some(SimAnswer::Cents(2990)));
}

#[test]
fn a_tap_set_tells_the_sim_the_next_right_tap() {
    for body in [topics(), order()] {
        let mut players = duo();
        let tasks = vec![Task { title: "Satz", line: "Los", body: body.clone() }];
        let mut game = TapSetGame::new(TapSetConfig { sets: 1, ..TapSetConfig::default() }, tasks, &players, 0.0, StdRng::seed_from_u64(4));
        game.on_tick(&mut GameCtx { now: 60_000.0, players: &mut players });
        for step in 0..body.len() as u8 {
            let Some(SimAnswer::Tap { step: s, pick }) = game.sim_answer(&view(&players), 1) else { panic!("no tap at step {step}") };
            assert_eq!(s, step);
            game.on_action(&mut GameCtx { now: 61_000.0, players: &mut players }, 1, &crate::protocol::Action::SetTap { step, pick }).unwrap();
        }
        assert_eq!(usize::from(right(&body, &game.sheets[&1])), body.len(), "following the sim gets the whole set right");
    }
}
