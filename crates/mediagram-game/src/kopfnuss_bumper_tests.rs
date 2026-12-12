use super::*;
use crate::kopfnuss_show::SHOW;
use crate::room_seats::Player;
use crate::game::{ActionError, Game, ViewCtx};
use crate::kopfnuss::tests::{phone, scene, show_at, tap, tick, trio};
use crate::protocol::{GameKind, KopfnussStage, PhoneScreen, TvScene};

/// The film is over at `now`: everyone taps "Verstanden" and the announcement ends as soon as it may.
fn through_the_announcement(g: &mut crate::kopfnuss::KopfnussGame, players: &mut [Player], now: f64) -> f64 {
    tick(g, players, now);
    let Stage::Announce { at_least, .. } = g.stage else { panic!("no announcement: {:?}", g.stage) };
    for p in 0..players.len() as u8 {
        tap(g, players, now + 100.0, p, 0).unwrap();
    }
    tick(g, players, at_least);
    at_least
}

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
    let now = through_the_announcement(&mut g, &mut players, 6200.0);
    assert_eq!(g.stage, Stage::Pick { closes_at: now + g.cfg.pick_ms });
}

#[test]
fn gipfelsturm_starts_only_when_its_bumper_is_over() {
    let mut players = trio();
    let mut g = show_at(14, &mut players, 9, 6200.0);
    assert_eq!(g.stage, Stage::Bumper { step: 14, ends_at: 6200.0 });
    let TvScene::Kopfnuss { scene } = g.tv_scene(&ViewCtx { now: 0.0, players: &players, leader: None }) else { panic!() };
    assert_eq!(scene.stage, KopfnussStage::Bumper { film: "climb".into(), title: "Gipfelsturm".into(), ends_at: 6200.0 });
    through_the_announcement(&mut g, &mut players, 6200.0);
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
    through_the_announcement(&mut g, &mut players, 6200.0);
    assert_eq!(g.sheets[&0].targets, vec![1]);
}

#[test]
fn a_guest_round_is_announced_after_its_film_and_starts_once_everyone_has_read_how_it_goes() {
    let mut players = trio();
    let mut g = show_at(2, &mut players, 9, 6200.0);
    tick(&mut g, &mut players, 6200.0);
    let (at_least, until) = (6200.0 + g.cfg.announce_ms, 6200.0 + g.cfg.announce_max_ms);
    assert_eq!(g.stage, Stage::Announce { at_least, ends_at: until, practice: false });
    let how = |understood| PhoneScreen::HowTo { title: "Gleich und Gleich".into(), game: Some(GameKind::GleichUndGleich), understood };
    assert_eq!(phone(&g, &players, 0), how(false));
    tap(&mut g, &mut players, 6300.0, 0, 0).unwrap();
    tap(&mut g, &mut players, 6400.0, 1, 0).unwrap();
    assert_eq!(phone(&g, &players, 0), how(true));
    let s = scene(&g, &players);
    let announce = |understood| KopfnussStage::Announce {
        title: "Gleich und Gleich".into(),
        game: Some(GameKind::GleichUndGleich),
        again: false,
        understood,
        at_least,
        ends_at: until,
    };
    assert_eq!(s.stage, announce(vec![0, 1]));
    tick(&mut g, &mut players, at_least);
    assert!(matches!(g.stage, Stage::Announce { .. }), "Cem is still reading");
    tap(&mut g, &mut players, at_least + 500.0, 2, 0).unwrap();
    tick(&mut g, &mut players, at_least + 550.0);
    assert_eq!(g.stage, Stage::Guest);
}

#[test]
fn an_announcement_never_ends_before_the_host_has_had_his_word_nor_waits_for_a_phone_for_ever() {
    let mut players = trio();
    let mut g = show_at(5, &mut players, 9, 6200.0);
    tick(&mut g, &mut players, 6200.0);
    let Stage::Announce { at_least, ends_at, .. } = g.stage else { panic!("{:?}", g.stage) };
    assert_eq!(phone(&g, &players, 0), PhoneScreen::HowTo { title: "Stammpublikum".into(), game: None, understood: false });
    (0..3).for_each(|p| tap(&mut g, &mut players, 6300.0, p, 0).unwrap());
    tick(&mut g, &mut players, at_least - 50.0);
    assert!(matches!(g.stage, Stage::Announce { .. }), "everyone read it fast, but he is still speaking");
    let mut g = show_at(5, &mut players, 9, 6200.0);
    tick(&mut g, &mut players, 6200.0);
    tick(&mut g, &mut players, ends_at - 50.0);
    assert!(matches!(g.stage, Stage::Announce { .. }));
    tick(&mut g, &mut players, ends_at);
    assert!(matches!(g.stage, Stage::Pick { .. }), "nobody tapped, and the show goes on: {:?}", g.stage);
}

#[test]
fn the_second_round_of_qual_der_wahl_is_announced_as_coming_again() {
    let mut players = trio();
    for (step, again) in [(0, false), (3, true)] {
        let mut g = show_at(step, &mut players, 9, 6200.0);
        tick(&mut g, &mut players, 6200.0);
        let KopfnussStage::Announce { title, again: was, .. } = scene(&g, &players).stage else { panic!() };
        assert_eq!((title.as_str(), was), ("Qual der Wahl", again));
    }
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
