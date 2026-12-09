use crate::game::ViewCtx;
use crate::kopfnuss_hill::Hill;
use crate::kopfnuss_hill::tests::{ANA, BEN, CEM, hill, people, skip_window, solve};
use crate::kopfnuss_hill_material::PUZZLES;
use crate::kopfnuss_puzzle::PuzzleStage;
use crate::kopfnuss_hill::Moment;
use crate::protocol::{HillClimb, HillClock, HillMoment, HillQuiz, PhoneScreen};
use crate::room_seats::Player;

fn view(players: &[Player], now: f64) -> ViewCtx<'_> {
    ViewCtx { now, players, leader: None }
}

/// A hill whose first round plays two Folge puzzles; returns it at its first puzzle and when that opened.
fn at_folge(players: &[Player]) -> (Hill, f64) {
    let mut h = hill(players, &[]);
    h.quiz = HillQuiz::Folge;
    h.puzzles = PUZZLES.iter().filter(|p| p.quiz == HillQuiz::Folge).take(2).cloned().collect();
    skip_window(&mut h, players, 0.0);
    let Some(PuzzleStage::Open { since }) = h.puzzle.as_ref().map(|p| p.stage) else { panic!("no puzzle open") };
    (h, since)
}

#[test]
fn the_scene_never_shows_a_hint_early() {
    let players = people(&[3, 2, 1]);
    let (h, t) = at_folge(&players);
    let shown = |now| match h.scene(now) {
        HillMoment::Puzzle { shown, .. } => shown,
        other => panic!("{other:?}"),
    };
    assert_eq!(shown(t + 14_999.0).len(), 1);
    assert_eq!(shown(t + 15_000.0).len(), 2);
    for p in [ANA, BEN, CEM] {
        let phone = format!("{:?}", h.phone(&view(&players, t + 30_000.0), p));
        assert!(h.puzzles[0].shown.iter().all(|hint| !phone.contains(hint.as_str())), "{phone}");
    }
}

#[test]
fn the_answer_reaches_nobody_before_the_solution() {
    let players = people(&[3, 2, 1]);
    let (mut h, t) = at_folge(&players);
    let answer = h.puzzles[0].answers[0].clone();
    h.tap(ANA, 0, t + 1_000.0).unwrap();
    let phone = |p, now| format!("{:?}", h.phone(&view(&players, now), p));
    assert!(!phone(ANA, t + 3_999.0).contains(&answer), "on Ana's phone only once the solution is due");
    assert!(phone(ANA, t + 4_000.0).contains(&answer));
    assert!(!phone(BEN, t + 4_000.0).contains(&answer));
    let HillMoment::Puzzle { solution, .. } = h.scene(t + 4_000.0) else { panic!() };
    assert_eq!(solution, None, "the TV gets it only with the solution");
}

#[test]
fn a_holder_picks_a_power_play_then_a_target() {
    let players = people(&[3, 2, 1]);
    let mut h = hill(&players, &[(ANA, 2)]);
    let ana = |h: &Hill| match h.phone(&view(&players, 0.0), ANA) {
        PhoneScreen::Choice { prompt, options, .. } => (prompt.unwrap(), options.into_iter().map(|o| o.label).collect::<Vec<_>>()),
        other => panic!("{other:?}"),
    };
    assert_eq!(ana(&h), ("Dein Power-Play (2 im Beutel)".into(), vec!["Ausrutscher".into(), "Bremsklotz".into()]));
    h.tap(ANA, 0, 100.0).unwrap();
    assert_eq!(ana(&h), ("Ausrutscher: auf wen?".into(), vec!["Ben".into(), "Cem".into()]));
    let ben = h.phone(&view(&players, 0.0), BEN);
    assert!(matches!(&ben, PhoneScreen::Wait { text: Some(t), .. } if t == "Kein Power-Play im Beutel"), "{ben:?}");
}

#[test]
fn the_two_guessers_get_the_keypad_and_the_rest_wait() {
    let players = people(&[3, 2, 1]);
    let mut h = hill(&players, &[]);
    let now = skip_window(&mut h, &players, 0.0);
    let now = solve(&mut h, &players, ANA, now + 1_000.0);
    solve(&mut h, &players, BEN, now + 1_000.0);
    assert!(matches!(h.phone(&view(&players, 0.0), ANA), PhoneScreen::Estimate { .. }));
    let cem = h.phone(&view(&players, 0.0), CEM);
    assert!(matches!(&cem, PhoneScreen::Wait { title, .. } if title == "Ana und Ben schätzen"), "{cem:?}");
}

#[test]
fn the_clock_stops_on_the_floor() {
    let players = people(&[3, 2, 1]);
    let (mut h, t) = at_folge(&players);
    let clock = |h: &Hill, now| match h.scene(now) {
        HillMoment::Puzzle { clock, .. } => clock,
        other => panic!("{other:?}"),
    };
    assert_eq!(clock(&h, t + 5_000.0), HillClock::Running { ends_at: t + 15_000.0 });
    h.tap(ANA, 0, t + 5_000.0).unwrap();
    assert_eq!(clock(&h, t + 8_000.0), HillClock::Stopped { left_ms: 10_000.0 });
}

#[test]
fn the_tv_shows_each_climb_after_its_bremskloetze() {
    let players = people(&[3, 2, 1]);
    let mut h = hill(&players, &[]);
    (h.first, h.second, h.moment) = (Some(ANA), vec![BEN], Moment::Moved { ends_at: 9_000.0 });
    h.brakes.insert(ANA, 2);
    let climbs = vec![HillClimb { player: ANA, steps: 0, braked: 2 }, HillClimb { player: BEN, steps: 1, braked: 0 }];
    assert_eq!(h.scene(0.0), HillMoment::Moved { climbs, ends_at: 9_000.0 });
}

#[test]
fn the_window_says_who_may_throw() {
    let players = people(&[3, 2, 1]);
    let nobody = hill(&players, &[]).scene(0.0);
    assert!(matches!(&nobody, HillMoment::Window { holders, .. } if holders.is_empty()), "{nobody:?}");
    let ben = hill(&players, &[(BEN, 1)]).scene(0.0);
    assert!(matches!(&ben, HillMoment::Window { holders, .. } if holders == &[BEN]), "{ben:?}");
}
