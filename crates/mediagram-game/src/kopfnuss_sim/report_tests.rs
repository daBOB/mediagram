use super::*;
use crate::kopfnuss_sim::record::{End, HillRecord, Mix, ShowRecord, StepRecord};

fn show(seed: u64, minutes: f64, end: End) -> ShowRecord {
    let step = |title: &str, points: i32| StepRecord { title: title.into(), minutes: minutes / 2.0, fell_out: None, points };
    ShowRecord {
        end,
        minutes,
        steps: vec![step("Qual der Wahl", 3_000), step("Spruchreif", 6_000)],
        totals: vec![6_000, 3_000],
        before_hill: vec![6_000, 3_000],
        hill: Some(HillRecord { rounds: 5, guesses: 1, critical_hits: 0, kept: 2, thrown: 1, winner_start_rank: Some(1) }),
        ..ShowRecord::empty(seed, 2, Mix::Normal)
    }
}

#[test]
fn the_report_counts_and_ranks() {
    let stuck = End::Stuck { step: "Letztes Wort".into(), scene: "…".into() };
    let text = report(&[show(1, 30.0, End::Ceremony), show(2, 40.0, End::Ceremony), show(3, 90.0, End::Ceremony), show(7, 600.0, stuck)]);
    assert!(text.contains("4 shows: 3 finished, 1 stuck, 0 crashed"), "{text}");
    assert!(text.contains("evening: median 40 min, 90th percentile 90, longest 90"), "{text}");
    assert!(text.contains("seed 7"), "the stuck show's seed: {text}");
    assert!(text.contains("Letztes Wort"), "where it stuck: {text}");
}

#[test]
fn the_median_and_percentile_of_one_show_are_that_show() {
    assert_eq!((percentile(&[55.0], 0.5), percentile(&[55.0], 0.9)), (55.0, 55.0));
    assert_eq!((percentile(&[30.0, 40.0, 90.0], 0.5), percentile(&[30.0, 40.0, 90.0], 0.9)), (40.0, 90.0));
}

#[test]
fn the_report_gives_the_totals_at_the_end_and_steps_to_a_tenth() {
    let text = report(&[show(1, 30.0, End::Ceremony)]);
    assert!(text.contains("totals at the end: first median 6000, last median 3000"), "{text}");
    assert!(text.contains("Qual der Wahl      median 15.0"), "{text}");
}
