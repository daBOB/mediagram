//! Plays many Feldzug games with bots on one map and prints game length and how each region plays, per player
//! count, to compare our map with the original's graph.
//!
//! cargo run --release -p mediagram-game --bin feldzug-sim -- [--games 2000] [--players 2,3,4,5,6] [--world <map.json>]

use std::sync::Arc;

use mediagram_game::feldzug::bots::STYLES;
use mediagram_game::feldzug::numbers::Rules;
use mediagram_game::feldzug::play::{play, Record};
use mediagram_game::feldzug::world::World;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let games: u64 = flag("--games").map_or(2000, |v| v.parse().expect("--games needs a number"));
    let players: Vec<usize> = flag("--players").unwrap_or("2,3,4,5,6".into()).split(',').map(|p| p.parse().expect("--players 2,3,4")).collect();
    let path = flag("--world").unwrap_or(concat!(env!("CARGO_MANIFEST_DIR"), "/maps/feldzug-world.json").into());
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let world = Arc::new(World::from_json(&text).unwrap_or_else(|e| panic!("{path}: {e}")));
    println!("{games} games per player count on {path}\n");
    println!("| Players | Minutes p10 / p50 / p90 | Setup min | Rounds p50 | No end | First player wins (fair) | After 1st out, min p50 | Win vs fair: cautious/balanced/bold | Sets | Most armies p90 |");
    println!("|---|---|---|---|---|---|---|---|---|---|");
    let all: Vec<(usize, Vec<Record>)> = players.iter().map(|&n| (n, run(n, games, &world))).collect();
    for (n, recs) in &all {
        println!("{}", row(*n, recs));
    }
    println!("\n| Players | Region (lands) | First region held | Rounds held | First holder wins |");
    println!("|---|---|---|---|---|");
    let sizes = mediagram_game::feldzug::shape::shape(&world);
    for (n, recs) in &all {
        for (i, s) in sizes.iter().enumerate() {
            println!("| {n} | {} ({}) | {} | {} | {} |", i + 1, s.lands, pct(first_held(recs, i)), pct(held(recs, i)), pct(holder_wins(recs, i)));
        }
    }
}

/// `games` games for `n` players, spread over the machine's cores, in seed order.
fn run(n: usize, games: u64, world: &Arc<World>) -> Vec<Record> {
    let threads = std::thread::available_parallelism().map_or(4, |c| c.get()) as u64;
    let mut out: Vec<(u64, Record)> = std::thread::scope(|scope| {
        let jobs: Vec<_> = (0..threads)
            .map(|k| scope.spawn(move || (k..games).step_by(threads as usize).map(|i| (i, play(n as u64 * 1_000_000 + i, n, world.clone(), Rules::default()))).collect::<Vec<_>>()))
            .collect();
        jobs.into_iter().flat_map(|j| j.join().expect("a simulation thread")).collect()
    });
    out.sort_by_key(|(i, _)| *i);
    out.into_iter().map(|(_, r)| r).collect()
}

fn pct(share: f64) -> String {
    format!("{:.0} %", 100.0 * share)
}

fn quantile(mut v: Vec<f64>, q: f64) -> f64 {
    if v.is_empty() {
        return f64::NAN;
    }
    v.sort_by(f64::total_cmp);
    v[((v.len() - 1) as f64 * q).round() as usize]
}

fn share(recs: &[Record], f: impl Fn(&Record) -> Option<bool>) -> f64 {
    let asked: Vec<bool> = recs.iter().filter_map(f).collect();
    asked.iter().filter(|&&b| b).count() as f64 / asked.len().max(1) as f64
}

/// Region `i` was the first region anyone held (ties count for each).
fn first_held(recs: &[Record], i: usize) -> f64 {
    share(recs, |r| {
        let earliest = r.first_holder.iter().filter_map(|h| h.map(|(_, round)| round)).min()?;
        Some(r.first_holder[i].is_some_and(|(_, round)| round == earliest))
    })
}

fn held(recs: &[Record], i: usize) -> f64 {
    let shares: Vec<f64> = recs.iter().filter(|r| r.rounds > 0).map(|r| f64::from(r.held_rounds[i]) / f64::from(r.rounds)).collect();
    shares.iter().sum::<f64>() / shares.len().max(1) as f64
}

fn holder_wins(recs: &[Record], i: usize) -> f64 {
    share(recs, |r| Some(r.first_holder[i]?.0 == r.winner?))
}

fn row(n: usize, recs: &[Record]) -> String {
    let minutes: Vec<f64> = recs.iter().map(|r| r.minutes).collect();
    let after_out: Vec<f64> = recs.iter().filter_map(|r| r.out_at_minute.iter().flatten().copied().reduce(f64::min).map(|m| r.minutes - m)).collect();
    let styles = STYLES
        .iter()
        .map(|&s| {
            let seats = recs.iter().map(|r| r.styles.iter().filter(|&&x| x == s).count()).sum::<usize>();
            let wins = recs.iter().filter(|r| r.winner.is_some_and(|w| r.styles[usize::from(w)] == s)).count();
            format!("{:.2}", wins as f64 * n as f64 / seats.max(1) as f64)
        })
        .collect::<Vec<_>>()
        .join("/");
    let mean = |f: &dyn Fn(&Record) -> f64| recs.iter().map(f).sum::<f64>() / recs.len().max(1) as f64;
    format!(
        "| {n} | {:.0} / {:.0} / {:.0} | {:.0} | {:.0} | {} | {} ({}) | {:.0} | {styles} | {:.1} | {:.0} |",
        quantile(minutes.clone(), 0.1),
        quantile(minutes.clone(), 0.5),
        quantile(minutes, 0.9),
        mean(&|r| r.setup_minutes),
        quantile(recs.iter().map(|r| f64::from(r.rounds)).collect(), 0.5),
        pct(share(recs, |r| Some(r.winner.is_none()))),
        pct(share(recs, |r| Some(r.winner? == r.first))),
        pct(1.0 / n as f64),
        quantile(after_out, 0.5),
        mean(&|r| f64::from(r.sets_traded)),
        quantile(recs.iter().map(|r| f64::from(r.most_armies)).collect(), 0.9),
    )
}
