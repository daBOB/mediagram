use crate::protocol::{Action, ClientMsg, GameKind, GameLength, GameSpeed, PhoneScreen, QuizMode, ServerMsg, TvScene};
use crate::room::tests::{action, cfg, hello, room_with};
use crate::room::{ConnId, Room, RoomConfig};

const TV: ConnId = 9;

/// Ana leads, Ben sits beside her, the TV is on; every start counts three seconds down.
fn table() -> Room {
    let mut r = room_with(RoomConfig { start_countdown_ms: 3000.0, min_players: 2, ..cfg(8) });
    hello(&mut r, 1, "Ana", None);
    hello(&mut r, 2, "Ben", None);
    r.connect(TV, true);
    r.handle(TV, r#"{"t":"hello","role":"tv"}"#, 0.0);
    r
}

fn start(r: &mut Room, conn: ConnId, now: f64) -> bool {
    crate::room::tests::all_ready(r);
    let msg = ClientMsg::Action { action: Action::StartGame };
    r.handle(conn, &serde_json::to_string(&msg).unwrap(), now).is_empty()
}

/// When the lobby on `conn` says the game begins, if it counts down.
fn starts_at(r: &Room, conn: ConnId) -> Option<f64> {
    match r.view_for(conn, 0.0)? {
        ServerMsg::Phone { view } => match view.screen {
            PhoneScreen::Lobby { starts_at, .. } => starts_at,
            _ => None,
        },
        ServerMsg::Tv { view } => match view.scene {
            TvScene::Lobby { starts_at, .. } => starts_at,
            _ => None,
        },
        _ => None,
    }
}

#[test]
fn a_started_game_begins_after_the_countdown_every_screen_shows() {
    let mut r = table();
    assert_eq!(starts_at(&r, 1), None);
    assert!(start(&mut r, 1, 1000.0));
    assert!(!r.in_game(), "the lobby counts down first");
    for conn in [1, 2, TV] {
        assert_eq!(starts_at(&r, conn), Some(4000.0), "conn {conn}");
    }
    r.tick(3999.0);
    assert!(!r.in_game());
    r.tick(4000.0);
    assert!(r.in_game());
    assert_eq!(starts_at(&r, 1), None);
}

#[test]
fn nothing_about_the_game_changes_while_it_counts_down() {
    let mut r = table();
    start(&mut r, 1, 0.0);
    assert!(!start(&mut r, 1, 500.0), "it is started already");
    assert!(!action(&mut r, TV, Action::Configure { game: GameKind::Poster, quiz_mode: QuizMode::Mixed, speed: GameSpeed::Normal, length: GameLength::Normal, kids_only: false, show_hideouts: false }).is_empty());
    assert_eq!(starts_at(&r, 1), Some(3000.0), "the first start's time stands");
}

#[test]
fn back_to_the_lobby_calls_the_start_off() {
    let mut r = table();
    start(&mut r, 1, 0.0);
    assert!(action(&mut r, 1, Action::BackToLobby).is_empty());
    assert_eq!(starts_at(&r, 2), None);
    r.tick(5000.0);
    assert!(!r.in_game());
}

#[test]
fn a_table_that_can_no_longer_play_when_the_countdown_ends_stays_in_the_lobby() {
    let mut r = table();
    start(&mut r, 1, 0.0);
    r.disconnect(2, 100.0);
    r.tick(3000.0);
    assert!(!r.in_game(), "one player is too few");
    assert_eq!(starts_at(&r, 1), None);
}

#[test]
fn without_a_countdown_a_game_starts_at_once() {
    let mut r = room_with(cfg(8));
    hello(&mut r, 1, "Ana", None);
    assert!(start(&mut r, 1, 0.0));
    assert!(r.in_game());
}

fn raw(r: &mut Room, conn: ConnId, action: Action) -> bool {
    let msg = ClientMsg::Action { action };
    r.handle(conn, &serde_json::to_string(&msg).unwrap(), 0.0).is_empty()
}

fn unready(r: &Room, conn: ConnId) -> Vec<String> {
    match r.view_for(conn, 0.0) {
        Some(ServerMsg::Phone { view: crate::protocol::PhoneView { screen: PhoneScreen::Lobby { unready, can_start, .. }, .. } }) => {
            assert_eq!(can_start, conn == 1 && unready.is_empty(), "only the leader starts, once everyone is ready");
            unready
        }
        _ => panic!("no lobby"),
    }
}

#[test]
fn a_game_starts_only_once_everyone_but_the_leader_has_tapped_ready() {
    let mut r = room_with(cfg(8));
    hello(&mut r, 1, "Ana", None);
    hello(&mut r, 2, "Ben", None);
    hello(&mut r, 3, "Cem", None);
    assert_eq!(unready(&r, 1), ["Ben", "Cem"], "the leader's own start counts as theirs");
    assert!(!raw(&mut r, 1, Action::StartGame), "refused: Ben and Cem are not ready");
    assert!(raw(&mut r, 2, Action::SetReady { ready: true }));
    assert!(raw(&mut r, 3, Action::SetReady { ready: true }));
    assert!(raw(&mut r, 3, Action::SetReady { ready: false }), "a tap takes it back");
    assert_eq!(unready(&r, 2), ["Cem"]);
    assert!(raw(&mut r, 3, Action::SetReady { ready: true }));
    assert!(unready(&r, 1).is_empty());
    assert!(raw(&mut r, 1, Action::StartGame));
    assert!(r.in_game());
    assert!(r.players().iter().all(|p| !p.ready), "the next game asks again");
    assert!(!raw(&mut r, 2, Action::SetReady { ready: true }), "not during a game");
}

#[test]
fn the_leader_can_start_without_a_player_who_is_not_looking() {
    let mut r = room_with(cfg(8));
    hello(&mut r, 1, "Ana", None);
    hello(&mut r, 2, "Ben", None);
    hello(&mut r, 3, "Cem", None);
    assert!(raw(&mut r, 2, Action::SetReady { ready: true }));
    assert!(!raw(&mut r, 2, Action::StartAnyway), "only the leader decides");
    assert!(!raw(&mut r, 1, Action::StartGame), "Cem is not ready");
    assert!(raw(&mut r, 1, Action::StartAnyway));
    assert!(r.in_game());
}

#[test]
fn a_phone_that_sleeps_in_the_lobby_does_not_hold_the_start() {
    let mut r = room_with(cfg(8));
    hello(&mut r, 1, "Ana", None);
    hello(&mut r, 2, "Ben", None);
    hello(&mut r, 3, "Cem", None);
    assert!(raw(&mut r, 2, Action::SetReady { ready: true }));
    r.disconnect(3, 0.0);
    assert!(unready(&r, 1).is_empty());
    assert!(raw(&mut r, 1, Action::StartGame));
}
