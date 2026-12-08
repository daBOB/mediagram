use std::collections::HashSet;

use super::*;
use crate::tap_set_rules::Body;

/// What the phone's keys and its name card hold; a word longer than this cannot break.
const TOPIC_MAX_CHARS: usize = 18;
const NAME_MAX_CHARS: usize = 28;
const WORD_MAX_CHARS: usize = 13;

#[test]
fn every_set_has_eight_names_three_to_five_a_topic() {
    assert!(!SETS.is_empty());
    for set in SETS.iter() {
        let (left, right) = (set.names[0].len(), set.names[1].len());
        assert_eq!(left + right, 8, "{}: {left} + {right} names", set.key());
        assert!((3..=5).contains(&left), "{}: {left} names under the left topic", set.key());
    }
}

#[test]
fn no_name_stands_twice_in_a_set() {
    for set in SETS.iter() {
        let mut seen = HashSet::new();
        for name in set.names.iter().flatten() {
            assert!(seen.insert(name.to_lowercase()), "{}: {name} stands twice", set.key());
        }
    }
}

#[test]
fn no_two_sets_share_their_topics() {
    let mut seen = HashSet::new();
    for set in SETS.iter() {
        let mut pair = set.topics.clone().map(|topic| topic.to_lowercase());
        assert_ne!(pair[0], pair[1], "{}: both topics are the same", set.key());
        pair.sort();
        assert!(seen.insert(pair), "{}: these two topics are a set already", set.key());
    }
}

#[test]
fn texts_fit_the_phone() {
    for set in SETS.iter() {
        for topic in &set.topics {
            let chars = topic.chars().count();
            assert!((1..=TOPIC_MAX_CHARS).contains(&chars), "{}: the topic {topic:?} has {chars} characters", set.key());
        }
        for name in set.names.iter().flatten() {
            let chars = name.chars().count();
            assert!((1..=NAME_MAX_CHARS).contains(&chars), "{}: the name {name:?} has {chars} characters", set.key());
        }
        for text in set.topics.iter().chain(set.names.iter().flatten()) {
            assert_eq!(text.trim(), text, "{}: {text:?} starts or ends with a space", set.key());
            for word in text.split_whitespace() {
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
fn a_set_becomes_a_task_with_every_name_under_its_topic() {
    let line = r#"{"topics": ["DC", "Marvel"], "names": [["Batman", "Superman", "Wonder Woman"], ["Iron Man", "Thor", "Hulk", "Spider-Man", "Black Widow"]], "kids": false}"#;
    let set: TopicSet = serde_json::from_str(line).unwrap();
    assert_eq!((set.key(), set.kids()), ("gug:DC|Marvel".to_string(), false));
    let task = set.task();
    assert_eq!((task.title, task.line), ("Gleich und Gleich", "Wohin gehört das?"));
    let Body::Topics { topics, names } = task.body else { panic!() };
    assert_eq!(topics, ["DC", "Marvel"]);
    assert_eq!(names.len(), 8);
    assert!(names.contains(&("Batman".into(), 0)) && names.contains(&("Thor".into(), 1)));
}
