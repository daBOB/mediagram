use crate::game::{ActionError, Game, GameCtx, ViewCtx};
use crate::points_book::{Booked, Question};
use crate::protocol::{Action, PhoneScreen, PhoneView, PlayerId, ServerMsg, TvScene};
use crate::room::Room;
use crate::room::tests::{Idle, action, cfg, hello};

/// Gives Ana (player 0) 1000 points for one question on its first tick and books it.
#[derive(Default)]
struct Asker {
    booked: Vec<Booked>,
    asked: bool,
}

impl Game for Asker {
    fn on_action(&mut self, _: &mut GameCtx, _: PlayerId, _: &Action) -> Result<(), ActionError> {
        Ok(())
    }
    fn on_tick(&mut self, ctx: &mut GameCtx) {
        if !self.asked {
            self.asked = true;
            ctx.players[0].score += 1000;
            self.booked.push(Booked::Question(Question { label: "Frage 1".into(), awards: vec![(0, 1000)], default_worth: 500, ..Question::default() }));
        }
    }
    fn take_booked(&mut self) -> Vec<Booked> {
        std::mem::take(&mut self.booked)
    }
    fn phone_screen(&self, view: &ViewCtx, player: PlayerId) -> PhoneScreen {
        Idle.phone_screen(view, player)
    }
    fn tv_scene(&self, view: &ViewCtx) -> TvScene {
        Idle.tv_scene(view)
    }
    fn ranking(&self, _: &[crate::room_seats::Player]) -> Option<crate::protocol::Ranking> {
        None
    }
}

/// Ana (phone 1, the leader) and Ben (phone 2) at the table, the TV on 9; nothing started.
fn table() -> Room {
    let mut r = Room::new(cfg(8), Box::new(|_, _| Box::new(Asker::default())));
    hello(&mut r, 1, "Ana", None);
    hello(&mut r, 2, "Ben", None);
    crate::room::sketch::tv_hello(&mut r, 9);
    r
}

fn start(r: &mut Room) {
    let race = Action::Configure {
        game: crate::protocol::GameKind::Race,
        quiz_mode: crate::protocol::QuizMode::Mixed,
        speed: Default::default(),
        length: Default::default(),
        kids_only: false,
        show_hideouts: true,
    };
    assert!(action(r, 9, race).is_empty());
    assert!(action(r, 9, Action::StartGame).is_empty());
}

fn view(r: &Room, conn: u64) -> PhoneView {
    let Some(ServerMsg::Phone { view }) = r.view_for(conn, 0.0) else { panic!("no phone view") };
    view
}

#[test]
fn the_leader_names_the_admin_in_the_lobby_and_nobody_else_may() {
    let mut r = table();
    assert_eq!(r.admin(), Some(0), "the leader by default");
    assert!(!action(&mut r, 2, Action::SetAdmin { player: 1 }).is_empty(), "Ben is not the leader");
    assert!(action(&mut r, 1, Action::SetAdmin { player: 1 }).is_empty());
    assert_eq!(r.admin(), Some(1));
    let choice = view(&r, 1).admin_choice.expect("the leader chooses");
    assert_eq!((choice.admin, choice.players.len()), (1, 2));
    assert!(view(&r, 2).admin_choice.is_none());
    start(&mut r);
    assert!(!action(&mut r, 1, Action::SetAdmin { player: 0 }).is_empty(), "lobby only");
}

#[test]
fn only_the_admin_corrects_and_the_tv_shows_it_for_a_while() {
    let mut r = table();
    start(&mut r);
    r.tick(100.0);
    assert!(view(&r, 2).admin.is_none(), "Ben is not the admin");
    let sheet = view(&r, 1).admin.expect("the leader corrects");
    assert_eq!(sheet.entries[0].label, "Frage 1");
    let fix = Action::FixPoints { entry: sheet.entries[0].id, from: Some(0), to: Some(1) };
    assert!(!action(&mut r, 2, fix.clone()).is_empty());
    assert!(action(&mut r, 1, fix).is_empty());
    let scores: Vec<i32> = r.players().iter().map(|p| p.score).collect();
    assert_eq!(scores, [0, 1000]);
    let note = r.fix_note(1000.0).expect("the TV shows it");
    assert_eq!(note.text, "Korrektur: 1000 Punkte von Ana an Ben · Frage 1");
    assert!(r.fix_note(10_000.0).is_none());
}

#[test]
fn an_admin_who_left_hands_it_back_to_the_leader() {
    let mut r = table();
    assert!(action(&mut r, 1, Action::SetAdmin { player: 1 }).is_empty());
    r.disconnect(2, 0.0);
    assert_eq!(r.admin(), Some(0));
}
