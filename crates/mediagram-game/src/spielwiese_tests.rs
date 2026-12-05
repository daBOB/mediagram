use super::*;
use crate::protocol::{Minigame, PadKind, SpielwieseScene};
use rand::SeedableRng;

fn players(n: u8) -> Vec<Player> {
    (0..n).map(|i| Player::for_test(i, ["Ana", "Bo", "Cem", "Dana"][usize::from(i)], true)).collect()
}

fn game(ps: &[Player]) -> SpielwieseGame {
    SpielwieseGame::new_with(ps, 0.0, StdRng::seed_from_u64(7))
}

fn tick(g: &mut SpielwieseGame, ps: &mut [Player], now: f64) {
    g.on_tick(&mut GameCtx { now, players: ps });
}

fn stage(g: &SpielwieseGame, ps: &[Player]) -> SpielwieseStage {
    let TvScene::Spielwiese { scene: SpielwieseScene { stage, .. } } = g.tv_scene(&ViewCtx { now: 0.0, players: ps, leader: Some(0) }) else { panic!("not Spielwiese") };
    stage
}

fn screen(g: &SpielwieseGame, ps: &[Player], id: PlayerId) -> PhoneScreen {
    g.phone_screen(&ViewCtx { now: 0.0, players: ps, leader: Some(0) }, id)
}

fn result(g: &mut SpielwieseGame, ps: &mut [Player], now: f64, round: u32, order: Vec<Vec<PlayerId>>) -> Result<(), ActionError> {
    g.on_tv(&mut GameCtx { now, players: ps }, &Action::MinigameResult { round, order })
}

/// Ticks through intro (and calibration, if due) until `round` plays; returns its `ends_at`.
fn to_play(g: &mut SpielwieseGame, ps: &mut [Player], now: &mut f64, round: u32) -> f64 {
    for _ in 0..40 {
        match stage(g, ps) {
            SpielwieseStage::Play { round: r, ends_at, .. } if r == round => return ends_at,
            _ => {
                *now += 21_000.0;
                tick(g, ps, *now);
            }
        }
    }
    panic!("round {round} never played");
}

/// Plays every round to its end with `order` as each result.
fn run(g: &mut SpielwieseGame, ps: &mut [Player], order: &[Vec<PlayerId>]) {
    let mut now = 0.0;
    for round in 0..4 {
        let ends_at = to_play(g, ps, &mut now, round);
        now = ends_at;
        result(g, ps, now, round, order.to_vec()).unwrap();
    }
    tick(g, ps, now + 8_000.0);
}

#[test]
fn rounds_run_in_order() {
    let mut ps = players(2);
    let mut g = game(&ps);
    assert!(matches!(stage(&g, &ps), SpielwieseStage::Intro { until } if until == 5_000.0));
    let mut now = 0.0;
    let mut seen = Vec::new();
    for round in 0..4 {
        let ends_at = to_play(&mut g, &mut ps, &mut now, round);
        let SpielwieseStage::Play { minigame, .. } = stage(&g, &ps) else { panic!() };
        seen.push(minigame);
        now = ends_at;
        result(&mut g, &mut ps, now, round, vec![vec![0], vec![1]]).unwrap();
    }
    assert_eq!(seen, [Minigame::Wiesenlauf, Minigame::Kraehenschreck, Minigame::Hufeisen, Minigame::Seifenkiste]);
}

#[test]
fn only_kraehenschreck_calibrates() {
    let mut ps = players(2);
    let mut g = game(&ps);
    tick(&mut g, &mut ps, 5_000.0);
    let SpielwieseStage::Play { starts_at, ends_at, .. } = stage(&g, &ps) else { panic!("Wiesenlauf plays at once") };
    assert_eq!((starts_at, ends_at), (8_000.0, 53_000.0));
    assert!(g.takes_pads());
    result(&mut g, &mut ps, 53_000.0, 0, vec![vec![0]]).unwrap();
    tick(&mut g, &mut ps, 61_000.0);
    assert!(matches!(stage(&g, &ps), SpielwieseStage::Calibrate { round: 1, until, .. } if until == 81_000.0));
    assert_eq!(screen(&g, &ps, 0), PhoneScreen::Pad { pad: PadKind::Aim, calibrate: true, title: "Zielen einrichten".into() });
}

