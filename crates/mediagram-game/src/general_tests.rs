use super::*;

#[test]
fn general_pack_is_well_formed() {
    let entries = general_pack_entries();
    assert!(!entries.is_empty());
    for e in &entries {
        assert!(!e.category.is_empty() && !e.text.is_empty(), "{e:?}");
    }
    assert_eq!(general_pack().len(), entries.len());
}

fn assert_sourced_and_well_formed(entries: &[GeneralEntry], categories: &[&str]) {
    let texts: std::collections::HashSet<_> = entries.iter().map(|q| &q.text).collect();
    assert_eq!(texts.len(), entries.len(), "texts are unique");
    for q in entries {
        let mut options = vec![&q.correct, &q.wrong[0], &q.wrong[1], &q.wrong[2]];
        options.sort();
        options.dedup();
        assert_eq!(options.len(), 4, "options must be distinct: {}", q.text);
        assert!(categories.contains(&q.category.as_str()), "{}", q.text);
        assert!(q.text.ends_with('?') && q.text.chars().count() <= 140, "{}", q.text);
        assert!(q.source.starts_with("https://"), "{}", q.text);
        if let Some(file) = &q.image {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("client/public").join(IMAGE_DIR).join(file);
            assert!(path.is_file(), "{} shows {file}, which is not in client/public/{IMAGE_DIR}", q.text);
            assert!(q.image_source.as_deref().is_some_and(|s| s.starts_with("https://")), "{} has no image source", q.text);
        }
        assert!(
            std::iter::once(&q.correct).chain(&q.wrong).all(|o| !o.is_empty() && o.chars().count() <= 40),
            "{}",
            q.text
        );
    }
}

#[test]
fn pack_entries_are_sourced_and_well_formed() {
    assert_sourced_and_well_formed(&general_pack_entries(), &CATEGORIES);
}

#[test]
fn adult_questions_are_their_own_category_in_the_general_file() {
    let adult = adult_pack_entries();
    assert!(adult.len() >= 40, "{}", adult.len());
    assert_sourced_and_well_formed(&adult, &[ADULT_CATEGORY]);
    assert!(!CATEGORIES.contains(&ADULT_CATEGORY), "never in the general pack's categories");
    let general: std::collections::HashSet<_> = general_pack_entries().into_iter().map(|q| q.text).collect();
    assert!(adult.iter().all(|q| !general.contains(&q.text)));
    assert_eq!(adult_pack().len(), adult.len());
}

#[test]
fn pack_has_300_questions() {
    assert!(general_pack_entries().len() >= 300);
}

#[test]
fn a_question_with_a_picture_shows_it_from_the_app_files() {
    let entry: GeneralEntry = serde_json::from_str(
        r#"{"category": "Kunst & Literatur", "text": "Wer malte die „Mona Lisa“?", "correct": "Leonardo da Vinci",
            "wrong": ["Raffael", "Tizian", "Michelangelo"], "source": "https://x", "image": "mona-lisa.webp", "image_source": "https://y"}"#,
    )
    .unwrap();
    assert_eq!(questions(vec![entry])[0].image.as_deref(), Some("/fragen/mona-lisa.webp"));
}

#[test]
fn a_question_without_a_picture_has_none() {
    assert!(general_pack().iter().any(|q| q.image.is_none()));
}

#[test]
fn insider_questions_carry_their_title() {
    assert!(INSIDER.len() >= 1000, "{} insider questions", INSIDER.len());
    let (_, title) = INSIDER.iter().find(|(text, _)| text.contains("Polk High")).expect("the Al Bundy question");
    assert_eq!(title, "Eine schrecklich nette Familie");
}
