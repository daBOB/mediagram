use crate::protocol::{PlayerId, TapSetPhone, TapSetSolution, TapSetStage};
use crate::tap_set::tests::Table;

fn wire<T: serde::Serialize>(v: &T) -> String {
    serde_json::to_string(v).unwrap()
}

/// The two lines of a phone that has nothing to tap.
fn wait(t: &Table, player: PlayerId) -> (String, String) {
    match t.game.phone(player) {
        TapSetPhone::Wait { title, text } => (title, text),
        other => panic!("not waiting: {other:?}"),
    }
}

#[test]
fn a_phone_gets_one_name_at_a_time_and_never_its_topic() {
    let mut t = Table::new(2);
    t.at(4_000.0);
    let TapSetPhone::Topics { step, of, topics, .. } = t.game.phone(1) else { panic!() };
    assert_eq!((step, of, topics), (0, 8, ["Links".to_string(), "Rechts".to_string()]));
    assert_eq!(wire(&t.game.phone(1)).matches("\"N").count(), 1);
    t.tap(1, 0, 0).unwrap();
    assert!(matches!(t.game.phone(1), TapSetPhone::Topics { step: 1, .. }));
}

#[test]
fn an_order_reaches_the_phone_shuffled_numbered_as_tapped_and_without_notes() {
    let mut t = Table::new(1);
    t.next_set();
    t.tap(1, 0, 3).unwrap();
    let TapSetPhone::Order { items, taken, step, of, .. } = t.game.phone(1) else { panic!() };
    assert_ne!(items, ["I0", "I1", "I2", "I3", "I4"]);
    assert_eq!((taken, step, of), (vec![None, None, None, Some(1), None], 1, 5));
    assert!(!wire(&t.game.phone(1)).contains("\"190"));
}

#[test]
fn the_tv_shows_who_is_done_and_nothing_of_the_set_until_the_solution() {
    let mut t = Table::new(2);
    assert!(!wire(&t.game.scene()).contains("\"N"));
    t.at(4_000.0);
    t.finish(2, 3);
    let scene = t.game.scene();
    assert_eq!((scene.title.as_str(), scene.task.as_str(), scene.round, scene.rounds), ("Gleich und Gleich", "Wohin gehört das?", 1, 2));
    let TapSetStage::Play { playing, done, .. } = &scene.stage else { panic!() };
    assert_eq!((playing, done), (&vec![1, 2], &vec![2]));
    assert!(!wire(&scene).contains("\"N"));
}

#[test]
fn the_solution_names_each_topics_names_and_an_orders_items_with_their_notes() {
    let mut t = Table::new(1);
    t.at(4_000.0);
    t.at(49_000.0);
    let TapSetStage::Solution { solution: TapSetSolution::Topics { names } } = t.game.scene().stage else { panic!() };
    assert_eq!((names[0].len(), names[1].len(), names[0][0].as_str()), (3, 5, "N0"));
    t.next_set();
    t.at(t.now + 45_000.0);
    let TapSetStage::Solution { solution: TapSetSolution::Order { items } } = t.game.scene().stage else { panic!() };
    assert_eq!((items[4].text.as_str(), items[4].note.as_str()), ("I4", "1904"));
}

#[test]
fn a_phone_shows_its_result_only_once_the_tv_has_shown_its_row() {
    let mut t = Table::new(2);
    t.at(4_000.0);
    t.finish(1, 5);
    t.finish(2, 2);
    t.at(10_000.0);
    assert_eq!(wait(&t, 1), ("Fertig.".into(), "Schau zum Fernseher.".into()));
    t.at(16_000.0); // player 2's row shows first
    assert_eq!(wait(&t, 2), ("2 von 8".into(), "250 Punkte".into()));
    assert_eq!(wait(&t, 1).0, "Fertig.");
    let TapSetStage::Scores { rows, of, .. } = t.game.scene().stage else { panic!() };
    assert_eq!((rows.len(), of, rows[0].player, rows[0].right, rows[0].of, rows[0].points), (1, 2, 2, 2, 8, 250));
    t.at(17_500.0);
    assert_eq!(wait(&t, 1), ("5 von 8".into(), "625 Punkte".into()));
}

#[test]
fn the_phone_waits_before_the_set_when_time_ran_out_and_when_sitting_out() {
    let mut t = Table::new(2);
    assert_eq!(wait(&t, 1), ("Gleich und Gleich".into(), "Gleich geht's los".into()));
    t.at(4_000.0);
    t.at(49_000.0);
    assert_eq!(wait(&t, 1), ("Zeit um.".into(), "Schau zum Fernseher.".into()));
    assert_eq!(wait(&t, 9), ("Gleich und Gleich läuft".into(), "Beim nächsten Satz bist du dabei.".into()));
}

#[test]
fn a_finished_game_leaves_the_phones_to_the_room() {
    let mut t = Table::new(1);
    t.play_out();
    assert_eq!(wait(&t, 1), (String::new(), String::new()));
    assert_eq!(t.game.scene().stage, TapSetStage::Final);
}
