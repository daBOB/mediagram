use std::collections::BTreeMap;

use super::*;

const ANA: PlayerId = 1;
const BEN: PlayerId = 2;
const CEM: PlayerId = 3;
const DANA: PlayerId = 4;

fn steps(of: &[(PlayerId, u8)]) -> BTreeMap<PlayerId, u8> {
    of.iter().copied().collect()
}

fn slip(from: PlayerId, to: PlayerId) -> HillThrow {
    HillThrow { from, to, play: HillPlay::Ausrutscher }
}

fn brake(from: PlayerId, to: PlayerId) -> HillThrow {
    HillThrow { from, to, play: HillPlay::Bremsklotz }
}

#[test]
fn start_is_the_share_of_the_leaders_points() {
    assert_eq!(start_step(14_000, 14_000, 10), 10);
    assert_eq!(start_step(7_000, 14_000, 10), 5);
    assert_eq!(start_step(500, 14_000, 10), 1, "nobody starts below step 1");
    assert_eq!(start_step(0, 0, 10), 10, "nobody scored: everyone leads");
    assert_eq!(start_step(-200, 14_000, 10), 1);
}

#[test]
fn ausrutscher_slips_a_step_and_bremsklotz_takes_one_off_the_climb() {
    let mut s = steps(&[(ANA, 15), (BEN, 9), (CEM, 7)]);
    let (brakes, critical) = land_throws(&mut s, &[ANA, BEN, CEM], &[slip(BEN, ANA), brake(CEM, ANA)]);
    assert_eq!((s[&ANA], critical.len()), (14, 0));
    assert_eq!(climb(&mut s, Some(ANA), &[], &brakes, 20), None);
    assert_eq!(s[&ANA], 15, "first climbs 2, the Bremsklotz takes 1 off");
}

#[test]
fn every_other_player_on_the_leader_is_a_critical_hit() {
    let mut s = steps(&[(ANA, 15), (BEN, 9), (CEM, 7)]);
    let (_, critical) = land_throws(&mut s, &[ANA, BEN, CEM], &[slip(BEN, ANA), slip(CEM, ANA)]);
    assert_eq!((s[&ANA], critical), (1, vec![ANA]));
}

#[test]
fn with_two_players_one_ausrutscher_is_one_step() {
    let mut s = steps(&[(ANA, 15), (BEN, 9)]);
    let (_, critical) = land_throws(&mut s, &[ANA, BEN], &[slip(BEN, ANA)]);
    assert_eq!((s[&ANA], critical.len()), (14, 0));
}

#[test]
fn some_of_the_others_cost_a_step_each() {
    let mut s = steps(&[(ANA, 15), (BEN, 9), (CEM, 7), (DANA, 5)]);
    land_throws(&mut s, &[ANA, BEN, CEM, DANA], &[slip(BEN, ANA), slip(CEM, ANA)]);
    assert_eq!(s[&ANA], 13);
}

#[test]
fn two_on_top_either_can_be_hit() {
    let mut s = steps(&[(ANA, 15), (BEN, 15), (CEM, 8), (DANA, 6)]);
    let (_, critical) = land_throws(&mut s, &[ANA, BEN, CEM, DANA], &[slip(BEN, ANA), slip(CEM, ANA), slip(DANA, ANA)]);
    assert_eq!((s[&ANA], s[&BEN], critical), (1, 15, vec![ANA]));
}

#[test]
fn a_critical_hit_counts_only_who_is_here() {
    let mut s = steps(&[(ANA, 15), (BEN, 9), (CEM, 7), (DANA, 6)]);
    land_throws(&mut s, &[ANA, BEN, CEM], &[slip(BEN, ANA), slip(CEM, ANA)]);
    assert_eq!(s[&ANA], 1, "Dana has left the table");
}

#[test]
fn nobody_slips_below_step_1() {
    let mut s = steps(&[(ANA, 15), (BEN, 2), (CEM, 3), (DANA, 4)]);
    land_throws(&mut s, &[ANA, BEN, CEM, DANA], &[slip(ANA, BEN), slip(CEM, BEN), slip(DANA, BEN)]);
    assert_eq!(s[&BEN], 1);
}

