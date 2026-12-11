use crate::game::{Game, GameCtx, ViewCtx};
use crate::kopfnuss::Stage;
use crate::kopfnuss::tests::{phone, run_until, scene, show_at, tick, trio};
use crate::protocol::{KopfnussStage, PhoneScreen, TvScene};
use crate::room_seats::Player;

fn duo() -> Vec<Player> {
    trio().into_iter().take(2).collect()
}

fn standings(g: &crate::kopfnuss::KopfnussGame) -> bool {
    matches!(g.stage, Stage::Standings { .. })
}

#[test]
fn a_guest_round_plays_on_the_phones_and_pays_by_place() {
    let mut players = trio();
    for (p, score) in players.iter_mut().zip([100, 200, 300]) {
        p.score = score;
    }
    let mut g = show_at(6, &mut players, 9, 0.0);
    assert_eq!(g.stage, Stage::Guest);
    assert!(players.iter().all(|p| p.score == 0), "the round counts its own points from 0");
    assert!(matches!(scene(&g, &players).stage, KopfnussStage::Guest { ref scene } if matches!(**scene, TvScene::Quiz { .. })));
    // Ben got a question right in the round.
    players[1].score = 1000;
    run_until(&mut g, &mut players, 0.0, standings);
    let scores: Vec<i32> = players.iter().map(|p| p.score).collect();
    assert_eq!(scores, [100 + 500, 200 + 3000, 300 + 500]);
    assert_eq!(g.rows[0].player, 1);
}

#[test]
fn a_paid_out_guest_round_closes_its_questions_for_the_admin() {
    let mut players = trio();
    let mut g = show_at(6, &mut players, 9, 0.0);
    run_until(&mut g, &mut players, 0.0, standings);
    let booked = g.take_booked();
    use crate::points_book::Booked;
    assert!(booked.iter().any(|b| matches!(b, Booked::Question(_))), "the guest quiz's questions reach the room");
    let close = booked.iter().position(|b| *b == Booked::Close).expect("paying out closes them");
    assert!(booked[close + 1..].iter().all(|b| *b != Booked::Close));
}

#[test]
fn the_grip_keeps_showing_the_show_total_through_a_guest_round() {
    let mut players = trio();
    players[0].score = 2400;
    let mut g = show_at(2, &mut players, 9, 0.0);
    assert_eq!((players[0].score, g.grip_points(0)), (0, Some(2400)), "the round counts from 0, the grip does not");
    run_until(&mut g, &mut players, 0.0, standings);
    assert_eq!(g.grip_points(0), None, "after the round the room's score is the total again");
}

#[test]
fn a_guest_cannot_overwrite_the_show_totals() {
    let mut players = trio();
    players[0].score = 5000;
    let mut g = show_at(2, &mut players, 9, 0.0);
    run_until(&mut g, &mut players, 0.0, standings);
    let row = g.rows.iter().find(|r| r.player == 0).unwrap();
    assert_eq!((row.place, players[0].score), (None, 5000 + row.gained));
}

#[test]
fn gleich_und_gleich_plays_one_set() {
    let mut players = trio();
    let g = show_at(2, &mut players, 9, 0.0);
    let KopfnussStage::Guest { scene: inner } = scene(&g, &players).stage else { panic!() };
    assert!(matches!(*inner, TvScene::TapSet { ref scene } if scene.rounds == 1));
}

#[test]
fn kritzelei_without_the_board_is_skipped() {
    let mut players = trio();
    let mut g = show_at(1, &mut players, 9, 0.0);
    assert_eq!((g.stage, g.skip_reason.as_str()), (Stage::Skipped { ends_at: 4000.0 }, "Das Zeichenbrett ist nicht da."));
    assert!(matches!(scene(&g, &players).stage, KopfnussStage::Skipped { ref title, .. } if title == "Kritzelei"));
    tick(&mut g, &mut players, 4000.0);
    assert_eq!((g.step, g.stage), (2, Stage::Guest), "Gleich und Gleich follows");
}

#[test]
fn letztes_wort_with_two_players_is_skipped() {
    let mut players = duo();
    let g = show_at(9, &mut players, 9, 0.0);
    assert_eq!(g.skip_reason, "Dafür braucht es drei Spieler.");
}

#[test]
fn poster_raten_and_preisfrage_without_material_are_skipped() {
    let mut players = trio();
    assert_eq!(show_at(7, &mut players, 9, 0.0).skip_reason, "Heute Abend gibt es keine Plakate.");
    assert_eq!(show_at(10, &mut players, 9, 0.0).skip_reason, "Heute Abend gibt es keine Artikel.");
}

