//! The report over many shows, per player count and mix: how many finished, how long the evening and each
//! step took, how the points came out, Gipfelsturm's figures, and every problem with its seed.

use std::collections::BTreeMap;
use std::fmt::Write;

use super::record::{End, Mix, ShowRecord};
use crate::kopfnuss_show::SHOW;

/// The `p` quantile of `sorted` by nearest rank; 0 for none.
pub(crate) fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let rank = (p * sorted.len() as f64).ceil().max(1.0) as usize;
    sorted[rank.min(sorted.len()) - 1]
}

fn spread(mut values: Vec<f64>, decimals: usize) -> String {
    values.sort_by(f64::total_cmp);
    let (median, p90, most) = (percentile(&values, 0.5), percentile(&values, 0.9), values.last().copied().unwrap_or(0.0));
    format!("median {median:.decimals$}, 90th percentile {p90:.decimals$}, longest {most:.decimals$}")
}

fn mean(values: impl Iterator<Item = f64>) -> f64 {
    let (sum, n) = values.fold((0.0, 0.0), |(s, n), v| (s + v, n + 1.0));
    if n > 0.0 { sum / n } else { 0.0 }
}

/// Which part of the show a step's points count to.
fn kind_of(title: &str) -> &'static str {
    match title {
        "Qual der Wahl" => "questions",
        "Stammpublikum" => "Stammpublikum",
        "Gipfelsturm" => "Gipfelsturm",
        _ => "guest rounds",
    }
}

pub fn report(records: &[ShowRecord]) -> String {
    let mut groups: BTreeMap<(usize, Mix), Vec<&ShowRecord>> = BTreeMap::new();
    for r in records {
        groups.entry((r.players, r.mix)).or_default().push(r);
    }
    let mut out = String::new();
    for ((players, mix), shows) in &groups {
        group(&mut out, *players, *mix, shows);
    }
    out
}

fn group(out: &mut String, players: usize, mix: Mix, shows: &[&ShowRecord]) {
    let count = |f: fn(&End) -> bool| shows.iter().filter(|r| f(&r.end)).count();
    let (done, stuck, crashed) = (count(|e| *e == End::Ceremony), count(|e| matches!(e, End::Stuck { .. })), count(|e| matches!(e, End::Crash(_))));
    let finished: Vec<&&ShowRecord> = shows.iter().filter(|r| r.end == End::Ceremony).collect();
    let _ = writeln!(out, "== {players} players, {mix:?}\n{} shows: {done} finished, {stuck} stuck, {crashed} crashed", shows.len());
    let mut evening: Vec<f64> = finished.iter().map(|r| r.minutes).collect();
    evening.sort_by(f64::total_cmp);
    let (median, p90, longest) = (percentile(&evening, 0.5), percentile(&evening, 0.9), evening.last().copied().unwrap_or(0.0));
    let _ = writeln!(out, "evening: median {median:.0} min, 90th percentile {p90:.0}, longest {longest:.0}");
    let mut titles: Vec<&str> = SHOW.iter().map(|s| s.title).collect();
    titles.retain({
        let mut seen = std::collections::BTreeSet::new();
        move |t| seen.insert(*t)
    });
    for title in titles {
        let played: Vec<f64> = finished.iter().flat_map(|r| &r.steps).filter(|s| s.title == title && s.fell_out.is_none()).map(|s| s.minutes).collect();
        let mut reasons: Vec<&str> = finished.iter().flat_map(|r| &r.steps).filter(|s| s.title == title).filter_map(|s| s.fell_out.as_deref()).collect();
        let fell = reasons.len();
        reasons.sort_unstable();
        reasons.dedup();
        let _ = writeln!(out, "  {title:<18} {} min; fell out {fell}× {reasons:?}", spread(played, 1));
    }
    let mut by_kind: BTreeMap<&str, f64> = BTreeMap::new();
    for s in finished.iter().flat_map(|r| &r.steps) {
        *by_kind.entry(kind_of(&s.title)).or_default() += f64::from(s.points);
    }
    let all: f64 = by_kind.values().sum::<f64>().max(1.0);
    let shares: Vec<String> = by_kind.iter().map(|(k, v)| format!("{k} {:.0} %", 100.0 * v / all)).collect();
    let _ = writeln!(out, "points: {}", shares.join(", "));
    let gap = finished.iter().filter_map(|r| Some(f64::from(r.before_hill.first()? - r.before_hill.last()?)));
    let _ = writeln!(out, "gap first to last before Gipfelsturm: {}", spread(gap.collect(), 0));
    let ends = |pick: fn(&[i32]) -> Option<&i32>| {
        let mut v: Vec<f64> = finished.iter().filter_map(|r| pick(&r.totals).map(|&t| f64::from(t))).collect();
        v.sort_by(f64::total_cmp);
        percentile(&v, 0.5)
    };
    let _ = writeln!(out, "totals at the end: first median {:.0}, last median {:.0}", ends(|t| t.first()), ends(|t| t.last()));
    hill(out, &finished);
    for r in shows.iter().filter(|r| r.end != End::Ceremony || !r.broken.is_empty()) {
        let _ = writeln!(out, "  ! seed {} ({players} players, {mix:?}): {:?} {:?}", r.seed, r.end, r.broken);
    }
}

fn hill(out: &mut String, finished: &[&&ShowRecord]) {
    let hills: Vec<_> = finished.iter().filter_map(|r| r.hill.as_ref()).collect();
    let _ = writeln!(out, "Gipfelsturm rounds: {}", spread(hills.iter().map(|h| f64::from(h.rounds)).collect(), 0));
    let per = |f: fn(&super::record::HillRecord) -> u32| mean(hills.iter().map(|h| f64::from(f(h))));
    let _ = writeln!(
        out,
        "per hill: {:.1} guessings, {:.2} critical hits, {:.1} votes without a throw, {:.1} thrown",
        per(|h| h.guesses),
        per(|h| h.critical_hits),
        per(|h| h.kept),
        per(|h| h.thrown)
    );
    let mut ranks: BTreeMap<u8, usize> = BTreeMap::new();
    for rank in hills.iter().filter_map(|h| h.winner_start_rank) {
        *ranks.entry(rank).or_default() += 1;
    }
    let _ = writeln!(out, "the winner had started: {}", ranks.iter().map(|(r, n)| format!("{r}. {n}×")).collect::<Vec<_>>().join(", "));
}

#[cfg(test)]
#[path = "report_tests.rs"]
mod tests;
