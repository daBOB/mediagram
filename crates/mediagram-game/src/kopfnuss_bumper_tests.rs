use super::*;
use crate::kopfnuss_show::SHOW;
use crate::room_seats::Player;
use crate::game::{ActionError, Game, ViewCtx};
use crate::kopfnuss::tests::{phone, scene, show_at, tap, tick, trio};
use crate::protocol::{GameKind, KopfnussStage, PhoneScreen, TvScene};

#[test]
fn the_show_opens_with_the_bumper_of_qual_der_wahl() {
    let mut players = trio();
    let mut g = show_at(0, &mut players, 9, 6200.0);
    assert_eq!(g.stage, Stage::Bumper { step: 0, ends_at: 6200.0 });
    assert_eq!(phone(&g, &players, 0), PhoneScreen::Wait { title: "Qual der Wahl".into(), text: Some("Schaut auf den Fernseher".into()) });
    let s = scene(&g, &players);
    assert_eq!((s.round, s.part.as_str(), s.double), (0, "Qual der Wahl", false));
    assert_eq!(s.stage, KopfnussStage::Bumper { film: "questions".into(), title: "Qual der Wahl".into(), ends_at: 6200.0 });
    tick(&mut g, &mut players, 6100.0);
    assert!(matches!(g.stage, Stage::Bumper { .. }));
    tick(&mut g, &mut players, 6200.0);
    assert_eq!(g.stage, Stage::Pick { closes_at: 6200.0 + g.cfg.pick_ms });
}

#[test]
fn gipfelsturm_starts_only_when_its_bumper_is_over() {
    let mut players = trio();
    let mut g = show_at(13, &mut players, 9, 6200.0);
    assert_eq!(g.stage, Stage::Bumper { step: 13, ends_at: 6200.0 });
    let TvScene::Kopfnuss { scene } = g.tv_scene(&ViewCtx { now: 0.0, players: &players, leader: None }) else { panic!() };
    assert_eq!(scene.stage, KopfnussStage::Bumper { film: "climb".into(), title: "Gipfelsturm".into(), ends_at: 6200.0 });
    tick(&mut g, &mut players, 6200.0);
    assert_eq!(g.stage, Stage::Hill);
}

#[test]
fn a_tap_during_a_bumper_is_ignored() {
    let mut players = trio();
    let mut g = show_at(0, &mut players, 9, 6200.0);
    assert_eq!(tap(&mut g, &mut players, 100.0, 0, 0), Err(ActionError::Ignored));
}

#[test]
fn a_player_who_leaves_during_the_bumper_is_not_offered_in_the_vote_after_it() {
    let mut players = trio();
    let mut g = show_at(0, &mut players, 9, 6200.0);
    players[2] = Player::for_test(2, "Cem", false);
    tick(&mut g, &mut players, 6200.0);
    assert_eq!(g.sheets[&0].targets, vec![1]);
}

#[test]
fn a_guest_round_is_announced_after_its_film_and_starts_when_the_announcement_is_over() {
    let mut players = trio();
    let mut g = show_at(2, &mut players, 9, 6200.0);
    tick(&mut g, &mut players, 6200.0);
    let until = 6200.0 + g.cfg.announce_ms;
    assert_eq!(g.stage, Stage::Announce { ends_at: until });
    assert_eq!(phone(&g, &players, 0), PhoneScreen::Wait { title: "Gleich und Gleich".into(), text: Some("Schaut auf den Fernseher".into()) });
    let s = scene(&g, &players);
    assert_eq!(s.stage, KopfnussStage::Announce { title: "Gleich und Gleich".into(), game: GameKind::GleichUndGleich, ends_at: until });
    assert_eq!(tap(&mut g, &mut players, 6300.0, 0, 0), Err(ActionError::Ignored));
    tick(&mut g, &mut players, until - 100.0);
    assert!(matches!(g.stage, Stage::Announce { .. }));
    tick(&mut g, &mut players, until);
    assert_eq!(g.stage, Stage::Guest);
}

#[test]
fn a_guest_round_that_falls_out_is_not_announced() {
    // Kritzelei without the drawing board
    let mut players = trio();
    let mut g = show_at(1, &mut players, 9, 6200.0);
    tick(&mut g, &mut players, 6200.0);
    assert!(matches!(g.stage, Stage::Skipped { .. }), "{:?}", g.stage);
}

#[test]
fn an_announce_time_of_zero_announces_none() {
    let mut players = trio();
    let mut g = show_at(2, &mut players, 9, 6200.0);
    g.cfg.announce_ms = 0.0;
    tick(&mut g, &mut players, 6200.0);
    assert_eq!(g.stage, Stage::Guest);
}

#[test]
fn a_bumper_time_of_zero_plays_none() {
    let mut players = trio();
    let g = show_at(0, &mut players, 9, 0.0);
    assert!(matches!(g.stage, Stage::Pick { .. }));
}

#[test]
fn every_film_of_the_show_is_staged_into_the_app() {
    let script = include_str!("../../../scripts/stage-kopfnuss-bumpers.sh");
    let staged = script.lines().find(|l| l.starts_with("FILMS=(")).expect("the script lists its films");
    let words: Vec<&str> = staged.split(|c: char| !c.is_ascii_lowercase() && c != '-').collect();
    // Every step's film is looked for; one that is not made yet is skipped there, and the TV shows the step's name.
    for step in SHOW.iter() {
        assert!(words.contains(&step.film), "{} is not staged", step.film);
    }
}
