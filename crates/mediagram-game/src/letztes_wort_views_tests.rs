use crate::letztes_wort::tests::{FALSCH, Table};
use crate::letztes_wort_config::PROMPTS;
use crate::letztes_wort::Stage;
use crate::protocol::{LetztesWortPhone, LetztesWortStage, PhoneScreen, PlayerId, TvScene};

fn phone(t: &Table, player: PlayerId) -> PhoneScreen {
    let view = crate::game::ViewCtx { now: t.now, players: &t.players, leader: None };
    t.game.phone_view(&view, player)
}

fn tv_json(t: &Table) -> String {
    let view = crate::game::ViewCtx { now: t.now, players: &t.players, leader: None };
    serde_json::to_string(&t.game.tv_view(&view)).unwrap()
}

#[test]
fn the_tv_never_carries_an_answer() {
    let mut t = Table::new(&["Ada", "Bo", "Cy", "Dee"]);
    let [a, b, ..] = t.others()[..] else { panic!() };
    let mut scenes = vec![tv_json(&t)];
    t.answer(a, 0);
    scenes.push(tv_json(&t));
    t.open();
    t.buzz(b).unwrap();
    scenes.push(tv_json(&t));
    t.think();
    t.judge(1).unwrap();
    t.at(60_000.0);
    scenes.push(tv_json(&t));
    let every_answer: Vec<&str> = PROMPTS.iter().flat_map(|p| p.answers.iter().map(String::as_str)).collect();
    for scene in &scenes {
        // Quoted, so an answer that is also a word of a question (a number, a country) is not counted.
        for answer in &every_answer {
            assert!(!scene.contains(&format!("\"{answer}\"")), "the TV shows {answer}: {scene}");
        }
    }
}

#[test]
fn the_host_sees_the_answers_and_who_gave_them() {
    let mut t = Table::new(&["Ada", "Bo", "Cy", "Dee"]);
    let [a, b, ..] = t.others()[..] else { panic!() };
    t.answer(a, 1);
    t.open();
    t.buzz(b).unwrap();
    let PhoneScreen::LetztesWort { phone: LetztesWortPhone::Host { answers, floor, .. } } = phone(&t, t.game.host()) else { panic!() };
    assert_eq!(answers.len(), t.game.prompt.answers.len());
    assert_eq!(answers[1].given_by.as_deref(), Some(t.players.iter().find(|p| p.id == a).unwrap().name.as_str()));
    assert_eq!(answers[0].given_by, None);
    assert_eq!(floor.as_deref(), Some(t.players.iter().find(|p| p.id == b).unwrap().name.as_str()));
}

#[test]
fn a_player_sees_a_live_buzzer_only_when_allowed() {
    let mut t = Table::new(&["Ada", "Bo", "Cy", "Dee"]);
    let [a, b, ..] = t.others()[..] else { panic!() };
    let live = |t: &Table, p| matches!(phone(t, p), PhoneScreen::LetztesWort { phone: LetztesWortPhone::Buzzer { live: true, .. } });
    assert!(live(&t, a));
    t.open();
    t.buzz(a).unwrap();
    assert!(!live(&t, b), "someone else has the floor");
    let PhoneScreen::LetztesWort { phone: LetztesWortPhone::Buzzer { button, .. } } = phone(&t, a) else { panic!() };
    assert_eq!(button, "Du bist dran!");
}

#[test]
fn the_holder_sees_the_stick() {
    let mut t = Table::new(&["Ada", "Bo", "Cy", "Dee"]);
    let [a, ..] = t.others()[..] else { panic!() };
    t.answer(a, 0);
    let PhoneScreen::LetztesWort { phone: LetztesWortPhone::Stick { title, .. } } = phone(&t, a) else { panic!() };
    assert_eq!(title, "Du hast den Stab!");
}

#[test]
fn an_out_player_sees_the_outcome() {
    let mut t = Table::new(&["Ada", "Bo", "Cy", "Dee"]);
    let [a, ..] = t.others()[..] else { panic!() };
    t.answer(a, FALSCH);
    let PhoneScreen::Outcome { title, .. } = phone(&t, a) else { panic!() };
    assert_eq!(title, "Falsch – du bist raus");
}

fn tv_stage(t: &Table) -> LetztesWortStage {
    let view = crate::game::ViewCtx { now: t.now, players: &t.players, leader: None };
    let TvScene::LetztesWort { scene } = t.game.tv_view(&view) else { panic!("not Letztes Wort") };
    scene.stage
}

#[test]
fn every_round_first_shows_its_host_and_only_then_opens_the_question() {
    let mut t = Table::with_host_beat(&["Ada", "Bo", "Cy"], 4000.0);
    let first = t.game.host();
    assert_eq!(tv_stage(&t), LetztesWortStage::HostUp);
    // nobody buzzes at a question the TV does not show yet
    let other = t.others()[0];
    assert!(t.buzz(other).is_err());
    t.at(3999.0);
    assert_eq!(tv_stage(&t), LetztesWortStage::HostUp);
    t.at(4000.0);
    assert_eq!(tv_stage(&t), LetztesWortStage::Open { opens_at: 7000.0 }, "the intro runs from when the host was shown");
    // the hidden time counts from the open buzzers, not from the host's beat
    assert_eq!(t.game.time_up_at, 7000.0 + 20_000.0);

    // the next round shows the next host first
    t.at(60_000.0);
    assert!(matches!(t.game.stage, Stage::RoundEnd { .. }));
    t.at(t.now + 5000.0);
    assert_eq!(tv_stage(&t), LetztesWortStage::HostUp);
    assert_ne!(t.game.host(), first);
    assert_eq!(t.game.round, 2);
}

#[test]
fn while_the_host_is_shown_the_host_reads_ahead_and_the_others_wait() {
    let t = Table::with_host_beat(&["Ada", "Bo", "Cy"], 4000.0);
    let host = t.game.host();
    let PhoneScreen::LetztesWort { phone: LetztesWortPhone::Host { answers, floor, line, .. } } = phone(&t, host) else {
        panic!("the host has the desk from the first moment")
    };
    assert!(!answers.is_empty() && floor.is_none());
    assert_eq!(line, "Du moderierst diese Runde – gleich geht's los");
    let host_name = t.players.iter().find(|p| p.id == host).unwrap().name.clone();
    for other in t.others() {
        let PhoneScreen::Wait { title, .. } = phone(&t, other) else { panic!("the others wait") };
        assert_eq!(title, format!("{host_name} moderiert"));
    }
}

#[test]
fn the_host_sees_how_the_round_is_going() {
    let mut t = Table::new(&["Ada", "Bo", "Cy", "Dee"]);
    let [a, b, ..] = t.others()[..] else { panic!() };
    let desk = |t: &Table| {
        let PhoneScreen::LetztesWort { phone: LetztesWortPhone::Host { holder, out, round, rounds, line, .. } } = phone(t, t.game.host()) else {
            panic!("no desk")
        };
        (holder, out, round, rounds, line)
    };
    let name = |t: &Table, id: PlayerId| t.players.iter().find(|p| p.id == id).unwrap().name.clone();
    assert_eq!(desk(&t), (None, vec![], 1, t.game.rounds, "Du moderierst – warte auf einen Buzzer …".to_string()));
    t.answer(a, 0);
    t.answer(b, FALSCH);
    let (holder, out, ..) = desk(&t);
    assert_eq!(holder, Some(name(&t, a)), "who holds the stick");
    assert_eq!(out, vec![name(&t, b)], "who is out this round");
}