#[test]
fn calibrate_ends_when_everyone_is_ready() {
    let mut ps = players(2);
    let mut g = game(&ps);
    tick(&mut g, &mut ps, 5_000.0);
    result(&mut g, &mut ps, 53_000.0, 0, vec![]).unwrap();
    tick(&mut g, &mut ps, 61_000.0);
    g.on_action(&mut GameCtx { now: 62_000.0, players: &mut ps }, 0, &Action::PadReady).unwrap();
    assert!(matches!(screen(&g, &ps, 0), PhoneScreen::Wait { .. }), "a ready phone waits");
    tick(&mut g, &mut ps, 62_000.0);
    assert!(matches!(stage(&g, &ps), SpielwieseStage::Calibrate { .. }));
    g.on_action(&mut GameCtx { now: 63_000.0, players: &mut ps }, 1, &Action::PadReady).unwrap();
    tick(&mut g, &mut ps, 63_000.0);
    assert!(matches!(stage(&g, &ps), SpielwieseStage::Play { round: 1, starts_at, .. } if starts_at == 66_000.0));
}

#[test]
fn calibrate_ends_after_20_s() {
    let mut ps = players(2);
    let mut g = game(&ps);
    tick(&mut g, &mut ps, 5_000.0);
    result(&mut g, &mut ps, 53_000.0, 0, vec![]).unwrap();
    tick(&mut g, &mut ps, 61_000.0);
    tick(&mut g, &mut ps, 80_999.0);
    assert!(matches!(stage(&g, &ps), SpielwieseStage::Calibrate { .. }));
    tick(&mut g, &mut ps, 81_000.0);
    assert!(matches!(stage(&g, &ps), SpielwieseStage::Play { round: 1, .. }));
}

fn gained_after(order: Vec<Vec<PlayerId>>) -> Vec<i32> {
    let mut ps = players(4);
    let mut g = game(&ps);
    tick(&mut g, &mut ps, 5_000.0);
    result(&mut g, &mut ps, 53_000.0, 0, order).unwrap();
    ps.iter().map(|p| p.score).collect()
}

#[test]
fn points_are_3_2_1() {
    assert_eq!(gained_after(vec![vec![0], vec![1], vec![2], vec![3]]), [3, 2, 1, 0]);
}

#[test]
fn a_shared_first_place_gets_3_each_and_the_next_is_third() {
    let mut ps = players(3);
    let mut g = game(&ps);
    tick(&mut g, &mut ps, 5_000.0);
    result(&mut g, &mut ps, 53_000.0, 0, vec![vec![0, 1], vec![2]]).unwrap();
    assert_eq!(ps.iter().map(|p| p.score).collect::<Vec<_>>(), [3, 3, 1]);
    assert_eq!(screen(&g, &ps, 2), PhoneScreen::Wait { title: "Platz 3 · +1 Punkt".into(), text: Some("Wiesenlauf".into()) });
}

#[test]
fn a_result_names_each_player_once() {
    let mut ps = players(2);
    let mut g = game(&ps);
    tick(&mut g, &mut ps, 5_000.0);
    result(&mut g, &mut ps, 53_000.0, 0, vec![vec![0], vec![0, 99], vec![1]]).unwrap();
    assert_eq!(ps.iter().map(|p| p.score).collect::<Vec<_>>(), [3, 2]);
    assert!(matches!(stage(&g, &ps), SpielwieseStage::Result { order, .. } if order == vec![vec![0], vec![1]]));
    assert_eq!(screen(&g, &ps, 1), PhoneScreen::Wait { title: "Platz 2 · +2 Punkte".into(), text: Some("Wiesenlauf".into()) });
}

