use std::sync::{Arc, Mutex};

use crate::game::{ActionError, Game, GameCtx, ViewCtx};
use crate::protocol::{Action, ClientMsg, PhoneScreen, PlayerId, Ranking, Role, ServerMsg, TvScene};
use crate::room::tests::{cfg, decode};
use crate::room::{ConnId, PAUSE_AFTER_MS, RESUME_MS, Room};
use crate::room_seats::Player;

/// Remembers the clock of every tick and tap it hears.
struct Clocked(Arc<Mutex<Vec<(&'static str, f64)>>>);

impl Game for Clocked {
    fn on_action(&mut self, ctx: &mut GameCtx, _: PlayerId, _: &Action) -> Result<(), ActionError> {
        self.0.lock().unwrap().push(("tap", ctx.now));
        Ok(())
    }
    fn on_tick(&mut self, ctx: &mut GameCtx) {
        self.0.lock().unwrap().push(("tick", ctx.now));
    }
    fn phone_screen(&self, _: &ViewCtx, _: PlayerId) -> PhoneScreen {
        PhoneScreen::Wait { title: "läuft".into(), text: None }
    }
    fn tv_scene(&self, _: &ViewCtx) -> TvScene {
        crate::room::tests::Idle.tv_scene(&ViewCtx { now: 0.0, players: &[], leader: None })
    }
    fn ranking(&self, _: &[Player]) -> Option<Ranking> {
        None
    }
}

type Heard = Arc<Mutex<Vec<(&'static str, f64)>>>;

fn send(r: &mut Room, conn: ConnId, msg: &ClientMsg, now: f64) {
    r.handle(conn, &serde_json::to_string(msg).unwrap(), now);
}

fn join(r: &mut Room, conn: ConnId, name: &str, token: Option<&str>, now: f64) -> String {
    r.connect(conn, false);
    let hello = ClientMsg::Hello { role: Role::Phone, name: Some(name.into()), token: token.map(Into::into), avatar: None, pad: None };
    let out = r.handle(conn, &serde_json::to_string(&hello).unwrap(), now);
    let ServerMsg::Welcome { token: Some(token), .. } = decode(&out[0].1) else { panic!("not seated") };
    token
}

fn act(r: &mut Room, conn: ConnId, action: Action, now: f64) {
    send(r, conn, &ClientMsg::Action { action }, now);
}

/// Ana (1, the leader) and Ben (2) play; returns the room, what the game heard and Ben's token.
fn table() -> (Room, Heard, String) {
    let heard: Heard = Arc::default();
    let h = heard.clone();
    let mut r = Room::new(cfg(8), Box::new(move |_, _| Box::new(Clocked(h.clone()))));
    join(&mut r, 1, "Ana", None, 0.0);
    let ben = join(&mut r, 2, "Ben", None, 0.0);
    act(&mut r, 2, Action::SetReady { ready: true }, 0.0);
    act(&mut r, 1, Action::StartGame, 0.0);
    assert!(r.in_game());
    (r, heard, ben)
}

fn last_tick(heard: &Heard) -> Option<f64> {
    heard.lock().unwrap().iter().rev().find(|(what, _)| *what == "tick").map(|&(_, t)| t)
}

fn phone_view(r: &Room, conn: ConnId, now: f64) -> crate::protocol::PhoneView {
    let Some(ServerMsg::Phone { view }) = r.view_for(conn, now) else { panic!("no phone view") };
    view
}

#[test]
fn a_phone_gone_for_a_moment_does_not_stop_the_game() {
    let (mut r, heard, ben) = table();
    r.disconnect(2, 1000.0);
    r.tick(1000.0 + PAUSE_AFTER_MS - 100.0);
    join(&mut r, 3, "Ben", Some(&ben), 1000.0 + PAUSE_AFTER_MS - 50.0);
    r.tick(5000.0);
    assert!(!r.paused());
    assert_eq!(last_tick(&heard), Some(5000.0));
}

#[test]
fn the_game_stands_while_a_phone_is_gone_and_goes_on_where_it_stopped() {
    let (mut r, heard, ben) = table();
    r.disconnect(2, 1000.0);
    let stop = 1000.0 + PAUSE_AFTER_MS;
    r.tick(stop - 1.0);
    r.tick(stop);
    assert!(r.paused());
    r.tick(60_000.0);
    assert_eq!(last_tick(&heard), Some(stop - 1.0), "no tick reaches the game while it waits");
    let view = phone_view(&r, 1, 60_000.0);
    let pause = view.pause.expect("Ana sees the pause");
    assert_eq!((pause.missing, pause.clock_at, pause.resumes_at), (vec!["Ben".to_string()], stop, None));

    join(&mut r, 3, "Ben", Some(&ben), 90_000.0);
    r.tick(90_000.0);
    assert_eq!(phone_view(&r, 1, 90_000.0).pause.and_then(|p| p.resumes_at), Some(90_000.0 + RESUME_MS));
    r.tick(90_000.0 + RESUME_MS);
    assert!(!r.paused());
    assert_eq!(last_tick(&heard), Some(stop), "the game's clock goes on from where it stood");
    r.tick(90_000.0 + RESUME_MS + 500.0);
    assert_eq!(last_tick(&heard), Some(stop + 500.0));
    assert_eq!(phone_view(&r, 1, 0.0).clock_shift, 90_000.0 + RESUME_MS - stop);
}

#[test]
fn only_the_leader_goes_on_without_someone_who_does_not_come_back() {
    let (mut r, heard, ben) = table();
    r.disconnect(2, 0.0);
    r.tick(PAUSE_AFTER_MS);
    act(&mut r, 2, Action::PlayOn, 4000.0); // Ben's socket is gone: nobody
    r.tick(10_000.0);
    assert!(r.paused());
    act(&mut r, 1, Action::PlayOn, 10_000.0);
    r.tick(10_000.0 + RESUME_MS);
    assert!(!r.paused(), "it went on without Ben");
    r.tick(20_000.0);
    assert!(!r.paused(), "and does not wait for him again");
    // Ben comes back, plays, and his next drop stops the game again
    join(&mut r, 3, "Ben", Some(&ben), 21_000.0);
    r.tick(21_000.0);
    r.disconnect(3, 22_000.0);
    r.tick(22_000.0 + PAUSE_AFTER_MS);
    assert!(r.paused());
    assert!(heard.lock().unwrap().iter().all(|(what, _)| *what == "tick"));
}

#[test]
fn a_tap_still_on_its_way_when_the_pause_begins_counts_when_the_game_stopped() {
    let (mut r, heard, _) = table();
    r.disconnect(2, 0.0);
    r.tick(PAUSE_AFTER_MS);
    assert!(r.paused());
    act(&mut r, 1, Action::Choose { index: 0, at: PAUSE_AFTER_MS }, 4000.0);
    assert!(heard.lock().unwrap().contains(&("tap", PAUSE_AFTER_MS)), "not lost, and no time won");
}

#[test]
fn an_absence_counts_on_the_games_clock_and_the_lobby_gets_it_back_on_the_hosts() {
    let (mut r, _, _) = table();
    r.disconnect(2, 0.0);
    r.tick(PAUSE_AFTER_MS);
    act(&mut r, 1, Action::PlayOn, 50_000.0);
    r.tick(50_000.0 + RESUME_MS);
    assert_eq!(r.players()[1].left_at, Some(0.0));
    r.back_to_lobby();
    assert_eq!(r.players()[1].left_at, Some(50_000.0 + RESUME_MS - PAUSE_AFTER_MS), "back on the host's clock");
}
