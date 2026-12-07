use super::*;
use rand::{rngs::StdRng, SeedableRng};
use std::collections::HashSet;

#[test]
fn the_list_has_300_words_and_100_for_kids() {
    assert!(WORDS.len() >= 300, "{}", WORDS.len());
    assert!(WORDS.iter().filter(|(_, kid)| *kid).count() >= 100);
}

#[test]
fn no_word_appears_twice() {
    let set: HashSet<String> = WORDS.iter().map(|(w, _)| w.to_lowercase()).collect();
    assert_eq!(set.len(), WORDS.len());
}

#[test]
fn words_are_tidy_nouns() {
    for (w, _) in WORDS {
        assert_eq!(w.trim(), *w, "{w:?}");
        assert!(w.chars().next().is_some_and(char::is_uppercase), "{w:?}");
    }
}

#[test]
fn a_kids_deck_holds_only_kid_words() {
    let deck = kids_deck(&mut StdRng::seed_from_u64(1));
    assert!(deck.len() >= 100);
    for w in deck {
        assert!(WORDS.iter().any(|(x, kid)| *x == w && *kid), "{w}");
    }
}

#[test]
fn a_topic_deck_never_repeats_and_stays_in_its_topic() {
    for seed in 0..40 {
        let (topic, deck) = topic_deck(&mut StdRng::seed_from_u64(seed));
        assert_eq!(deck.iter().collect::<HashSet<_>>().len(), deck.len());
        let words = TOPICS.iter().find(|(t, _)| *t == topic).unwrap().1;
        assert!(deck.iter().all(|w| words.contains(w)), "{topic}");
        assert_eq!(deck.len(), words.len());
    }
}

#[test]
fn every_topic_holds_more_words_than_the_longest_game_has_turns() {
    // Eight players once or four twice, at the long length: 12 turns.
    for (topic, words) in TOPICS {
        assert!(words.len() >= 28, "{topic}: {}", words.len());
    }
}

#[test]
fn topics_cover_every_listed_word_and_use_no_word_twice() {
    let all: Vec<&str> = TOPICS.iter().flat_map(|(_, w)| w.iter().copied()).collect();
    assert_eq!(all.iter().collect::<HashSet<_>>().len(), all.len());
    for (w, _) in WORDS {
        assert!(all.contains(w), "{w} is in no topic");
    }
    for w in &all {
        assert!(w.chars().next().is_some_and(char::is_uppercase) && w.trim() == *w, "{w:?}");
    }
}
