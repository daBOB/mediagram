use std::collections::HashMap;

use super::*;
use rand::SeedableRng;

fn q(category: &str, n: usize) -> Question {
    Question {
        category: category.into(),
        text: format!("{category} {n}?"),
        correct: "ja".into(),
        wrong: ["a".into(), "b".into(), "c".into()],
        image: None,
    }
}

/// `per` questions in each of `cats`.
fn pack(cats: &[&str], per: usize) -> Arc<Vec<Question>> {
    Arc::new(cats.iter().flat_map(|c| (0..per).map(move |n| q(c, n))).collect())
}

fn used() -> Arc<Asked> {
    Arc::default()
}

fn rng() -> StdRng {
    StdRng::seed_from_u64(3)
}

#[test]
fn offers_distinct_categories_with_enough_left() {
    let s = QuestionSupply::new(pack(&["A", "B", "C", "D"], 5), vec![], used(), 0);
    let offer = s.offer(&mut rng(), 3, 3);
    assert_eq!(offer.len(), 3);
    let mut sorted = offer.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted.len(), 3, "distinct");
    assert!(offer.iter().all(|c| s.left(c) >= 3));
}

#[test]
fn take_never_repeats_and_marks_asked() {
    let shared = used();
    let mut s = QuestionSupply::new(pack(&["A"], 6), vec![], shared.clone(), 0);
    let first = s.take("A", 3, &mut rng());
    let second = s.take("A", 3, &mut rng());
    assert_eq!((first.len(), second.len()), (3, 3));
    assert!(first.iter().all(|f| second.iter().all(|g| g.text != f.text)));
    assert_eq!(s.left("A"), 0);
    assert_eq!(shared.lock().len(), 6, "the night remembers them");
}

#[test]
fn a_drained_category_is_no_longer_offered() {
    let mut s = QuestionSupply::new(pack(&["A", "B"], 4), vec![], used(), 0);
    s.take("A", 3, &mut rng());
    assert_eq!(s.offer(&mut rng(), 3, 3), vec!["B".to_string()]);
}

#[test]
fn film_questions_land_in_their_own_category() {
    let films = vec![q("Regie", 0), q("Filmszene", 1), q("Besetzung", 2)];
    let mut s = QuestionSupply::new(pack(&[], 0), films, used(), 0);
    assert_eq!(s.offer(&mut rng(), 3, 3), vec![FILMS.to_string()]);
    let taken = s.take(FILMS, 3, &mut rng());
    assert!(taken.iter().all(|t| t.category == FILMS));
    assert!(s.offer(&mut rng(), 3, 3).is_empty(), "empty supply offers nothing");
}

#[test]
fn a_spent_night_starts_the_general_pack_over() {
    let shared = used();
    let general = pack(&["A"], 4);
    shared.lock().extend(general.iter().map(|g| g.text.clone()));
    shared.lock().insert("year:film-key".into());
    let s = QuestionSupply::new(general, vec![], shared.clone(), 3);
    assert_eq!(s.left("A"), 4);
    assert!(shared.lock().contains("year:film-key"), "film history is kept");
}

#[test]
fn deck_draws_from_any_category_once() {
    let mut s = QuestionSupply::new(pack(&["A", "B"], 3), vec![], used(), 0);
    let deck = s.deck(5, &mut rng());
    assert_eq!(deck.len(), 5);
    assert_eq!(s.left("A") + s.left("B"), 1);
}


/// Open questions in A, insider questions in the other categories, `per` each, titled "Show <category>".
fn insider_pack(insider: &[&str], per: usize) -> (Arc<Vec<Question>>, Arc<HashMap<String, String>>) {
    let mut cats = vec!["A"];
    cats.extend_from_slice(insider);
    let all = pack(&cats, per);
    let titles = all.iter().filter(|q| q.category != "A").map(|q| (q.text.clone(), format!("Show {}", q.category))).collect();
    (all, Arc::new(titles))
}

#[test]
fn after_the_split_no_open_round_or_deck_asks_an_insider_question() {
    let (all, titles) = insider_pack(&["B"], 3);
    let mut s = QuestionSupply::new(all, vec![], used(), 0).split_insider(titles);
    assert_eq!(s.offer(&mut rng(), 3, 1), vec!["A".to_string()]);
    assert!(s.deck(10, &mut rng()).iter().all(|q| q.category == "A"));
}

#[test]
fn an_insider_question_comes_with_its_title() {
    let (all, titles) = insider_pack(&["B"], 3);
    let mut s = QuestionSupply::new(all, vec![], used(), 0).split_insider(titles);
    let (question, title) = s.take_insider("B", &mut rng()).expect("one");
    assert_eq!((question.category.as_str(), title.as_str()), ("B", "Show B"));
    assert!(s.history().contains(&question.text));
}

#[test]
fn insider_doors_are_always_four_and_spent_categories_start_over() {
    let (all, titles) = insider_pack(&["C", "D", "E", "F", "G", "H"], 2);
    let asked = used();
    asked.lock().extend(all.iter().filter(|q| ["C", "D", "E", "F"].contains(&q.category.as_str())).map(|q| q.text.clone()));
    let mut s = QuestionSupply::new(all, vec![], asked.clone(), 0).split_insider(titles);
    let doors = s.offer_insider(4, &mut rng());
    assert_eq!(doors.len(), 4);
    assert!(!doors.contains(&"A".to_string()));
    assert!(asked.lock().iter().all(|k| !k.starts_with('C')), "the spent categories started over");
}

#[test]
fn a_spent_open_pack_starts_over_though_the_insider_questions_are_unasked() {
    let (all, titles) = insider_pack(&["B", "C"], 4);
    let asked = used();
    asked.lock().extend(all.iter().filter(|q| q.category == "A").map(|q| q.text.clone()));
    let insider_asked = all.iter().find(|q| q.category == "B").unwrap().text.clone();
    asked.lock().insert(insider_asked.clone());
    let s = QuestionSupply::new(all, vec![], asked.clone(), 3).split_insider(titles);
    assert_eq!(s.left("A"), 4, "the open questions start over");
    assert!(asked.lock().contains(&insider_asked), "the insider history is kept");
}
