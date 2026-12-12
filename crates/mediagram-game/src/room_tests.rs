use super::*;
use crate::game::{ActionError, ViewCtx};
use crate::protocol::{PadSupport, PhoneScreen, TvScene};
use crate::room_seats::{LOBBY_GRACE_MS, MAX_NAME_CHARS, clean_name};
use crate::room_settings::Readiness;

pub(crate) struct Idle;
impl Game for Idle {
    fn on_action(&mut self, _: &mut GameCtx, _: PlayerId, _: &Action) -> Result<(), ActionError> {
        Ok(())
    }
    fn on_tick(&mut self, _: &mut GameCtx) {}
    fn phone_screen(&self, _: &ViewCtx, _: PlayerId) -> PhoneScreen {
        PhoneScreen::Wait { title: "idle".into(), text: None }
    }
    fn tv_scene(&self, _: &ViewCtx) -> TvScene {
        TvScene::Lobby {
            min_players: 0,
            settings: crate::room_settings::initial_settings(false),
            leader_name: None,
            blocked: None,
            games: Vec::new(),
            board: false,
            starts_at: None,
        }
    }
    fn ranking(&self, _: &[crate::room_seats::Player]) -> Option<crate::protocol::Ranking> {
        None
    }
}

pub(crate) fn cfg(max: u8) -> RoomConfig {
    RoomConfig {
        join_url: "http://x/".into(),
        min_players: 1,
        max_players: max,
        kids_locked: false,
        readiness: Readiness::default(),
        start_countdown_ms: 0.0,
    }
}

pub(crate) fn room_with(cfg: RoomConfig) -> Room {
    Room::new(cfg, Box::new(|_, _| Box::new(Idle)))
}

pub(crate) fn room(max: u8) -> Room {
    room_with(cfg(max))
}

/// Everyone at the table taps "Bereit": a start in these tests is about what follows it.
pub(crate) fn all_ready(room: &mut Room) {
    room.players.iter_mut().for_each(|p| p.ready = true);
}

pub(crate) fn decode(json: &str) -> ServerMsg {
    serde_json::from_str(json).unwrap()
}

pub(crate) fn hello(room: &mut Room, conn: ConnId, name: &str, token: Option<&str>) -> ServerMsg {
    hello_with_pad(room, conn, name, token, None)
}

pub(crate) fn hello_with_pad(room: &mut Room, conn: ConnId, name: &str, token: Option<&str>, pad: Option<PadSupport>) -> ServerMsg {
    room.connect(conn, false);
    let msg = ClientMsg::Hello { role: Role::Phone, name: Some(name.into()), token: token.map(Into::into), avatar: None, pad };
    let out = room.handle(conn, &serde_json::to_string(&msg).unwrap(), 0.0);
    decode(&out[0].1)
}

pub(crate) fn action(room: &mut Room, conn: ConnId, action: Action) -> Outbox {
    if action == Action::StartGame {
        all_ready(room);
    }
    let msg = ClientMsg::Action { action };
    room.handle(conn, &serde_json::to_string(&msg).unwrap(), 0.0)
}

#[test]
fn reconnect_with_token_keeps_seat() {
    let mut r = room(8);
    let ServerMsg::Welcome { player: Some(id), token: Some(token), .. } = hello(&mut r, 1, "Ana", None)
    else {
        panic!()
    };
    r.disconnect(1, 10.0);
    assert!(!r.players()[0].connected());
    let ServerMsg::Welcome { player: Some(again), .. } = hello(&mut r, 2, "Ana", Some(&token)) else {
        panic!()
    };
    assert_eq!(id, again);
    assert_eq!(r.players().len(), 1);
    assert!(r.players()[0].connected());
}

