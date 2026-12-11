use std::collections::BTreeMap;

use super::{Book, Booked, Question};
use crate::room_seats::Player;

fn table() -> Vec<Player> {
    let mut players = vec![Player::for_test(1, "Kip", true), Player::for_test(2, "Eliza", true), Player::for_test(3, "Ben", true)];
    players[0].score = 1000;
    players
}

/// Kip got 1000; Eliza tapped wrong and would have had 800; Ben did not answer.
fn quiz_question() -> Booked {
    Booked::Question(Question {
        label: "Frage 1".into(),
        awards: vec![(1, 1000), (2, 0)],
        worth: BTreeMap::from([(2, 800)]),
        default_worth: 500,
        bonus: vec![],
    })
}

fn scores(players: &[Player]) -> Vec<i32> {
    players.iter().map(|p| p.score).collect()
}

#[test]
fn points_taken_away_or_moved_change_both_scores_once() {
    let mut players = table();
    let mut book = Book::default();
    book.take(vec![quiz_question()]);
    let note = book.fix(1, Some(1), Some(3), &mut players).unwrap();
    assert_eq!(scores(&players), [0, 0, 1000]);
    assert_eq!(note, "Korrektur: 1000 Punkte von Kip an Ben · Frage 1");
    assert!(book.fix(1, Some(3), None, &mut players).is_err(), "one fix per question");
    assert_eq!(book.sheet(&players).unwrap().entries[0].fixed.as_deref(), Some(note.as_str()));

    let mut players = table();
    let mut book = Book::default();
    book.take(vec![quiz_question()]);
    book.fix(1, Some(1), None, &mut players).unwrap();
    assert_eq!(scores(&players), [0, 0, 0]);
}

#[test]
fn a_mis_tap_earns_its_speed_and_anyone_else_the_default() {
    let mut players = table();
    let mut book = Book::default();
    book.take(vec![quiz_question(), quiz_question()]);
    let sheet = book.sheet(&players).unwrap();
    assert_eq!(sheet.entries[0].can_give, [2, 3], "Kip already has points");
    book.fix(1, None, Some(2), &mut players).unwrap();
    book.fix(2, None, Some(3), &mut players).unwrap();
    assert_eq!(scores(&players), [1000, 800, 500]);
    assert!(book.fix(2, None, Some(1), &mut players).is_err());
}

#[test]
fn a_given_win_brings_its_bonus_and_nothing_is_given_where_nothing_is_worth() {
    let mut players = table();
    let mut book = Book::default();
    // Kritzelei: nobody guessed Kip's drawing; giving it pays the guesser 2 and the drawer 1
    book.take(vec![Booked::Question(Question { label: "Zeichnung von Kip".into(), default_worth: 2, bonus: vec![(1, 1)], ..Question::default() })]);
    book.fix(1, None, Some(2), &mut players).unwrap();
    assert_eq!(scores(&players), [1001, 2, 0]);
    // Preisfrage: everyone scored by closeness, no right answer to give
    book.take(vec![Booked::Question(Question { label: "Kaffeemaschine".into(), awards: vec![(1, 300), (2, 700)], ..Question::default() })]);
    assert!(book.sheet(&players).unwrap().entries[0].can_give.is_empty());
    assert!(book.fix(2, None, Some(3), &mut players).is_err());
}

#[test]
fn closed_questions_leave_the_list_and_cannot_change() {
    let mut players = table();
    let mut book = Book::default();
    book.take(vec![quiz_question(), Booked::Close]);
    assert!(book.sheet(&players).is_none());
    assert!(book.fix(1, Some(1), None, &mut players).is_err());
    book.take(vec![quiz_question()]);
    assert_eq!(book.sheet(&players).unwrap().entries[0].id, 2, "numbers go on, so an old list never hits a new entry");
    book.clear();
    book.take(vec![quiz_question()]);
    assert_eq!(book.sheet(&players).unwrap().entries[0].id, 3);
}

#[test]
fn the_list_shows_the_five_newest_first() {
    let players = table();
    let mut book = Book::default();
    book.take((0..7).map(|_| quiz_question()).collect());
    let ids: Vec<u32> = book.sheet(&players).unwrap().entries.iter().map(|e| e.id).collect();
    assert_eq!(ids, [7, 6, 5, 4, 3]);
}