#[test]
fn a_player_named_twice_in_one_group_counts_once() {
    let mut ps = players(2);
    let mut g = game(&ps);
    tick(&mut g, &mut ps, 5_000.0);
    result(&mut g, &mut ps, 53_000.0, 0, vec![vec![0, 0], vec![1]]).unwrap();
    assert_eq!(ps.iter().map(|p| p.score).collect::<Vec<_>>(), [3, 2]);
    assert!(matches!(stage(&g, &ps), SpielwieseStage::Result { order, .. } if order == vec![vec![0], vec![1]]));
}

#[test]
fn a_late_or_wrong_round_result_is_ignored() {
    let mut ps = players(2);
    let mut g = game(&ps);
    tick(&mut g, &mut ps, 5_000.0);
    assert!(result(&mut g, &mut ps, 52_999.0, 0, vec![vec![0]]).is_err(), "before the minigame ended");
    assert!(result(&mut g, &mut ps, 53_000.0, 1, vec![vec![0]]).is_err(), "another round");
    assert_eq!(ps[0].score, 0);
    result(&mut g, &mut ps, 53_000.0, 0, vec![vec![0]]).unwrap();
    assert!(result(&mut g, &mut ps, 53_001.0, 0, vec![vec![1]]).is_err(), "twice");
    assert_eq!(ps.iter().map(|p| p.score).collect::<Vec<_>>(), [3, 0]);
}

#[test]
fn no_result_scores_nothing_after_5_s() {
    let mut ps = players(2);
    let mut g = game(&ps);
    tick(&mut g, &mut ps, 5_000.0);
    tick(&mut g, &mut ps, 57_999.0);
    assert!(matches!(stage(&g, &ps), SpielwieseStage::Play { .. }));
    tick(&mut g, &mut ps, 58_000.0);
    assert!(matches!(stage(&g, &ps), SpielwieseStage::Result { order, gained, .. } if order.is_empty() && gained.is_empty()));
    assert_eq!(ps.iter().map(|p| p.score).collect::<Vec<_>>(), [0, 0]);
}

#[test]
fn final_ranks_by_points() {
    let mut ps = players(3);
    let mut g = game(&ps);
    assert!(g.ranking(&ps).is_none());
    run(&mut g, &mut ps, &[vec![1], vec![2], vec![0]]);
    assert!(matches!(stage(&g, &ps), SpielwieseStage::Final));
    assert!(!g.takes_pads());
    let ranking = g.ranking(&ps).expect("a finished game ranks");
    assert_eq!([1, 2, 0].map(|id| ranking.place_of(id)), [Some(1), Some(2), Some(3)]);
}

#[test]
fn the_stage_travels_as_tagged_json() {
    let play = SpielwieseStage::Play { round: 1, minigame: Minigame::Kraehenschreck, seed: 9, starts_at: 1.0, ends_at: 2.0 };
    assert_eq!(
        serde_json::to_string(&play).unwrap(),
        r#"{"stage":"play","round":1,"minigame":"kraehenschreck","seed":9,"starts_at":1.0,"ends_at":2.0}"#
    );
    assert_eq!(serde_json::from_str::<SpielwieseStage>(&serde_json::to_string(&play).unwrap()).unwrap(), play);
    let done = SpielwieseStage::Result { round: 0, minigame: Minigame::Wiesenlauf, order: vec![vec![1, 2]], gained: vec![(1, 3), (2, 3)], until: 8.0 };
    let json = serde_json::to_string(&done).unwrap();
    assert_eq!(json, r#"{"stage":"result","round":0,"minigame":"wiesenlauf","order":[[1,2]],"gained":[[1,3],[2,3]],"until":8.0}"#);
    assert_eq!(serde_json::from_str::<SpielwieseStage>(&json).unwrap(), done);
}
