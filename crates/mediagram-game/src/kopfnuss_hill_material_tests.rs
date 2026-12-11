use std::collections::HashSet;

use rand::SeedableRng;
use rand::rngs::StdRng;

use super::*;
use crate::protocol::HillQuiz;

fn rng() -> StdRng {
    StdRng::seed_from_u64(7)
}

fn key(p: &Puzzle) -> String {
    format!("sde:{}", p.id)
}

#[test]
fn the_pack_holds_20_vokale_29_folge_and_30_verbindung() {
    let of = |quiz| PUZZLES.iter().filter(|p| p.quiz == quiz).count();
    assert_eq!((of(HillQuiz::Vokale), of(HillQuiz::Folge), of(HillQuiz::Verbindung)), (20, 29, 30));
    for p in PUZZLES.iter() {
        match p.quiz {
            HillQuiz::Vokale => {
                assert_eq!((p.shown.len(), p.answers.len()), (4, 4), "{}", p.id);
                assert!(p.category.is_some(), "{}", p.id);
            }
            HillQuiz::Folge => {
                assert_eq!((p.shown.len(), p.answers.len()), (3, 1), "{}", p.id);
                assert!(p.rule.is_some(), "{}", p.id);
            }
            HillQuiz::Verbindung => assert_eq!((p.shown.len(), p.answers.len()), (4, 1), "{}", p.id),
            _ => panic!("{} is a game of the show, not a puzzle", p.id),
        }
    }
}

#[test]
fn twenty_nine_estimates_fit_the_keypad() {
    assert_eq!(ESTIMATES.len(), 29);
    for left_out in ["-89,2", "500810", "213400000"] {
        assert!(ESTIMATES.iter().all(|e| e.answer != left_out), "{left_out} is past the keypad");
    }
}

#[test]
fn estimates_read_german_numbers() {
    assert_eq!(hundredths("11,7"), Some(1170));
    assert_eq!(hundredths("1971"), Some(197_100));
    assert_eq!(hundredths("14,55"), Some(1455));
    assert_eq!(hundredths("500810"), Some(50_081_000));
    assert_eq!(hundredths("-89,2"), None);
    assert_eq!(hundredths("1,234"), None);
}

#[test]
fn drawn_puzzles_are_of_the_kind_and_marked() {
    let mut used = HashSet::new();
    let drawn = draw_puzzles(HillQuiz::Folge, 2, &mut rng(), &mut used);
    assert_eq!(drawn.len(), 2);
    assert!(drawn.iter().all(|p| p.quiz == HillQuiz::Folge));
    assert!(drawn.iter().all(|p| used.contains(&key(p))));
    assert_eq!(used.len(), 2);
}

#[test]
fn a_kind_repeats_nothing_until_it_is_spent() {
    let (mut used, mut seen) = (HashSet::new(), HashSet::new());
    for _ in 0..14 {
        for p in draw_puzzles(HillQuiz::Folge, 2, &mut rng(), &mut used) {
            assert!(seen.insert(p.id.clone()), "{} came twice", p.id);
        }
    }
}

#[test]
fn a_spent_kind_starts_over_and_keeps_other_history() {
    let mut used: HashSet<String> = PUZZLES.iter().filter(|p| p.quiz == HillQuiz::Folge).map(key).collect();
    let vokale = PUZZLES.iter().find(|p| p.quiz == HillQuiz::Vokale).expect("a Vokale puzzle");
    used.insert(key(vokale));
    used.insert("bild:x.webp".into());
    let drawn = draw_puzzles(HillQuiz::Folge, 2, &mut rng(), &mut used);
    assert_eq!(drawn.len(), 2);
    assert!(used.contains("bild:x.webp") && used.contains(&key(vokale)));
    assert_eq!(used.iter().filter(|k| k.starts_with("sde:")).count(), 3, "the Vokale one and the two new Folge");
}

#[test]
fn an_estimate_comes_again_only_when_all_were_asked() {
    let mut used = HashSet::new();
    let first = draw_estimate(&mut rng(), &mut used).expect("an estimate");
    assert!(used.contains(&format!("schaetzung:{}", first.text)));
    let mut all: HashSet<String> = ESTIMATES.iter().map(|e| format!("schaetzung:{}", e.text)).collect();
    all.insert("bild:y".into());
    assert!(draw_estimate(&mut rng(), &mut all).is_some());
    assert!(all.contains("bild:y"));
    assert_eq!(all.iter().filter(|k| k.starts_with("schaetzung:")).count(), 1);
}
