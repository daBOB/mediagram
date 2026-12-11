use super::*;

#[test]
fn the_show_runs_in_the_order_he_set() {
    let titles: Vec<&str> = SHOW.iter().map(|s| s.title).collect();
    assert_eq!(
        titles,
        [
            "Qual der Wahl", "Kritzelei", "Gleich und Gleich", "Qual der Wahl", "Der Reihe nach", "Stammpublikum", "Spruchreif",
            "Poster-Raten", "Grenzfall", "Letztes Wort", "Hot Seat", "Preisfrage", "Eulenspiegel", "Im Bilde", "Gipfelsturm",
        ]
    );
    assert_eq!(SHOW[5].kind, StepKind::Questions { count: 2, insider: true });
    assert_eq!(SHOW[10].kind, StepKind::HotSeat);
    assert_eq!(SHOW[14].kind, StepKind::Climb);
}

#[test]
fn questions_are_numbered_one_to_ten_across_the_show() {
    let numbers = |step: usize, count: u8| (0..count).map(|asked| question_number(step, asked)).collect::<Vec<_>>();
    assert_eq!(numbers(0, 3), [Some(1), Some(2), Some(3)]);
    assert_eq!(numbers(2, 1), [Some(4)]);
    assert_eq!(numbers(3, 3), [Some(5), Some(6), Some(7)]);
    assert_eq!(numbers(4, 1), [Some(8)]);
    assert_eq!(numbers(5, 2), [Some(9), Some(10)]);
    assert_eq!([question_number(1, 0), question_number(6, 0), question_number(14, 0)], [None, None, None]);
    assert_eq!(QUESTIONS, 10);
}
