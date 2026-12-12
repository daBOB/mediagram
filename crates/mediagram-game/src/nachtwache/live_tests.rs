use super::*;
use crate::nachtwache::cards::Edition;
use crate::protocol::NachtwacheStage;
use crate::room_seats::Player;

fn make_players(n: usize) -> Vec<Player> {
    (1..=n as u8)
        .map(|id| Player {
            id,
            name: format!("Spieler {id}"),
            color: "#8b5cf6",
            score: 0,
            avatar: None,
            conn: Some(id as u64),
            token: format!("tok-{id}"),
            left_at: None,
            ready: false,
        })
        .collect()
}

#[test]
fn leader_picks_edition_and_keys_stay_hidden_from_tv() {
    let mut players = make_players(3);
    let cfg = NachtwacheConfig { seed: Some(77), ..Default::default() };
    let mut game = NachtwacheGame::new(cfg, &players, 1000.0);

    // Initially in ChooseEdition stage
    let view = ViewCtx { now: 1000.0, players: &players, leader: Some(1) };
    let TvScene::Nachtwache { scene } = game.tv_scene(&view) else { panic!("expected Nachtwache scene") };
    assert_eq!(scene.stage, NachtwacheStage::ChooseEdition);
    // Keys must never leak to TV unless rack_exposed
    assert!(scene.seats.iter().all(|s| s.exposed_keys.is_none()));

    // Leader picks Blutnacht (index 1)
    let mut ctx = GameCtx { now: 1200.0, players: &mut players };
    game.on_action(&mut ctx, 1, &Action::Choose { index: 1, at: 1200.0 }).unwrap();

    let view2 = ViewCtx { now: 1600.0, players: &players, leader: Some(1) };
    let TvScene::Nachtwache { scene: s2 } = game.tv_scene(&view2) else { panic!() };
    assert_eq!(s2.edition, Edition::Adult);
    assert_eq!(s2.stage, NachtwacheStage::Playing);

    // Seat 0 phone sees its own private keys and roll options!
    let PhoneScreen::Nachtwache { phone } = game.phone_screen(&view2, 1) else { panic!() };
    assert_eq!(phone.edition, Edition::Adult);
    assert_eq!(phone.keys.iter().sum::<u8>(), 1);
    assert_eq!(phone.options.len(), 2); // 1 Würfel / 2 Würfel
}

#[test]
fn countdown_ticks_and_reaches_host_victory_at_zero() {
    let mut players = make_players(2);
    let mut cfg = NachtwacheConfig { seed: Some(13), skip_edition_pick: true, ..Default::default() };
    cfg.rules.total_secs = 10;
    let mut game = NachtwacheGame::new(cfg, &players, 0.0);

    // Tick 11 seconds -> clock hits 0 -> Host wins & ranking is emitted!
    let mut ctx = GameCtx { now: 11_000.0, players: &mut players };
    game.on_tick(&mut ctx);
    assert!(game.ranking(&players).is_some());
    let view = ViewCtx { now: 11_000.0, players: &players, leader: Some(1) };
    let TvScene::Nachtwache { scene } = game.tv_scene(&view) else { panic!() };
    assert_eq!(scene.stage, NachtwacheStage::Final);
    assert_eq!(scene.outcome, Some(GameOutcome::HostWon));
}
