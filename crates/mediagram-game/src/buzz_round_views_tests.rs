use crate::buzz_round::tests::Table;
use crate::game::{Game, ViewCtx};
use crate::protocol::{BuzzRoundStage, BuzzSeat, BuzzSeatState, PhoneScreen, PlayerId, TvScene};

fn view(t: &Table) -> ViewCtx<'_> {
    ViewCtx { now: t.now, players: &t.players, leader: None }
}

fn phone_wire(t: &Table, player: PlayerId) -> String {
    serde_json::to_string(&t.game.phone_screen(&view(t), player)).unwrap()
}

fn tv_wire(t: &Table) -> String {
    serde_json::to_string(&t.game.tv_scene(&view(t))).unwrap()
}

fn wait(t: &Table, player: PlayerId) -> (String, Option<String>) {
    match t.game.phone_screen(&view(t), player) {
        PhoneScreen::Wait { title, text } => (title, text),
        other => panic!("not waiting: {other:?}"),
    }
}

fn seats(t: &Table) -> Vec<BuzzSeatState> {
    let TvScene::BuzzRound { scene } = t.game.tv_scene(&view(t)) else { panic!() };
    scene.seats.iter().map(|s: &BuzzSeat| s.state).collect()
}

#[test]
fn no_answer_is_sent_before_its_time() {
    let mut t = Table::new();
    let nowhere = |t: &Table| (1..=3).all(|p| !phone_wire(t, p).contains("Mitgift")) && !tv_wire(t).contains("Mitgift");
    assert!(nowhere(&t));
    t.tap(1, 0).unwrap();
    t.at(2_999.0);
    assert!(nowhere(&t));
    t.at(3_000.0);
    assert!(phone_wire(&t, 1).contains("Mitgift"));
    assert!(!phone_wire(&t, 2).contains("Mitgift") && !tv_wire(&t).contains("Mitgift"));
    t.tap(1, 0).unwrap();
    let TvScene::BuzzRound { scene } = t.game.tv_scene(&view(&t)) else { panic!() };
    assert!(matches!(scene.stage, BuzzRoundStage::Solution { ref answer, winner: Some(1), .. } if answer == "Mitgift"));
}

#[test]
fn the_tv_shows_who_answers_passed_or_is_out() {
    let mut t = Table::new();
    t.tap(1, 1).unwrap();
    t.tap(2, 0).unwrap();
    assert_eq!(seats(&t), [BuzzSeatState::Passed, BuzzSeatState::Answering, BuzzSeatState::Waiting]);
    t.at(3_000.0);
    t.tap(2, 1).unwrap();
    assert_eq!(seats(&t), [BuzzSeatState::Passed, BuzzSeatState::Out, BuzzSeatState::Waiting]);
    let TvScene::BuzzRound { scene } = t.game.tv_scene(&view(&t)) else { panic!() };
    assert_eq!((scene.title.as_str(), scene.round, scene.rounds, scene.image.as_str()), ("Eulenspiegel", 1, 2, "/fragen/a.webp"));
}

#[test]
fn the_phones_say_who_answers_and_who_is_out() {
    let mut t = Table::new();
    let PhoneScreen::Choice { options, prompt, .. } = t.game.phone_screen(&view(&t), 1) else { panic!() };
    assert_eq!((options[0].label.as_str(), options[1].label.as_str()), ("BUZZ!", "Passe"));
    assert_eq!(prompt.as_deref(), Some("Welcher Begriff steckt im Bild?"));
    t.tap(3, 1).unwrap();
    t.tap(1, 0).unwrap();
    assert_eq!(wait(&t, 1), ("Sag deine Antwort!".into(), Some("Gleich siehst du die Lösung.".into())));
    assert_eq!(wait(&t, 2), ("P1 antwortet".into(), None));
    assert_eq!(wait(&t, 3).0, "Gepasst");
    t.at(3_000.0);
    let PhoneScreen::Choice { options, prompt, opens_at, .. } = t.game.phone_screen(&view(&t), 1) else { panic!() };
    assert_eq!((options[0].label.as_str(), options[1].label.as_str(), opens_at), ("Richtig", "Falsch", 3_000.0));
    assert_eq!(prompt.as_deref(), Some("Lösung: Mitgift"));
    t.tap(1, 1).unwrap();
    assert_eq!(wait(&t, 1), ("Daneben".into(), Some("Bei diesem Bild bist du raus.".into())));
    assert_eq!(wait(&t, 9), ("Eulenspiegel läuft".into(), Some("Beim nächsten Bild bist du dabei.".into())));
}
