use super::board::{Board, Kind, Stop};
use super::walk::{walk, Halt};

#[test]
fn landing_on_a_zahltag_is_told_apart_from_passing_it() {
    let b = Board::new(1.0);
    // Ausbildung (branch 1 at Start) begins with a Zahltag
    let landed = walk(&b, b.start(), 1, Some(1));
    assert_eq!((landed.paydays, landed.landed_on_payday(&b)), (1, true));
    let passed = walk(&b, b.start(), 2, Some(1));
    assert_eq!((passed.paydays, passed.landed_on_payday(&b)), (1, false));
    assert_eq!(b.fields[passed.to].kind, Kind::Action);
}

#[test]
fn a_walk_halts_at_a_fork_without_a_way_at_a_stop_and_at_the_end() {
    let b = Board::new(1.0);
    assert_eq!(walk(&b, b.start(), 5, None).halt, Halt::Fork { left: 5 });
    let to_exam = walk(&b, b.start(), 10, Some(0));
    assert_eq!((to_exam.halt, b.fields[to_exam.to].stop), (Halt::Stop, Some(Stop::Exam)));
    assert_eq!(to_exam.path.len(), 8, "seven Studium fields, then the exam");
    let before_end = b.fields.iter().position(|f| f.next.iter().any(|&n| b.is_end(n))).unwrap();
    assert_eq!(walk(&b, before_end, 10, None).halt, Halt::Home);
}
