//! The rules of a tap set, the task both phone rounds share: every player gets the
//! set in an order of their own, each tap is final, and a set pays up to 1000.

use rand::Rng;
use rand::seq::SliceRandom;

/// What a set pays when everything in it counts.
const FULL_SET: u32 = 1000;

/// One set as the game plays it, whichever round it comes from.
#[derive(Debug, Clone)]
pub(crate) struct Task {
    /// The round's name.
    pub title: &'static str,
    /// What the players are asked to do.
    pub line: &'static str,
    pub body: Body,
}

#[derive(Debug, Clone)]
pub(crate) enum Body {
    /// Every name with the topic it belongs to: 0 the left one, 1 the right one.
    Topics { topics: [String; 2], names: Vec<(String, u8)> },
    /// Text and reveal note of every item, in the right order.
    Order { items: Vec<(String, String)> },
}

impl Body {
    /// How many names or items the set holds.
    pub(crate) fn len(&self) -> usize {
        match self {
            Body::Topics { names, .. } => names.len(),
            Body::Order { items } => items.len(),
        }
    }
}

/// One player's set. Topics: `order[step]` is the name shown at that step, `taps[step]` the topic picked.
/// Order: `order[slot]` is the item lying at that slot (its place in the right order), `taps[n]` the slot tapped n-th.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Sheet {
    pub order: Vec<u8>,
    pub taps: Vec<u8>,
}

impl Sheet {
    pub(crate) fn done(&self) -> bool {
        self.taps.len() >= self.order.len()
    }
}

/// A player's own order of the set, so a look at the neighbour's phone does not help.
pub(crate) fn deal(body: &Body, rng: &mut impl Rng) -> Sheet {
    let mut order: Vec<u8> = (0..body.len() as u8).collect();
    order.shuffle(rng);
    // Items lying in the right order would give the answer away; a single item cannot lie otherwise.
    while matches!(body, Body::Order { .. }) && order.len() > 1 && order.is_sorted() {
        order.shuffle(rng);
    }
    Sheet { order, taps: Vec::new() }
}

/// Whether `pick` may be the sheet's next tap. `step` is how many taps the phone saw when it was
/// made, so a second tap sent before the next screen arrived places nothing unseen.
pub(crate) fn accepts(body: &Body, sheet: &Sheet, step: u8, pick: u8) -> bool {
    if sheet.done() || usize::from(step) != sheet.taps.len() {
        return false;
    }
    match body {
        Body::Topics { .. } => pick < 2,
        Body::Order { items } => usize::from(pick) < items.len() && !sheet.taps.contains(&pick),
    }
}

/// How much of the sheet counts: names under their topic, or the items of the longest run.
pub(crate) fn right(body: &Body, sheet: &Sheet) -> u8 {
    match body {
        Body::Topics { names, .. } => {
            let placed = sheet.taps.iter().zip(&sheet.order);
            placed.filter(|&(&topic, &name)| names[usize::from(name)].1 == topic).count() as u8
        }
        Body::Order { .. } => {
            let ranks: Vec<u8> = sheet.taps.iter().map(|&slot| sheet.order[usize::from(slot)]).collect();
            longest_run(&ranks)
        }
    }
}

/// The most tapped items that stand in the right order compared with each other: `ranks` are
/// the items' places in the right order, in the order they were tapped.
/// The next tap that counts on `sheet`: the step it would be and its pick; `None` once the set is done.
pub(crate) fn next_right(body: &Body, sheet: &Sheet) -> Option<(u8, u8)> {
    let step = sheet.taps.len();
    let shown = *sheet.order.get(step)?;
    let pick = match body {
        Body::Topics { names, .. } => names.get(usize::from(shown))?.1,
        // The step-th item in the right order lies at the slot whose item is `step`.
        Body::Order { .. } => sheet.order.iter().position(|&item| usize::from(item) == step)? as u8,
    };
    Some((step as u8, pick))
}

pub(crate) fn longest_run(ranks: &[u8]) -> u8 {
    // best[i]: the longest run that ends with the i-th tap. Five items need no faster way.
    let mut best: Vec<u8> = Vec::with_capacity(ranks.len());
    for (i, &rank) in ranks.iter().enumerate() {
        let before = (0..i).filter(|&j| ranks[j] < rank).map(|j| best[j]).max().unwrap_or(0);
        best.push(before + 1);
    }
    best.into_iter().max().unwrap_or(0)
}

/// What `right` entries of the set pay: each its share of the full set.
pub(crate) fn points(body: &Body, right: u8) -> u32 {
    u32::from(right) * (FULL_SET / body.len().max(1) as u32)
}

#[cfg(test)]
#[path = "tap_set_rules_tests.rs"]
pub(crate) mod tests;
