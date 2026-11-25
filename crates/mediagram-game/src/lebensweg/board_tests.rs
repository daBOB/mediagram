use std::collections::HashMap;

use super::board::{Board, Kind, Stop, FORKS, MORE};

fn count(b: &Board) -> HashMap<Kind, usize> {
    let mut c = HashMap::new();
    for f in &b.fields {
        *c.entry(f.kind).or_insert(0) += 1;
    }
    c
}

/// Every route from Start to the end: the fields entered on it (STOPs and the finish counted, Start not).
fn routes(b: &Board) -> Vec<usize> {
    fn go(b: &Board, at: usize, len: usize, out: &mut Vec<usize>) {
        match b.fields[at].next.as_slice() {
            [] => out.push(len),
            next => next.iter().for_each(|&n| go(b, n, len + 1, out)),
        }
    }
    let mut out = Vec::new();
    go(b, b.start(), 0, &mut out);
    out
}

#[test]
fn at_factor_one_the_board_is_the_users_2021_board() {
    let b = Board::new(1.0);
    let c = count(&b);
    let want = [(Kind::Action, 60), (Kind::Payday, 16), (Kind::Invest, 10), (Kind::Friend, 8), (Kind::House, 8), (Kind::Career, 7), (Kind::Pet, 5), (Kind::Baby, 2), (Kind::Twins, 1), (Kind::Stop, 7)];
    for (k, n) in want {
        assert_eq!(c.get(&k), Some(&n), "{k:?}");
    }
    assert_eq!(b.fields.len(), 124, "117 fields, 5 STOPPs, the finish, and Start");
    let r = routes(&b);
    assert_eq!((r.iter().min(), r.iter().max()), (Some(&67), Some(&95)), "the photo's shortest and longest route");
    assert_eq!(r.len(), 32, "five forks, two ways each");
}

#[test]
fn every_route_ends_at_ruhestand_and_every_fork_follows_its_stop() {
    for more in [1.0, MORE] {
        let b = Board::new(more);
        let ends: Vec<usize> = (0..b.fields.len()).filter(|&f| b.is_end(f)).collect();
        assert_eq!(ends.len(), 1);
        assert_eq!(b.fields[ends[0]].stop, Some(Stop::Retire));
        for (k, &stop) in FORKS.iter().enumerate() {
            let at = b.fields.iter().position(|f| f.stop == Some(stop)).unwrap();
            let next = &b.fields[at].next;
            assert_eq!(next.len(), 2, "{stop:?} splits the road");
            for (i, &n) in next.iter().enumerate() {
                assert_eq!((b.fields[n].fork, b.fields[n].branch), (Some(k), Some(i as u8)), "{stop:?} branch {i}");
            }
        }
        let exam = b.fields.iter().find(|f| f.stop == Some(Stop::Exam)).unwrap();
        assert_eq!((exam.fork, exam.branch), (Some(0), Some(0)), "only the Studium cars pass the exam");
    }
}

#[test]
fn stretched_the_chances_to_buy_stay_and_a_forks_lead_in_zahltage_grows() {
    let (one, b) = (Board::new(1.0), Board::new(MORE));
    assert_eq!(b.fields.len(), 160);
    let (c1, c) = (count(&one), count(&b));
    for k in [Kind::Invest, Kind::House] {
        assert_eq!(c[&k], c1[&k], "{k:?}: a chance to buy never comes twice");
    }
    for k in [Kind::Payday, Kind::Friend, Kind::Pet, Kind::Baby, Kind::Twins, Kind::Career] {
        let want = c1[&k] as f64 * MORE;
        assert!((c[&k] as f64 - want).abs() <= 1.0, "{k:?}: {} fields, {want:.1} wanted", c[&k]);
    }
    let paydays = |b: &Board, k: usize, br: u8| b.fields.iter().filter(|f| f.fork == Some(k) && f.branch == Some(br) && f.kind == Kind::Payday).count();
    for k in 0..FORKS.len() {
        let (was, now) = ([paydays(&one, k, 0), paydays(&one, k, 1)], [paydays(&b, k, 0), paydays(&b, k, 1)]);
        assert_eq!(now.iter().min(), was.iter().min(), "fork {k}: the branch with fewer Zahltage keeps them");
        let lead = (was[0].abs_diff(was[1]) as f64 * MORE).round() as usize;
        assert_eq!(now[0].abs_diff(now[1]), lead, "fork {k}: the lead in Zahltage grows with the board");
    }
    assert_eq!([paydays(&b, 0, 0), paydays(&b, 0, 1)], [0, 3], "Ausbildung's two Zahltage against none become three");
    let r = routes(&b);
    assert!(r.iter().all(|&n| (85..=125).contains(&n)), "{r:?}");
}
