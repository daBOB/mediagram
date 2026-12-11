use std::collections::HashSet;

use super::*;
use crate::tap_set_rules::Body;

/// What one item slab on the phone holds; a word longer than this cannot break.
const ITEM_MAX_CHARS: usize = 38;
const WORD_MAX_CHARS: usize = 16;

fn set(line: &str) -> OrderSet {
    serde_json::from_str(line).unwrap()
}

#[test]
fn no_item_stands_twice_in_a_set_and_no_set_twice_in_the_pack() {
    assert!(!SETS.is_empty());
    let mut keys = HashSet::new();
    for set in SETS.iter() {
        let mut seen = HashSet::new();
        for item in &set.items {
            assert!(seen.insert(item.to_lowercase()), "{}: {item} stands twice", set.key());
        }
        assert!(keys.insert(set.key()), "{}: the set stands twice", set.key());
    }
}

#[test]
fn events_carry_five_years_that_rise_from_item_to_item() {
    for set in SETS.iter().filter(|set| set.kind == OrderKind::Events) {
        assert_eq!(set.years.len(), 5, "{}: {} years for five events", set.key(), set.years.len());
        assert!(set.years.is_sorted_by(|a, b| a < b), "{}: the years {:?} do not rise, or two events share one", set.key(), set.years);
    }
}

#[test]
fn sentences_carry_no_years() {
    for set in SETS.iter().filter(|set| set.kind == OrderKind::Sentence) {
        assert!(set.years.is_empty(), "{}: a sentence has no years", set.key());
    }
}

#[test]
fn texts_fit_the_phone() {
    for set in SETS.iter() {
        for item in &set.items {
            let chars = item.chars().count();
            assert!((1..=ITEM_MAX_CHARS).contains(&chars), "{}: the item {item:?} has {chars} characters", set.key());
            assert_eq!(item.trim(), item, "{}: {item:?} starts or ends with a space", set.key());
            for word in item.split_whitespace() {
                assert!(word.chars().count() <= WORD_MAX_CHARS, "{}: the word {word:?} is too long to fit", set.key());
            }
        }
    }
}

#[test]
fn at_least_sixteen_sets_are_marked_for_kids() {
    let marked = SETS.iter().filter(|set| set.kids).count();
    assert!(marked >= 16, "only {marked} sets are marked for kids; a long kids game needs sixteen to vary");
}

#[test]
fn years_read_the_german_way() {
    assert_eq!([year_text(1969), year_text(-44)], ["1969", "44 v. Chr."]);
}

#[test]
fn an_event_set_becomes_a_task_with_its_years_as_notes() {
    let set = set(
        r#"{"kind": "events", "items": ["Untergang der Titanic", "Erste Mondlandung", "Fall der Berliner Mauer", "Der Euro kommt als Bargeld", "Das erste iPhone"], "years": [1912, 1969, 1989, 2002, 2007], "kids": false}"#,
    );
    assert!(set.key().starts_with("drn:Untergang der Titanic|Erste Mondlandung|"));
    let task = set.task(&mut rand::rng());
    assert_eq!((task.title, task.line), ("Der Reihe nach", "Was war zuerst?"));
    let Body::Order { items } = task.body else { panic!() };
    assert_eq!((items.len(), items[0].clone()), (5, ("Untergang der Titanic".to_string(), "1912".to_string())));
}

#[test]
fn a_sentence_becomes_a_task_without_notes() {
    let set = set(r#"{"kind": "sentence", "items": ["Wer anderen", "eine Grube gräbt,", "fällt", "selbst", "hinein."], "kids": true}"#);
    assert!(set.kids());
    let task = set.task(&mut rand::rng());
    assert_eq!(task.line, "Wie geht der Satz?");
    let Body::Order { items } = task.body else { panic!() };
    assert!(items.iter().all(|(_, note)| note.is_empty()));
    assert_eq!(items[4].0, "hinein.");
}
