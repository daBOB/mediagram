use super::sketch::{flushed, start, tv_hello};
use super::tests::{decode, hello};
use super::*;
use crate::game::{ActionError, ViewCtx};
use crate::protocol::{PhoneScreen, TvScene};
use crate::room_loop::{Event, room_loop};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use tokio::sync::mpsc;

/// Idle in every way except that it asks for pad frames.
struct PadGame(Arc<AtomicBool>);
impl Game for PadGame {
    fn on_action(&mut self, _: &mut GameCtx, _: PlayerId, _: &Action) -> Result<(), ActionError> {
        Ok(())
    }
    fn on_tick(&mut self, _: &mut GameCtx) {}
    fn phone_screen(&self, _: &ViewCtx, _: PlayerId) -> PhoneScreen {
        PhoneScreen::Wait { title: self.0.load(Ordering::SeqCst).to_string(), text: None }
    }
    fn tv_scene(&self, ctx: &ViewCtx) -> TvScene {
        super::tests::Idle.tv_scene(ctx)
    }
    fn ranking(&self, _: &[crate::room_seats::Player]) -> Option<crate::protocol::Ranking> {
        None
    }
    fn takes_pads(&self) -> bool {
        true
    }
}

fn pad_room() -> Room {
    Room::new(super::tests::cfg(8), Box::new(|_, _| Box::new(PadGame(Arc::default()))))
}

fn pad_frame() -> String {
    serde_json::to_string(&ClientMsg::Pad { seq: 1, at: 5.0, x: 0.5, y: -0.5, buttons: 1, throw: None }).unwrap()
}

/// A running pad game: phones 10 (Ana) and 12 (Ben), TVs 11 and 13.
fn running() -> Room {
    let mut r = pad_room();
    start(&mut r);
    hello(&mut r, 12, "Ben", None);
    tv_hello(&mut r, 13);
    r
}

#[test]
fn a_pad_from_a_seated_phone_reaches_every_tv_and_nobody_else() {
    let mut r = running();
    let out = r.handle(12, &pad_frame(), 1.0);
    let mut to: Vec<_> = out.iter().map(|(c, _)| *c).collect();
    to.sort();
    assert_eq!(to, vec![11, 13]);
    for (_, json) in &out {
        assert!(matches!(decode(json), ServerMsg::Pad { player: 1, seq: 1, .. }));
    }
}

#[test]
fn a_pad_is_a_relay() {
    let mut r = running();
    assert!(matches!(r.handle_frame(10, &pad_frame(), 1.0), Handled::Relay(_)));
    assert!(matches!(r.handle_frame(10, r#"{"t":"ping","t0":1.0}"#, 1.0), Handled::Reply(_)));
}

#[test]
fn a_pad_is_dropped_without_a_game_that_takes_pads() {
    let mut lobby = pad_room();
    hello(&mut lobby, 10, "Ana", None);
    tv_hello(&mut lobby, 11);
    assert!(lobby.handle(10, &pad_frame(), 1.0).is_empty());

    let mut idle = super::tests::room(8);
    start(&mut idle);
    assert!(idle.handle(10, &pad_frame(), 1.0).is_empty());
}

#[test]
fn a_pad_from_a_tv_or_an_unseated_conn_is_dropped() {
    let mut r = running();
    assert!(r.handle(11, &pad_frame(), 1.0).is_empty());
    r.connect(99, false);
    assert!(r.handle(99, &pad_frame(), 1.0).is_empty());
}

#[test]
fn a_pad_changes_no_view() {
    let mut r = running();
    r.flush(0.0);
    r.handle(10, &pad_frame(), 1.0);
    for conn in [10, 11, 12, 13] {
        assert!(flushed(&mut r, conn).is_empty());
    }
}

fn text(id: ConnId, msg: ClientMsg) -> Event {
    Event::Text(id, serde_json::to_string(&msg).unwrap())
}

/// Paused time keeps the 50 ms tick from firing between the pad and the
/// assertions, so a message other than the pad can only come from a flush
/// the loop ran for the pad itself.
#[tokio::test(start_paused = true)]
async fn the_loop_sends_a_pad_without_a_view_flush() {
    let changed = Arc::new(AtomicBool::new(false));
    let flag = changed.clone();
    let room = Room::new(super::tests::cfg(8), Box::new(move |_, _| Box::new(PadGame(flag.clone()))));
    let (tx, rx) = mpsc::unbounded_channel();
    let task = tokio::spawn(room_loop(room, rx, None));
    let (tv_tx, mut tv) = mpsc::unbounded_channel();
    let (ph_tx, mut phone) = mpsc::unbounded_channel();
    tx.send(Event::Connect(11, true, tv_tx)).unwrap();
    tx.send(Event::Connect(10, false, ph_tx)).unwrap();
    tx.send(text(11, ClientMsg::Hello { role: Role::Tv, name: None, token: None, avatar: None, pad: None })).unwrap();
    tx.send(text(10, ClientMsg::Hello { role: Role::Phone, name: Some("Ana".into()), token: None, avatar: None, pad: None })).unwrap();
    tx.send(text(11, ClientMsg::Action { action: Action::StartGame })).unwrap();
    tokio::task::yield_now().await;
    while tv.try_recv().is_ok() {}
    while phone.try_recv().is_ok() {}

    // A view now differs from the one last sent: any flush would deliver it.
    changed.store(true, Ordering::SeqCst);
    tx.send(text(10, ClientMsg::Pad { seq: 1, at: 5.0, x: 0.5, y: -0.5, buttons: 1, throw: None })).unwrap();
    let first = tv.recv().await.expect("the TV hears the pad");
    assert!(matches!(decode(&first), ServerMsg::Pad { player: 0, seq: 1, .. }));
    assert!(tv.try_recv().is_err(), "nothing but the pad reached the TV");
    assert!(phone.try_recv().is_err(), "the phone heard nothing");

    // The next tick does flush the changed view, so the probe could have failed.
    assert!(phone.recv().await.is_some());
    drop(tx);
    task.await.unwrap();
}
