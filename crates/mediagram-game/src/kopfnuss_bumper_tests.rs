use std::sync::Arc;

use super::*;
use crate::game::{ActionError, Game, ViewCtx};
use crate::general::general_pack;
use crate::kopfnuss::tests::{phone, run_until, tap, tick, trio};
use crate::kopfnuss_config::KopfnussConfig;
use crate::kopfnuss_supply::QuestionSupply;
use crate::protocol::{KopfnussStage, PhoneScreen, TvScene};

fn show(rounds: usize, players: &[Player]) -> KopfnussGame {
    let cfg = KopfnussConfig { rounds, seed: Some(9), ..KopfnussConfig::default() };
    KopfnussGame::new(cfg, QuestionSupply::new(Arc::new(general_pack()), vec![], Arc::default(), 0), players, 0.0)
}

#[test]
fn the_show_opens_with_the_question_bumper_and_leaves_it_by_its_own_clock() {
    let mut players = trio();
    let mut g = show(2, &players);
    assert_eq!(g.stage, Stage::Bumper { film: Bumper::Questions, ends_at: 6200.0 });
    tick(&mut g, &mut players, 6100.0);
    assert!(matches!(g.stage, Stage::Bumper { .. }));
    tick(&mut g, &mut players, 6200.0);
    assert_eq!(g.stage, Stage::Pick { closes_at: 6200.0 + g.cfg.pick_ms });
}

#[test]
fn the_climb_starts_only_when_its_bumper_is_over() {
    let mut players = trio();
    let mut g = show(1, &players);
    let now = run_until(&mut g, &mut players, 0.0, |g| matches!(g.stage, Stage::Bumper { film: Bumper::Climb, .. }));
    assert!(g.climb.is_none());
    run_until(&mut g, &mut players, now, |g| g.stage == Stage::Climb);
    assert!(g.climb.is_some());
}

#[test]
fn a_show_without_question_rounds_opens_with_the_climb_bumper_only() {
    let players = trio();
    let g = show(0, &players);
    assert!(matches!(g.stage, Stage::Bumper { film: Bumper::Climb, .. }));
}

#[test]
fn a_tap_during_a_bumper_is_ignored() {
    let mut players = trio();
    let mut g = show(2, &players);
    assert_eq!(tap(&mut g, &mut players, 100.0, 0, 0), Err(ActionError::Ignored));
}

#[test]
fn phones_and_tv_name_the_round() {
    let players = trio();
    let g = show(2, &players);
    assert_eq!(
        phone(&g, &players, 0),
        PhoneScreen::Wait { title: "Fragerunde".into(), text: Some("Schaut auf den Fernseher".into()) }
    );
    let TvScene::Kopfnuss { scene } = g.tv_scene(&ViewCtx { now: 0.0, players: &players, leader: None }) else { panic!() };
    assert_eq!(scene.round, 0);
    assert_eq!(scene.stage, KopfnussStage::Bumper { film: "questions".into(), title: "Fragerunde".into(), ends_at: 6200.0 });
}

#[test]
fn a_player_who_leaves_during_the_bumper_is_no_target_in_the_vote_after_it() {
    let mut players = trio();
    let mut g = show(2, &players);
    players[2] = Player::for_test(2, "Cem", false);
    tick(&mut g, &mut players, 6200.0);
    assert_eq!(g.sheets[&0].targets, vec![1]);
}

#[test]
fn a_bumper_time_of_zero_plays_none() {
    let players = trio();
    let cfg = KopfnussConfig { bumper_ms: 0.0, seed: Some(9), ..KopfnussConfig::default() };
    let g = KopfnussGame::new(cfg, QuestionSupply::new(Arc::new(general_pack()), vec![], Arc::default(), 0), &players, 0.0);
    assert!(matches!(g.stage, Stage::Pick { .. }));
}

#[test]
fn every_film_the_show_plays_is_staged_into_the_app() {
    let script = include_str!("../../../scripts/stage-kopfnuss-bumpers.sh");
    let staged = script.lines().find(|l| l.starts_with("FILMS=(")).expect("the script lists its films");
    for film in [Bumper::Questions, Bumper::Climb] {
        // A new part of the show does not compile here until it is listed above.
        match film {
            Bumper::Questions | Bumper::Climb => {}
        }
        let named = staged.split(|c: char| !c.is_ascii_lowercase() && c != '-').any(|word| word == film.film());
        assert!(named, "{} is not staged", film.film());
    }
}