#[test]
fn a_board_away_for_a_minute_ends_kritzelei() {
    let mut players = trio();
    let mut g = show_at(0, &mut players, 9, 0.0);
    g.on_board_presence(0.0, true);
    g.step = 1;
    g.enter_step(&mut players, 0.0);
    assert_eq!(g.stage, Stage::Guest);
    let view = ViewCtx { now: 0.0, players: &players, leader: None };
    let shown = format!("{:?}", g.board_screen(&view));
    assert_eq!(shown, format!("{:?}", g.guest.as_ref().unwrap().game.board_screen(&view)), "the board is the guest's");
    g.on_board_presence(1000.0, false);
    tick(&mut g, &mut players, 60_999.0);
    assert_eq!(g.stage, Stage::Guest);
    tick(&mut g, &mut players, 61_000.0);
    assert!(standings(&g), "{:?}", g.stage);
}

#[test]
fn the_drawing_reaches_the_room_through_the_show() {
    let mut players = trio();
    let mut g = show_at(0, &mut players, 9, 0.0);
    g.on_board_presence(0.0, true);
    g.step = 1;
    g.enter_step(&mut players, 0.0);
    let ours = g.drawing().map(|(turn, ops)| (turn, ops.len()));
    let theirs = g.guest.as_ref().unwrap().game.drawing().map(|(turn, ops)| (turn, ops.len()));
    assert_eq!(ours, theirs);
}

#[test]
fn a_guest_round_with_every_phone_away_still_ends() {
    let mut players = trio();
    let mut g = show_at(6, &mut players, 9, 0.0);
    for p in &mut players {
        *p = Player::for_test(p.id, &p.name.clone(), false);
    }
    run_until(&mut g, &mut players, 0.0, standings);
}

#[test]
fn a_player_who_joins_during_a_guest_round_keeps_a_total() {
    let mut players = trio();
    let mut g = show_at(6, &mut players, 9, 0.0);
    players.push(Player::for_test(7, "Dina", true));
    run_until(&mut g, &mut players, 0.0, standings);
    assert_eq!(players[3].score, 0);
    assert!(g.rows.iter().all(|r| r.player != 7));
    assert!(matches!(phone(&g, &players, 7), PhoneScreen::Wait { ref text, .. } if text.as_deref() == Some("0 Punkte")));
}

#[test]
fn the_whole_show_runs_every_step_in_order_to_the_ceremony() {
    let mut players = duo();
    let mut g = show_at(0, &mut players, 9, 6200.0);
    let mut steps = vec![0];
    let mut now = 0.0;
    for _ in 0..60_000 {
        if g.stage == Stage::Final {
            break;
        }
        now += 100.0;
        g.on_tick(&mut GameCtx { now, players: &mut players });
        if g.stage == Stage::Hill {
            // The hill has no clock and ends only on the top, so the first player buzzes and is right every time.
            let (ana, tap) = (players[0].id, crate::protocol::Action::Choose { index: 0, at: now });
            let _ = g.on_action(&mut GameCtx { now, players: &mut players }, ana, &tap);
        }
        if let Stage::Bumper { step, .. } = g.stage
            && steps.last() != Some(&step)
        {
            steps.push(step);
        }
    }
    assert_eq!(g.stage, Stage::Final, "stuck in {:?} at step {}", g.stage, g.step);
    assert_eq!(steps, (0..14).collect::<Vec<_>>());
}

#[test]
fn a_board_that_leaves_during_another_guest_round_ends_nothing() {
    let mut players = trio();
    let mut g = show_at(0, &mut players, 9, 0.0);
    g.on_board_presence(0.0, true);
    g.step = 6;
    g.enter_step(&mut players, 0.0);
    assert_eq!(g.stage, Stage::Guest);
    g.on_board_presence(1000.0, false);
    tick(&mut g, &mut players, 61_000.0);
    assert_eq!(g.stage, Stage::Guest, "Spruchreif plays on without the board");
}

#[test]
fn a_player_who_joins_during_a_guest_round_waits_for_the_next_step() {
    let mut players = trio();
    let mut g = show_at(6, &mut players, 9, 0.0);
    players.push(Player::for_test(7, "Dina", true));
    let seated = g.seats().expect("a guest round seats who was there");
    assert!(seated.contains(&0) && !seated.contains(&7), "{seated:?}");
    run_until(&mut g, &mut players, 0.0, standings);
    assert_eq!(g.seats(), None, "after the round everyone is seated again");
}
