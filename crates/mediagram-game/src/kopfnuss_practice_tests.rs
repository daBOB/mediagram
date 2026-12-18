use std::sync::Arc;

use crate::factory::Night;
use crate::general::{INSIDER, general_pack};
use crate::kopfnuss::tests::{night, phone, run_until, scene, settings, tap, tick, trio};
use crate::kopfnuss::{KopfnussGame, Stage};
use crate::kopfnuss_config::KopfnussConfig;
use crate::kopfnuss_supply::QuestionSupply;
use crate::protocol::{KopfnussStage, PhoneScreen, PowerPlay};
use crate::room_seats::Player;

/// The show without its announcements: these tests are about the practice round itself.
fn show(players: &mut [Player], night: &Night, practice_ms: f64) -> KopfnussGame {
    let cfg = KopfnussConfig { seed: Some(3), intro_ms: 0.0, bumper_ms: 6200.0, practice_ms, announce_ms: 0.0, ..KopfnussConfig::default() };
    let supply = QuestionSupply::new(Arc::new(general_pack()), vec![], Arc::default(), 0).split_insider(INSIDER.clone());
    KopfnussGame::new(cfg, supply, night.clone(), settings(), players, 0.0)
}

fn practising(g: &KopfnussGame) -> Option<u8> {
    match g.stage {
        Stage::Practice { index, .. } => Some(index),
        _ => None,
    }
}

#[test]
fn the_show_opens_with_the_practice_round_once_a_night() {
    let (mut players, tonight) = (trio(), night());
    assert_eq!(practising(&show(&mut players, &tonight, 10_000.0)), Some(0));
    let again = show(&mut players, &tonight, 10_000.0);
    assert!(matches!(again.stage, Stage::Bumper { step: 0, .. }), "{:?}", again.stage);
}

#[test]
fn the_power_plays_are_explained_before_the_practice_round() {
    let mut players = trio();
    let cfg = KopfnussConfig { seed: Some(3), intro_ms: 0.0, practice_ms: 10_000.0, ..KopfnussConfig::default() };
    let supply = QuestionSupply::new(Arc::new(general_pack()), vec![], Arc::default(), 0).split_insider(INSIDER.clone());
    let mut g = KopfnussGame::new(cfg, supply, night(), settings(), &mut players, 0.0);
    let Stage::Announce { at_least, practice: true, .. } = g.stage else { panic!("{:?}", g.stage) };
    assert_eq!(phone(&g, &players, 0), PhoneScreen::HowTo { title: "Power-Plays".into(), game: None, understood: false });
    let s = scene(&g, &players);
    assert!(matches!(s.stage, KopfnussStage::Announce { ref title, game: None, again: false, .. } if title == "Power-Plays"));
    assert_eq!(s.part, "Übungsrunde");
    (0..3).for_each(|p| tap(&mut g, &mut players, 100.0, p, 0).unwrap());
    tick(&mut g, &mut players, at_least);
    assert_eq!(practising(&g), Some(0));
}

#[test]
fn practice_ms_zero_skips_it() {
    let mut players = trio();
    let g = show(&mut players, &night(), 0.0);
    assert!(matches!(g.stage, Stage::Bumper { step: 0, .. }));
}

#[test]
fn the_practice_shows_all_five_in_order() {
    let mut players = trio();
    let mut g = show(&mut players, &night(), 10_000.0);
    let mut plays = Vec::new();
    let mut now = 0.0;
    while practising(&g).is_some() {
        let KopfnussStage::Practice { play, .. } = scene(&g, &players).stage else { panic!() };
        if plays.last() != Some(&play) {
            plays.push(play);
        }
        now += 100.0;
        tick(&mut g, &mut players, now);
    }
    assert_eq!(plays, PowerPlay::ALL);
    assert!(matches!(g.stage, Stage::Bumper { step: 0, .. }), "the show's first bumper follows");
}

#[test]
fn a_practice_answer_scores_nothing_and_marks_done() {
    let mut players = trio();
    let mut g = show(&mut players, &night(), 10_000.0);
    assert!(matches!(phone(&g, &players, 0), PhoneScreen::Choice { ref tricks, .. } if tricks.len() == 1));
    assert_eq!(tap(&mut g, &mut players, 500.0, 0, 2), Ok(()));
    assert!(players.iter().all(|p| p.score == 0));
    assert_eq!(phone(&g, &players, 0), PhoneScreen::Wait { title: "Geschafft!".into(), text: Some("Gleich kommt das nächste Power-Play.".into()) });
    let KopfnussStage::Practice { done, .. } = scene(&g, &players).stage else { panic!() };
    assert_eq!(done, vec![0]);
}

#[test]
fn the_practice_moves_on_when_everyone_is_done() {
    let mut players = trio();
    let mut g = show(&mut players, &night(), 10_000.0);
    for p in 0..3 {
        tap(&mut g, &mut players, 500.0, p, 0).unwrap();
    }
    run_until(&mut g, &mut players, 500.0, |g| practising(g) == Some(1));
    assert!(matches!(g.stage, Stage::Practice { ends_at, .. } if ends_at < 10_000.0 + 1000.0), "{:?}", g.stage);
}

#[test]
fn the_tv_names_the_play_and_its_move() {
    let mut players = trio();
    let g = show(&mut players, &night(), 10_000.0);
    let s = scene(&g, &players);
    assert_eq!(s.part, "Übungsrunde");
    let KopfnussStage::Practice { play, how, index, of, .. } = s.stage else { panic!() };
    assert_eq!((play, how.as_str(), index, of), (PowerPlay::Eiszeit, PowerPlay::Eiszeit.how(), 0, 5));
}

#[test]
fn the_practice_says_how_each_power_play_is_beaten_now() {
    assert!(PowerPlay::Eiszeit.how().contains("Tippe das Eis"), "ice is tapped, not rubbed");
    assert!(PowerPlay::Verschnuert.how().contains("eins nach dem anderen"), "one stroke cuts one rope");
    assert!(!PowerPlay::Eiszeit.hint().contains("Frost"), "the vote names ice");
}
