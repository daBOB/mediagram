use std::collections::BTreeMap;

use crate::buzz_round::tests::picture;
use crate::buzz_round::{BuzzRoundConfig, BuzzRoundGame};
use crate::game::{Game, ViewCtx};
use crate::kopfnuss::Stage;
use crate::kopfnuss::tests::{phone, scene, show_at, trio};
use crate::kopfnuss_guest::Guest;
use crate::kopfnuss_show::Pays;
use crate::protocol::{GameKind, KopfnussStage, PhoneScreen, ShowRow, TvScene};

#[test]
fn the_tv_wraps_the_guests_scene() {
    let mut players = trio();
    let mut g = show_at(0, &mut players, 9, 0.0);
    g.step = 11;
    let game = BuzzRoundGame::new(BuzzRoundConfig::default(), "Eulenspiegel", vec![picture("a", "Mitgift")], &players, 0.0);
    g.guest = Some(Guest { game: Box::new(game), kind: GameKind::Eulenspiegel, pays: Pays::Own, before: BTreeMap::new(), board_away_since: None });
    g.stage = Stage::Guest;
    let KopfnussStage::Guest { scene: inner } = scene(&g, &players).stage else { panic!("not a guest") };
    assert!(matches!(*inner, TvScene::BuzzRound { ref scene } if scene.title == "Eulenspiegel"));
    let view = ViewCtx { now: 0.0, players: &players, leader: None };
    assert!(matches!(g.phone_screen(&view, 1), PhoneScreen::Choice { .. }), "the guest's own buzzer");
}

#[test]
fn standings_show_place_gain_and_total() {
    let mut players = trio();
    let mut g = show_at(0, &mut players, 9, 0.0);
    g.step = 6;
    g.rows = vec![ShowRow { player: 1, place: Some(1), gained: 3000, total: 4200 }];
    g.stage = Stage::Standings { ends_at: 8000.0 };
    assert_eq!(scene(&g, &players).stage, KopfnussStage::Standings { title: "Spruchreif".into(), rows: g.rows.clone(), ends_at: 8000.0 });
}

#[test]
fn phones_wait_through_standings_and_skips() {
    let mut players = trio();
    players[2].score = 700;
    let mut g = show_at(0, &mut players, 9, 0.0);
    g.step = 9;
    g.rows = vec![ShowRow { player: 1, place: Some(1), gained: 3000, total: 4200 }];
    g.stage = Stage::Standings { ends_at: 8000.0 };
    assert_eq!(phone(&g, &players, 1), PhoneScreen::Wait { title: "Zwischenstand".into(), text: Some("+3000 · 4200 Punkte".into()) });
    assert_eq!(phone(&g, &players, 2), PhoneScreen::Wait { title: "Zwischenstand".into(), text: Some("700 Punkte".into()) });
    g.skip_reason = "Dafür braucht es drei Spieler.".into();
    g.stage = Stage::Skipped { ends_at: 4000.0 };
    assert_eq!(
        phone(&g, &players, 1),
        PhoneScreen::Wait { title: "Letztes Wort fällt aus".into(), text: Some("Dafür braucht es drei Spieler.".into()) }
    );
    assert_eq!(
        scene(&g, &players).stage,
        KopfnussStage::Skipped { title: "Letztes Wort".into(), reason: "Dafür braucht es drei Spieler.".into(), ends_at: 4000.0 }
    );
}