#[test]
fn a_seated_phone_brings_a_new_name_on_the_socket_it_holds() {
    let mut r = room(8);
    let ServerMsg::Welcome { player: Some(id), token: Some(token), .. } = hello(&mut r, 1, "Andre", None) else {
        panic!()
    };
    hello(&mut r, 2, "Bo", None);
    r.flush(0.0);
    // the lobby's name field: the same socket says hello again with its seat's token
    let msg = ClientMsg::Hello { role: Role::Phone, name: Some(" André ".into()), token: Some(token), avatar: None, pad: None };
    let out = r.handle(1, &serde_json::to_string(&msg).unwrap(), 0.0);
    let ServerMsg::Welcome { player: Some(again), .. } = decode(&out[0].1) else { panic!() };
    assert_eq!(again, id);
    assert_eq!(r.players().len(), 2);
    let me = r.players().iter().find(|p| p.id == id).unwrap();
    assert_eq!(me.name, "André");
    assert!(me.connected());
    // the other phone hears of it with the next flush: its lobby names who starts the game
    let told: Vec<_> = r.flush(0.0).into_iter().filter(|(conn, _)| *conn == 2).collect();
    assert!(told.len() == 1 && told[0].1.contains("André"), "{told:?}");
}

#[test]
fn lobby_seat_expires_after_grace() {
    let mut r = room(8);
    hello(&mut r, 1, "Ana", None);
    r.disconnect(1, 0.0);
    r.tick(LOBBY_GRACE_MS - 1.0);
    assert_eq!(r.players().len(), 1);
    r.tick(LOBBY_GRACE_MS + 1.0);
    assert!(r.players().is_empty());
}

#[test]
fn room_full_and_name_required() {
    let mut r = room(1);
    hello(&mut r, 1, "Ana", None);
    assert!(matches!(hello(&mut r, 2, "Ben", None), ServerMsg::Error { code: ErrorCode::RoomFull, .. }));
    assert!(matches!(hello(&mut r, 3, "   ", None), ServerMsg::Error { code: ErrorCode::NameRequired, .. }));
}

#[test]
fn only_leader_starts() {
    let mut r = room(8);
    hello(&mut r, 1, "Ana", None);
    hello(&mut r, 2, "Ben", None);
    assert!(!action(&mut r, 2, Action::StartGame).is_empty(), "Ben gets an error");
    assert!(!r.in_game());
    assert!(action(&mut r, 1, Action::StartGame).is_empty());
    assert!(r.in_game());
}

#[test]
fn flush_only_sends_changes() {
    let mut r = room(8);
    hello(&mut r, 1, "Ana", None);
    assert_eq!(r.flush(0.0).len(), 1);
    assert!(r.flush(0.0).is_empty());
    hello(&mut r, 2, "Ben", None);
    assert_eq!(r.flush(0.0).len(), 2, "player count changed for Ana too");
}

#[test]
fn names_are_cleaned() {
    assert_eq!(clean_name("  Ana \n  Maria  "), "Ana Maria");
    assert_eq!(clean_name("abcdefghijklmnopqrstuvwxyz").chars().count(), MAX_NAME_CHARS);
}

