use super::*;
use crate::kopfnuss_hill_config::HillConfig;
use crate::protocol::{GameSpeed, HillQuiz};

const ANA: PlayerId = 1;
const BEN: PlayerId = 2;
const CEM: PlayerId = 3;

fn trio() -> Vec<Player> {
    [(ANA, "Ana"), (BEN, "Ben"), (CEM, "Cem")].into_iter().map(|(id, name)| Player::for_test(id, name, true)).collect()
}

fn texts(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

fn folge() -> Puzzle {
    Puzzle {
        id: "F".into(),
        quiz: HillQuiz::Folge,
        category: None,
        shown: texts(&["Merkur", "Venus", "Erde"]),
        answers: texts(&["Mars"]),
        rule: Some("Planeten nach Abstand von der Sonne".into()),
    }
}

fn vokale() -> Puzzle {
    Puzzle {
        id: "V".into(),
        quiz: HillQuiz::Vokale,
        category: Some("Deutsche Bundesländer".into()),
        shown: texts(&["BYRN", "HSSN", "SCHSN", "THRNGN"]),
        answers: texts(&["Bayern", "Hessen", "Sachsen", "Thüringen"]),
        rule: None,
    }
}

fn verbindung() -> Puzzle {
    Puzzle {
        id: "C".into(),
        quiz: HillQuiz::Verbindung,
        category: None,
        shown: texts(&["Zweibrücken", "Dreieich", "Viersen", "Neunkirchen"]),
        answers: texts(&["Orte, deren Name mit einer Zahl beginnt"]),
        rule: None,
    }
}

#[test]
fn verbindung_shows_two_of_its_four_things_and_one_more_every_15_seconds() {
    let players = trio();
    let r = round(verbindung(), &players);
    assert_eq!(r.shown(0.0).len(), 2);
    assert_eq!(r.shown(14_999.0).len(), 2);
    assert_eq!(r.shown(15_000.0).len(), 3);
    assert_eq!(r.shown(30_000.0), texts(&["Zweibrücken", "Dreieich", "Viersen", "Neunkirchen"]).as_slice());
    assert_eq!(r.shown(44_000.0).len(), 4);
}

#[test]
fn the_lot_holds_folge_vokale_verbindung_and_twelve_games_of_the_show() {
    use crate::kopfnuss_hill::QUIZZES;
    assert_eq!(QUIZZES.iter().filter(|q| q.is_puzzle()).collect::<Vec<_>>(), [&HillQuiz::Folge, &HillQuiz::Vokale, &HillQuiz::Verbindung]);
    assert_eq!(QUIZZES.iter().filter(|q| !q.is_puzzle()).count(), 12);
    let names: std::collections::BTreeSet<&str> = QUIZZES.iter().map(|q| q.name()).collect();
    assert_eq!(names.len(), 15, "no kind twice");
}

fn round(puzzle: Puzzle, players: &[Player]) -> PuzzleRound {
    PuzzleRound::new(&HillConfig::default(), puzzle, players, 0.0)
}

#[test]
fn folge_shows_one_more_hint_every_15_seconds() {
    let r = round(folge(), &trio());
    assert_eq!(r.shown(0.0), &texts(&["Merkur"])[..]);
    assert_eq!(r.shown(14_999.0).len(), 1);
    assert_eq!(r.shown(15_000.0).len(), 2);
    assert_eq!(r.shown(30_000.0).len(), 3);
    assert_eq!(r.shown(44_999.0).len(), 3);
}

#[test]
fn vokale_shows_all_four_at_once() {
    assert_eq!(round(vokale(), &trio()).shown(0.0).len(), 4);
}

#[test]
fn a_buzz_stops_the_clock_and_a_wrong_answer_resumes_it() {
    let mut r = round(folge(), &trio());
    r.tap(ANA, 0, 10_000.0).unwrap();
    assert_eq!(r.elapsed(17_000.0), 10_000.0, "stopped while Ana answers");
    r.tap(ANA, 1, 13_000.0).unwrap();
    assert_eq!(r.elapsed(13_400.0), 10_000.0, "the gap before the buzzers open does not count");
    assert_eq!(r.elapsed(18_400.0), 15_000.0);
    assert_eq!(r.shown(18_400.0).len(), 2);
}

#[test]
fn right_on_hint_one_pays_3_on_two_2_on_three_1() {
    for (at, points) in [(14_000.0, 3), (16_000.0, 2), (31_000.0, 1)] {
        let mut r = round(folge(), &trio());
        r.tap(ANA, 0, at).unwrap();
        r.tap(ANA, 0, at + 3_000.0).unwrap();
        assert_eq!(r.winner(), Some((ANA, points)), "a buzz at {at}");
    }
}

#[test]
fn points_come_from_the_buzz_not_the_verdict() {
    let mut r = round(vokale(), &trio());
    r.tap(ANA, 0, 14_900.0).unwrap();
    r.tap(ANA, 0, 19_900.0).unwrap();
    assert_eq!(r.winner(), Some((ANA, 3)));
}

#[test]
fn a_verdict_before_the_solution_reaches_the_phone_is_ignored() {
    let mut r = round(folge(), &trio());
    r.tap(ANA, 0, 10_000.0).unwrap();
    assert_eq!(r.tap(ANA, 0, 12_849.0), Err(ActionError::Ignored), "the late half of a double tap on BUZZ");
    assert_eq!(r.tap(ANA, 0, 12_850.0), Ok(()), "a phone clock a little ahead still counts");
}

#[test]
fn the_first_right_answer_ends_the_puzzle() {
    let mut r = round(folge(), &trio());
    r.tap(ANA, 0, 1_000.0).unwrap();
    r.tap(ANA, 0, 4_000.0).unwrap();
    assert!(matches!(r.stage, PuzzleStage::Solution { winner: Some((ANA, 3)), .. }));
    assert_eq!(r.tap(BEN, 0, 4_500.0), Err(ActionError::Ignored));
}

#[test]
fn wrong_is_out_for_this_puzzle() {
    let mut r = round(folge(), &trio());
    r.tap(ANA, 0, 1_000.0).unwrap();
    r.tap(ANA, 1, 4_000.0).unwrap();
    assert_eq!(r.tap(ANA, 0, 5_000.0), Err(ActionError::Ignored));
    assert_eq!(r.tap(BEN, 0, 5_000.0), Ok(()));
}

#[test]
fn no_verdict_counts_as_wrong() {
    let players = trio();
    let mut r = round(folge(), &players);
    r.tap(ANA, 0, 1_000.0).unwrap();
    r.tick(&players, 18_999.0);
    assert!(matches!(r.stage, PuzzleStage::Floor { .. }));
    r.tick(&players, 19_000.0);
    assert!(r.out.contains(&ANA));
    assert!(matches!(r.stage, PuzzleStage::Open { .. }));
}

#[test]
fn nobody_right_in_45_seconds_shows_the_solution_without_a_winner() {
    let players = trio();
    let mut r = round(folge(), &players);
    r.tick(&players, 44_999.0);
    assert!(matches!(r.stage, PuzzleStage::Open { .. }));
    r.tick(&players, 45_000.0);
    assert!(matches!(r.stage, PuzzleStage::Solution { winner: None, .. }));
    assert_eq!(r.shown(45_000.0).len(), 3);
    r.tick(&players, 51_000.0);
    assert!(r.done());
    assert_eq!(r.winner(), None);
}

#[test]
fn when_everyone_is_out_the_solution_comes() {
    let players = trio();
    let mut r = round(vokale(), &players);
    let mut now = 1_000.0;
    for p in [ANA, BEN, CEM] {
        r.tap(p, 0, now).unwrap();
        r.tap(p, 1, now + 3_000.0).unwrap();
        now += 4_000.0;
    }
    r.tick(&players, now);
    assert!(matches!(r.stage, PuzzleStage::Solution { winner: None, .. }));
}

#[test]
fn someone_who_joins_mid_puzzle_cannot_buzz() {
    let mut r = round(folge(), &trio());
    assert_eq!(r.tap(4, 0, 1_000.0), Err(ActionError::Ignored));
}

#[test]
fn the_clocks_stretch_with_the_tempo() {
    let cfg = HillConfig::default().at(GameSpeed::Relaxed);
    assert_eq!((cfg.hint_ms, cfg.window_ms, cfg.guess_ms), (30_000.0, 20_000.0, 40_000.0));
    assert_eq!(cfg.verdict_ms, HillConfig::default().verdict_ms, "how long a verdict may take is no clock of the game");
}
