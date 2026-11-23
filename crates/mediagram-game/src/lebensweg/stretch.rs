//! Which fields come twice on a stretched board. Each stretch keeps its kinds
//! in order and grows to `round(n × more)` fields; the copies are picked one at
//! a time so that every kind keeps its running count at `more` × the
//! original's along the board. A fork's branches never get a second Zahltag:
//! on the 2000 board one extra payday on one branch made it win 11 points more.

use std::collections::HashMap;

use super::board::{kind_of, Kind};

pub struct Stretcher {
    more: f64,
    total: HashMap<Kind, f64>,
    /// The original's fields of each kind passed so far, and the fields made from them.
    seen: HashMap<Kind, f64>,
    made: HashMap<Kind, f64>,
}

impl Stretcher {
    /// `seqs` are every stretch of the board, in board order.
    pub fn new(more: f64, seqs: &[&str]) -> Self {
        let mut total = HashMap::new();
        for c in seqs.iter().flat_map(|s| s.chars()) {
            *total.entry(kind_of(c)).or_insert(0.0) += 1.0;
        }
        Self { more, total, seen: HashMap::new(), made: HashMap::new() }
    }

    /// One stretch, or a fork's two branches placed together.
    pub fn stretch(&mut self, seqs: &[&str]) -> Vec<Vec<Kind>> {
        let kinds: Vec<Vec<Kind>> = seqs.iter().map(|s| s.chars().map(kind_of).collect()).collect();
        let mut extra: Vec<usize> = kinds.iter().map(|v| ((v.len() as f64 * self.more).round() as usize).max(v.len()) - v.len()).collect();
        for &k in kinds.iter().flatten() {
            *self.seen.entry(k).or_insert(0.0) += 1.0;
            *self.made.entry(k).or_insert(0.0) += 1.0;
        }
        let fork = kinds.len() == 2;
        let mut twice: Vec<(usize, usize)> = Vec::new();
        while let Some(r) = (0..kinds.len()).find(|&r| extra[r] > 0) {
            let pick = (0..kinds[r].len())
                .filter(|&i| !twice.contains(&(r, i)) && !(fork && kinds[r][i] == Kind::Payday))
                .min_by(|&x, &y| self.gain(kinds[r][x]).total_cmp(&self.gain(kinds[r][y])).then(spread(r, &twice, y).cmp(&spread(r, &twice, x))));
            let Some(i) = pick else { break };
            *self.made.entry(kinds[r][i]).or_insert(0.0) += 1.0;
            twice.push((r, i));
            extra[r] -= 1;
        }
        kinds.iter().enumerate()
            .map(|(r, v)| v.iter().enumerate().flat_map(|(i, &k)| std::iter::repeat_n(k, 1 + usize::from(twice.contains(&(r, i))))).collect())
            .collect()
    }

    /// How much a copy of a `k` field moves its kind away from `more` × its
    /// count so far (negative: closer), relative to the kind's total.
    fn gain(&self, k: Kind) -> f64 {
        let target = self.more * self.seen[&k];
        let made = self.made[&k];
        ((made + 1.0 - target).abs() - (made - target).abs()) / (self.more * self.total[&k])
    }
}

/// Distance to the nearest field already doubled in this stretch: ties go to
/// the field farthest from the other copies.
fn spread(r: usize, twice: &[(usize, usize)], i: usize) -> usize {
    twice.iter().filter(|t| t.0 == r).map(|t| t.1.abs_diff(i)).min().unwrap_or(usize::MAX)
}
