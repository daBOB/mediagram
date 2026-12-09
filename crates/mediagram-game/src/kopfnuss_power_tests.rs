use std::collections::BTreeMap;

use super::*;
use crate::protocol::PowerPlay::{Eiszeit, Glibber, Lauffeuer, Lichtkegel, Verschnuert};

const BEN: PlayerId = 1;

/// Throws at Ben in this order, each from its own player.
fn at_ben(plays: &[PowerPlay]) -> (Landed, Vec<PowerHit>) {
    land(plays.iter().enumerate().map(|(i, &play)| Sent { at: i as f64, from: 10 + i as PlayerId, play, to: BEN }).collect())
}

fn counts(landed: &Landed) -> BTreeMap<PowerPlay, u8> {
    landed.counts.get(&BEN).cloned().unwrap_or_default().into_iter().filter(|&(_, n)| n > 0).collect()
}

#[test]
fn strength_is_one_one_and_a_half_two_and_stays_at_two() {
    assert_eq!([strength(1), strength(2), strength(3), strength(5)], [1.0, 1.5, 2.0, 2.0]);
}

#[test]
fn the_same_play_twice_counts_two() {
    assert_eq!(counts(&at_ben(&[Glibber, Glibber]).0), BTreeMap::from([(Glibber, 2)]));
}

#[test]
fn fire_and_ice_cancel() {
    let (landed, _) = at_ben(&[Eiszeit, Lauffeuer]);
    assert!(counts(&landed).is_empty());
    assert_eq!(landed.cancelled[&BEN], vec![(Eiszeit, Lauffeuer)]);
}

#[test]
fn fire_and_ropes_cancel() {
    let (landed, _) = at_ben(&[Lauffeuer, Verschnuert]);
    assert!(counts(&landed).is_empty());
    assert_eq!(landed.cancelled[&BEN], vec![(Lauffeuer, Verschnuert)]);
}

#[test]
fn fire_and_light_both_stay() {
    assert_eq!(counts(&at_ben(&[Lichtkegel, Lauffeuer]).0), BTreeMap::from([(Lauffeuer, 1), (Lichtkegel, 1)]));
}

#[test]
fn a_cancelled_pair_leaves_the_third_play() {
    assert_eq!(counts(&at_ben(&[Eiszeit, Lauffeuer, Glibber]).0), BTreeMap::from([(Glibber, 1)]));
}

#[test]
fn a_cancel_against_a_double_removes_one_copy() {
    assert_eq!(counts(&at_ben(&[Lauffeuer, Lauffeuer, Eiszeit]).0), BTreeMap::from([(Lauffeuer, 1)]));
}

#[test]
fn fire_cancels_the_first_landed_of_ice_and_ropes() {
    assert_eq!(counts(&at_ben(&[Verschnuert, Eiszeit, Lauffeuer]).0), BTreeMap::from([(Eiszeit, 1)]));
}

#[test]
fn every_throw_is_a_hit_in_landing_order() {
    let sent = vec![
        Sent { at: 5.0, from: 2, play: Lauffeuer, to: BEN },
        Sent { at: 1.0, from: 3, play: Eiszeit, to: BEN },
        Sent { at: 3.0, from: BEN, play: Glibber, to: 2 },
    ];
    let (_, hits) = land(sent);
    let order: Vec<_> = hits.iter().map(|h| (h.from, h.to, h.play)).collect();
    assert_eq!(order, [(3, BEN, Eiszeit), (BEN, 2, Glibber), (2, BEN, Lauffeuer)]);
}

#[test]
fn thrown_lists_every_play_per_seat() {
    let (_, hits) = at_ben(&[Eiszeit, Lauffeuer]);
    assert_eq!(thrown(&hits), vec![SeatPlays { player: BEN, plays: vec![Eiszeit, Lauffeuer] }]);
}