#[test]
fn two_bremskloetze_stop_a_first_place() {
    let mut s = steps(&[(ANA, 10), (BEN, 5), (CEM, 5)]);
    let (brakes, _) = land_throws(&mut s, &[ANA, BEN, CEM], &[brake(BEN, ANA), brake(CEM, ANA)]);
    climb(&mut s, Some(ANA), &[BEN], &brakes, 20);
    assert_eq!((s[&ANA], s[&BEN]), (10, 6));
}

#[test]
fn placing_follows_the_design_table() {
    let settled = |first, second: &[PlayerId]| Placing::Settled { first, second: second.to_vec() };
    assert_eq!(place(&[(ANA, 6)]), settled(Some(ANA), &[]), "Ana solves both");
    assert_eq!(place(&[(ANA, 3), (BEN, 1)]), settled(Some(ANA), &[BEN]));
    assert_eq!(place(&[(BEN, 1), (ANA, 3)]), settled(Some(ANA), &[BEN]));
    assert_eq!(place(&[(ANA, 3), (BEN, 3)]), Placing::Guess(ANA, BEN));
    assert_eq!(place(&[]), settled(None, &[]), "nobody solves either");
    assert_eq!(place(&[(ANA, 3), (BEN, 1), (CEM, 1)]), settled(Some(ANA), &[BEN, CEM]), "both climb 1");
}

#[test]
fn the_closer_guess_is_first() {
    assert_eq!(closer(197_100, (ANA, Some((198_000, 1.0))), (BEN, Some((196_500, 2.0)))), (BEN, ANA));
    assert_eq!(closer(197_100, (ANA, Some((197_200, 2.0))), (BEN, Some((197_000, 1.0)))), (BEN, ANA), "level: who sent first");
    assert_eq!(closer(197_100, (ANA, None), (BEN, Some((1, 1.0)))), (BEN, ANA), "a silent guesser loses");
    assert_eq!(closer(197_100, (ANA, None), (BEN, None)), (ANA, BEN), "both silent: the earlier scorer");
}

#[test]
fn first_to_the_top_wins_and_the_first_wins_a_shared_arrival() {
    let mut s = steps(&[(ANA, 19), (BEN, 19)]);
    assert_eq!(climb(&mut s, Some(ANA), &[BEN], &BTreeMap::new(), 20), Some(ANA));
    assert_eq!((s[&ANA], s[&BEN]), (20, 20), "nobody climbs past the top");
    let mut s = steps(&[(ANA, 19), (BEN, 19)]);
    assert_eq!(climb(&mut s, Some(ANA), &[BEN], &BTreeMap::from([(ANA, 2)]), 20), Some(BEN), "a braked first stays below");
}

#[test]
fn the_finish_orders_by_step_then_show_points() {
    let players: Vec<Player> = [(ANA, 14_000), (BEN, 11_000), (CEM, 9_000), (DANA, 6_000)]
        .into_iter()
        .map(|(id, score)| Player { score, ..Player::for_test(id, "P", true) })
        .collect();
    let s = steps(&[(ANA, 20), (BEN, 12), (CEM, 16), (DANA, 12)]);
    assert_eq!(finish_order(&s, Some(ANA), &players), vec![ANA, CEM, BEN, DANA]);
}

#[test]
fn a_leader_whose_phone_dropped_is_still_the_leader() {
    let mut s = steps(&[(ANA, 15), (BEN, 9), (CEM, 7)]);
    land_throws(&mut s, &[BEN, CEM], &[slip(BEN, ANA), slip(CEM, ANA)]);
    assert_eq!(s[&ANA], 1);
}

#[test]
fn an_absent_leader_keeps_the_one_behind_from_a_critical_hit() {
    let mut s = steps(&[(ANA, 15), (BEN, 9), (CEM, 7), (DANA, 16)]);
    land_throws(&mut s, &[ANA, BEN, CEM], &[slip(BEN, ANA), slip(CEM, ANA)]);
    assert_eq!(s[&ANA], 13, "Dana leads, though her phone sleeps");
}
