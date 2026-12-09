//! Gipfelsturm's rules, apart from time: where players start, how thrown power plays land, who places
//! after a round, how far they climb, and the order at the end.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use crate::protocol::{HillPlay, HillThrow, PlayerId, ServerTime};
use crate::room_seats::Player;

/// A player's start step: their share of the leader's points, times the leader's `start`; at least 1.
pub(crate) fn start_step(points: i32, leader: i32, start: u8) -> u8 {
    if leader <= 0 {
        return start;
    }
    (f64::from(points) / f64::from(leader) * f64::from(start)).round().clamp(1.0, f64::from(start)) as u8
}

/// Lands a window's throws: each Ausrutscher costs its target a step at once, never below step 1, and
/// every other player in `here` throwing one at a leader (at least two of them) sends it to step 1.
/// Leaders are whoever stood highest before any throw. Returns the Bremsklötze per player for this
/// round's climb, and who was hit critically.
pub(crate) fn land_throws(
    steps: &mut BTreeMap<PlayerId, u8>,
    here: &[PlayerId],
    throws: &[HillThrow],
) -> (BTreeMap<PlayerId, u8>, Vec<PlayerId>) {
    let top = here.iter().filter_map(|p| steps.get(p)).max().copied();
    let leaders: Vec<PlayerId> = here.iter().copied().filter(|p| top.is_some() && steps.get(p).copied() == top).collect();
    let mut targets: Vec<PlayerId> = throws.iter().map(|t| t.to).collect();
    targets.sort_unstable();
    targets.dedup();
    let (mut brakes, mut critical) = (BTreeMap::new(), Vec::new());
    for target in targets {
        let at = |play: HillPlay| throws.iter().filter(move |t| t.to == target && t.play == play);
        let others: Vec<PlayerId> = here.iter().copied().filter(|&p| p != target).collect();
        let everyone = others.len() >= 2 && others.iter().all(|&o| at(HillPlay::Ausrutscher).any(|t| t.from == o));
        if let Some(step) = steps.get_mut(&target) {
            if everyone && leaders.contains(&target) {
                *step = 1;
                critical.push(target);
            } else {
                let slips = u8::try_from(at(HillPlay::Ausrutscher).count()).unwrap_or(u8::MAX);
                *step = step.saturating_sub(slips).max(1);
            }
        }
        let braked = u8::try_from(at(HillPlay::Bremsklotz).count()).unwrap_or(u8::MAX);
        if braked > 0 {
            *brakes.entry(target).or_insert(0) += braked;
        }
    }
    (brakes, critical)
}

/// Who places after a round's puzzles.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Placing {
    Settled { first: Option<PlayerId>, second: Vec<PlayerId> },
    /// Level at the top: these two guess, the earlier scorer first.
    Guess(PlayerId, PlayerId),
}

/// `scored` holds the players with points, in the order of their first right answer. Only they place:
/// the most points is first, everyone on the next most is second, two level at the top guess.
pub(crate) fn place(scored: &[(PlayerId, u8)]) -> Placing {
    let mut order = scored.to_vec();
    // Stable, so the earlier scorer stays ahead of an equal one.
    order.sort_by_key(|&(_, points)| Reverse(points));
    match order.as_slice() {
        [] => Placing::Settled { first: None, second: Vec::new() },
        [(a, x), (b, y), ..] if x == y => Placing::Guess(*a, *b),
        [(a, _), rest @ ..] => {
            let next = rest.first().map(|&(_, points)| points);
            Placing::Settled { first: Some(*a), second: rest.iter().filter(|&&(_, p)| Some(p) == next).map(|&(p, _)| p).collect() }
        }
    }
}

/// The estimate's (first, second): the closer guess; at equal distance who sent first; a silent guesser
/// loses; both silent, `a`, the earlier scorer.
pub(crate) fn closer(
    answer: u32,
    a: (PlayerId, Option<(u32, ServerTime)>),
    b: (PlayerId, Option<(u32, ServerTime)>),
) -> (PlayerId, PlayerId) {
    let b_first = match (a.1, b.1) {
        (Some((ga, ta)), Some((gb, tb))) => {
            let (da, db) = (ga.abs_diff(answer), gb.abs_diff(answer));
            db < da || (db == da && tb < ta)
        }
        (None, Some(_)) => true,
        _ => false,
    };
    if b_first { (b.0, a.0) } else { (a.0, b.0) }
}

/// First climbs 2, second 1, each less its Bremsklötze, nobody past `top`. Returns the winner: first if it
/// reached the top, else the first of `second` that did.
pub(crate) fn climb(
    steps: &mut BTreeMap<PlayerId, u8>,
    first: Option<PlayerId>,
    second: &[PlayerId],
    brakes: &BTreeMap<PlayerId, u8>,
    top: u8,
) -> Option<PlayerId> {
    let mut reached = Vec::new();
    for (player, gain) in first.map(|p| (p, 2u8)).into_iter().chain(second.iter().map(|&p| (p, 1))) {
        let Some(step) = steps.get_mut(&player) else { continue };
        *step = step.saturating_add(gain.saturating_sub(brakes.get(&player).copied().unwrap_or(0))).min(top);
        if *step >= top {
            reached.push(player);
        }
    }
    reached.first().copied()
}

/// Everyone on the hill from the top down: the winner, then by step, then by points from the show.
pub(crate) fn finish_order(steps: &BTreeMap<PlayerId, u8>, winner: Option<PlayerId>, players: &[Player]) -> Vec<PlayerId> {
    let points = |id: PlayerId| players.iter().find(|p| p.id == id).map_or(0, |p| p.score);
    let mut order: Vec<PlayerId> = steps.keys().copied().collect();
    order.sort_by_key(|&id| (winner != Some(id), Reverse(steps[&id]), Reverse(points(id)), id));
    order
}

/// One holder's throw in a window: a power play, then a target.
#[derive(Debug, Clone)]
pub(crate) struct HillSheet {
    pub play: Option<HillPlay>,
    /// Who this holder may throw at, frozen when the window opens.
    pub targets: Vec<PlayerId>,
    pub target: Option<PlayerId>,
    /// When the current step's buttons opened; the phone keys its screen by it.
    pub step_at: ServerTime,
}

impl HillSheet {
    pub(crate) fn done(&self) -> bool {
        self.target.is_some() || self.targets.is_empty()
    }

    /// Records tap `index` (Ausrutscher, Bremsklotz, then a target) and opens the next step `gap` later;
    /// `false` for a tap that is no button, or comes more than `early` before this step opened.
    pub(crate) fn tap(&mut self, index: u8, now: ServerTime, gap: ServerTime, early: ServerTime) -> bool {
        if now < self.step_at - early || self.done() {
            return false;
        }
        let i = usize::from(index);
        match self.play {
            None if i < 2 => self.play = Some([HillPlay::Ausrutscher, HillPlay::Bremsklotz][i]),
            Some(_) if i < self.targets.len() => self.target = Some(self.targets[i]),
            _ => return false,
        }
        self.step_at = now + gap;
        true
    }
}

#[cfg(test)]
#[path = "kopfnuss_hill_rules_tests.rs"]
mod tests;
