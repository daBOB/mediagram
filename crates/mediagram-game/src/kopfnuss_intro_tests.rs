use std::sync::Arc;

use crate::general::{INSIDER, general_pack};
use crate::kopfnuss::tests::{night, phone, scene, settings, tick, trio};
use crate::kopfnuss::{KopfnussGame, Stage};
use crate::kopfnuss_config::KopfnussConfig;
use crate::kopfnuss_supply::QuestionSupply;
use crate::protocol::{KopfnussStage, PhoneScreen};
use crate::room_seats::Player;

fn show(players: &mut [Player], intro_ms: f64) -> KopfnussGame {
    let cfg = KopfnussConfig { seed: Some(5), intro_ms, walk_ms: 4000.0, walk_hold_ms: 2500.0, ..KopfnussConfig::default() };
    let supply = QuestionSupply::new(Arc::new(general_pack()), vec![], Arc::default(), 0).split_insider(INSIDER.clone());
    KopfnussGame::new(cfg, supply, night(), settings(), players, 1000.0)
}

#[test]
fn the_show_opens_with_the_film_then_everyone_at_the_table_walks_in() {
    // Ben's phone is away when the show starts
    let mut players: Vec<Player> = (0..3).map(|i| Player::for_test(i, ["Ana", "Ben", "Cem"][i as usize], i != 1)).collect();
    let g = show(&mut players, 30_000.0);
    // the film runs 30 s from the start; two walk in, 4 s each, then all stand 2.5 s
    assert_eq!(g.stage, Stage::Intro { walk_from: 31_000.0, ends_at: 31_000.0 + 8000.0 + 2500.0 });
    let s = scene(&g, &players);
    assert_eq!(s.part, "Kopfnuss");
    assert_eq!(
        s.stage,
        KopfnussStage::Intro { film: "intro".into(), order: vec![0, 2], walk_from: 31_000.0, walk_ms: 4000.0, ends_at: 41_500.0 }
    );
    assert_eq!(phone(&g, &players, 0), PhoneScreen::Wait { title: "Kopfnuss".into(), text: Some("Schaut auf den Fernseher".into()) });
}

#[test]
fn after_the_walk_in_the_rounds_begin() {
    let mut players = trio();
    let mut g = show(&mut players, 30_000.0);
    let Stage::Intro { ends_at, .. } = g.stage else { panic!("{:?}", g.stage) };
    tick(&mut g, &mut players, ends_at - 1.0);
    assert!(matches!(g.stage, Stage::Intro { .. }), "the host never cuts a walk short: {:?}", g.stage);
    tick(&mut g, &mut players, ends_at);
    // the first show tonight: the power plays are explained next
    assert!(matches!(g.stage, Stage::Announce { practice: true, .. }), "{:?}", g.stage);
}

#[test]
fn intro_ms_zero_opens_without_it() {
    let mut players = trio();
    let g = show(&mut players, 0.0);
    assert!(matches!(g.stage, Stage::Announce { practice: true, .. }), "{:?}", g.stage);
}