#[test]
fn tv_hello_from_the_lan_is_refused() {
    let mut r = room(8);
    r.connect(9, false);
    let out = r.handle(9, r#"{"t":"hello","role":"tv","name":null,"token":null}"#, 0.0);
    assert!(matches!(decode(&out[0].1), ServerMsg::Error { code: ErrorCode::NotAllowed, .. }));
    r.connect(10, true);
    let out = r.handle(10, r#"{"t":"hello","role":"tv","name":null,"token":null}"#, 0.0);
    assert!(matches!(decode(&out[0].1), ServerMsg::Welcome { player: None, .. }));
}

#[test]
fn back_to_lobby_reports_whether_a_game_ran() {
    let mut r = room(8);
    assert!(!r.back_to_lobby());
    hello(&mut r, 1, "Ana", None);
    action(&mut r, 1, Action::StartGame);
    assert!(r.back_to_lobby());
    assert!(!r.in_game());
}

#[test]
fn unreadable_frame_gets_a_german_error_without_parser_detail() {
    let mut r = room(8);
    r.connect(1, false);
    let out = r.handle(1, "{not json", 0.0);
    let ServerMsg::Error { code: ErrorCode::BadMessage, message } = decode(&out[0].1) else {
        panic!("expected BadMessage")
    };
    assert_eq!(message, "Nachricht nicht lesbar.");
    assert!(!message.contains("expected"), "no serde wording");
}

fn hello_again(room: &mut Room, conn: ConnId, role: &str, name: &str) {
    let msg = format!(r#"{{"t":"hello","role":"{role}","name":"{name}","token":null}}"#);
    room.handle(conn, &msg, 0.0);
}

#[test]
fn a_second_hello_on_one_socket_frees_the_first_seat() {
    let mut r = room(8);
    r.connect(1, false);
    hello_again(&mut r, 1, "phone", "Ana");
    hello_again(&mut r, 1, "phone", "Ben");
    let ana = r.players().iter().find(|p| p.name == "Ana").unwrap();
    assert!(!ana.connected(), "the socket Ben took no longer holds Ana's seat");
    let ben = r.players().iter().find(|p| p.name == "Ben").unwrap().id;
    assert_eq!(r.leader(), Some(ben));
}

#[test]
fn a_tv_hello_on_a_seated_socket_frees_the_seat() {
    let mut r = room(8);
    r.connect(1, true);
    hello_again(&mut r, 1, "phone", "Ana");
    hello_again(&mut r, 1, "tv", "");
    assert!(!r.players()[0].connected());
    assert_eq!(r.leader(), None);
}

/// Seats Ana and Ben, or the whole room when `seats` is `None`; a tap ends it, Ben first with 7 points, the rest by score.
struct Duel {
    seats: Option<Vec<PlayerId>>,
    over: bool,
    hide_points: bool,
}
impl Game for Duel {
    fn on_action(&mut self, ctx: &mut GameCtx, _: PlayerId, _: &Action) -> Result<(), ActionError> {
        ctx.players[1].score = 7;
        self.over = true;
        Ok(())
    }
    fn on_tick(&mut self, _: &mut GameCtx) {}
    fn phone_screen(&self, view: &ViewCtx, player: PlayerId) -> PhoneScreen {
        Idle.phone_screen(view, player)
    }
    fn tv_scene(&self, view: &ViewCtx) -> TvScene {
        Idle.tv_scene(view)
    }
    fn seats(&self) -> Option<Vec<PlayerId>> {
        self.seats.clone()
    }
    fn phone_bag(&self, player: PlayerId) -> Vec<crate::protocol::PowerPlay> {
        if player == 0 { vec![crate::protocol::PowerPlay::Eiszeit] } else { vec![] }
    }
    fn hides_points(&self) -> bool {
        self.hide_points
    }
    fn grip_points(&self, player: PlayerId) -> Option<i32> {
        (player == 0).then_some(77)
    }
    fn ranking(&self, players: &[crate::room_seats::Player]) -> Option<crate::protocol::Ranking> {
        let seated = players.iter().filter(|p| self.seats.as_ref().is_none_or(|s| s.contains(&p.id)));
        let ranking = |r: crate::protocol::Ranking| if self.hide_points { r.without_points() } else { r };
        self.over.then(|| ranking(crate::protocol::Ranking::by_score(seated)))
    }
}

/// Ana (phone 1) and Ben (phone 2) start a Duel from the TV (9), picked as Heimlauf; returns Ben's token.
fn duel(seats: Option<Vec<PlayerId>>) -> (Room, String) {
    duel_with(seats, false)
}

fn duel_with(seats: Option<Vec<PlayerId>>, hide_points: bool) -> (Room, String) {
    let mut r = Room::new(cfg(8), Box::new(move |_, _| Box::new(Duel { seats: seats.clone(), over: false, hide_points })));
    hello(&mut r, 1, "Ana", None);
    let ServerMsg::Welcome { token: Some(ben), .. } = hello(&mut r, 2, "Ben", None) else { panic!("Ben is not seated") };
    super::sketch::tv_hello(&mut r, 9);
    let race = Action::Configure {
        game: crate::protocol::GameKind::Race,
        quiz_mode: crate::protocol::QuizMode::Mixed,
        speed: Default::default(),
        length: Default::default(),
        kids_only: false,
        show_hideouts: true,
    };
    assert!(action(&mut r, 9, race).is_empty());
    assert!(action(&mut r, 9, Action::StartGame).is_empty());
    (r, ben)
}

#[test]
fn the_phone_is_told_its_bag_and_whether_points_are_hidden() {
    let (r, _) = duel_with(None, true);
    let Some(ServerMsg::Phone { view }) = r.view_for(1, 0.0) else { panic!("no phone view") };
    assert_eq!((view.bag, view.hide_points), (vec![crate::protocol::PowerPlay::Eiszeit], true));
    assert_eq!(view.points, Some(77), "the game's own figure for the grip");
    let Some(ServerMsg::Phone { view }) = r.view_for(2, 0.0) else { panic!("no phone view") };
    assert!(view.bag.is_empty(), "Ben holds nothing");
    let (r, _) = duel(None);
    let Some(ServerMsg::Phone { view }) = r.view_for(1, 0.0) else { panic!("no phone view") };
    assert!(!view.hide_points);
}

fn phone(r: &Room, conn: ConnId) -> PhoneScreen {
    let Some(ServerMsg::Phone { view }) = r.view_for(conn, 0.0) else { panic!("no phone view") };
    view.screen
}

fn tv_ranking(r: &Room) -> Option<Vec<(PlayerId, u8)>> {
    let Some(ServerMsg::Tv { view }) = r.view_for(9, 0.0) else { panic!("no TV view") };
    view.ranking.map(|k| k.places.iter().map(|p| (p.player, p.place)).collect())
}

#[test]
fn the_room_ends_a_game_with_its_ranking_and_keeps_late_joiners_waiting() {
    let (mut r, ben) = duel(Some(vec![0, 1]));
    hello(&mut r, 3, "Cem", None);
    let wait = PhoneScreen::Wait { title: "Heimlauf läuft".into(), text: Some("Du spielst in der nächsten Runde mit.".into()) };
    assert_eq!(phone(&r, 3), wait, "a late joiner waits for the next game");
    assert_eq!(phone(&r, 1), PhoneScreen::Wait { title: "idle".into(), text: None }, "the game's own screen while it runs");
    assert_eq!(tv_ranking(&r), None);

    r.disconnect(2, 5.0);
    action(&mut r, 1, Action::Choose { index: 0, at: 0.0 });
    assert_eq!(tv_ranking(&r), Some(vec![(1, 1), (0, 2)]), "the TV gets the game's ranking");
    assert_eq!(phone(&r, 1), PhoneScreen::Final { rank: 2, of: 2, score: 0, can_restart: true, side: false, hide_points: false });
    assert_eq!(phone(&r, 3), wait, "a late joiner is not placed");
    hello(&mut r, 4, "Ben", Some(&ben));
    assert_eq!(phone(&r, 4), PhoneScreen::Final { rank: 1, of: 2, score: 7, can_restart: false, side: false, hide_points: false }, "absent at the end, placed all the same");
}

#[test]
fn a_game_the_whole_room_plays_counts_who_was_there_at_the_end() {
    let (mut r, _) = duel(None);
    hello(&mut r, 3, "Cem", None);
    assert_eq!(phone(&r, 3), PhoneScreen::Wait { title: "idle".into(), text: None }, "a late joiner plays along");
    action(&mut r, 1, Action::Choose { index: 0, at: 0.0 });
    assert_eq!(phone(&r, 3), PhoneScreen::Final { rank: 2, of: 3, score: 0, can_restart: false, side: false, hide_points: false }, "Ana and Cem tie");
    hello(&mut r, 4, "Dan", None);
    let wait = PhoneScreen::Wait { title: "Heimlauf läuft".into(), text: Some("Du spielst in der nächsten Runde mit.".into()) };
    assert_eq!(phone(&r, 4), wait, "joined after the end");
    assert_eq!(phone(&r, 1), PhoneScreen::Final { rank: 2, of: 3, score: 0, can_restart: true, side: false, hide_points: false }, "the newcomer is not counted");
    assert_eq!(tv_ranking(&r), Some(vec![(1, 1), (0, 2), (2, 2)]));
}

#[test]
fn a_ranking_without_points_reaches_the_phones() {
    let (mut r, _) = duel_with(Some(vec![0, 1]), true);
    action(&mut r, 1, Action::Choose { index: 0, at: 0.0 });
    assert_eq!(phone(&r, 1), PhoneScreen::Final { rank: 2, of: 2, score: 0, can_restart: true, side: false, hide_points: true });
}
