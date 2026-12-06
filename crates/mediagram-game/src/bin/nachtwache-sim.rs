//! Plays hundreds of simulated Nachtwache games with bots to verify pacing,
//! Host-vs-Player win balance, key collection rate, and fairness across 2–6 players
//! and Kurz (30m) / Normal (60m) / Lang (90m) durations.
//!
//! Usage:
//!   cargo run --release -p mediagram-game --bin nachtwache-sim -- [--games 300] [--duration normal]

use mediagram_game::nachtwache::bots::{simulate_game, SimRecord, STYLES};
use mediagram_game::nachtwache::cards::{Edition, DURATION_KURZ_SECS, DURATION_LANG_SECS, DURATION_NORMAL_SECS};
use mediagram_game::nachtwache::rules::{GameOutcome, RulesConfig};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let games: u64 = flag("--games").map_or(200, |v| v.parse().expect("--games <n>"));
    let dur_name = flag("--duration").unwrap_or_else(|| "normal".into());
    let (total_secs, starting_keys) = match dur_name.as_str() {
        "kurz" | "short" => (DURATION_KURZ_SECS, 2),
        "lang" | "long" => (DURATION_LANG_SECS, 0),
        _ => (DURATION_NORMAL_SECS, 1),
    };
    let players: Vec<usize> = flag("--players")
        .unwrap_or_else(|| "2,3,4,5,6".into())
        .split(',')
        .map(|s| s.parse().expect("--players 2,3,4,5,6"))
        .collect();

    let cfg = RulesConfig {
        edition: Edition::Teen,
        total_secs,
        starting_keys,
        ..RulesConfig::default()
    };

    println!(
        "Nachtwache Simulator: {games} games/player-count · duration={} ({} min)\n",
        dur_name,
        total_secs / 60
    );
    println!("| Players | Player Win % | Host Win % | Finish min p50 (p10–p90) | Turns | Host Events | Duels | Black Holes | Fear Draws | Time Cards | Seat 1 Win % | Style win vs fair (C/B/A) |");
    println!("|---|---|---|---|---|---|---|---|---|---|---|---|");

    for &n in &players {
        let recs: Vec<SimRecord> = (0..games)
            .map(|i| simulate_game(n as u64 * 100_000 + i, n, cfg.clone()))
            .collect();
        println!("{}", format_row(n, &recs));
    }
}

fn quantile(mut v: Vec<f64>, q: f64) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(f64::total_cmp);
    v[((v.len() - 1) as f64 * q).round() as usize]
}

fn format_row(n: usize, recs: &[SimRecord]) -> String {
    let g = recs.len().max(1);
    let p_wins: Vec<&SimRecord> = recs
        .iter()
        .filter(|r| matches!(r.outcome, GameOutcome::PlayerWon { .. }))
        .collect();
    let p_win_pct = 100.0 * p_wins.len() as f64 / g as f64;
    let h_win_pct = 100.0 - p_win_pct;

    let mins: Vec<f64> = recs.iter().map(|r| r.elapsed_secs as f64 / 60.0).collect();
    let mean = |f: &dyn Fn(&SimRecord) -> f64| recs.iter().map(f).sum::<f64>() / g as f64;
    let seat1_wins = p_wins
        .iter()
        .filter(|r| matches!(r.outcome, GameOutcome::PlayerWon { seat: 0, .. }))
        .count();
    let seat1_pct = if p_wins.is_empty() {
        0.0
    } else {
        100.0 * seat1_wins as f64 / p_wins.len() as f64
    };

    let styles = STYLES
        .iter()
        .map(|&st| {
            let seats: usize = recs
                .iter()
                .map(|r| r.styles.iter().filter(|&&x| x == st).count())
                .sum();
            let wins = p_wins
                .iter()
                .filter(|r| match r.outcome {
                    GameOutcome::PlayerWon { seat, .. } => r.styles[seat as usize] == st,
                    _ => false,
                })
                .count();
            if seats == 0 || p_wins.is_empty() {
                "0.00".into()
            } else {
                // Relative to average player win share
                let expected = p_wins.len() as f64 * (seats as f64 / (g * n) as f64);
                format!("{:.2}", wins as f64 / expected.max(0.01))
            }
        })
        .collect::<Vec<_>>()
        .join("/");

    format!(
        "| {n} | {p_win_pct:.0}% | {h_win_pct:.0}% | {:.1} ({:.1}–{:.1}) | {:.0} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} | {seat1_pct:.0}% | {styles} |",
        quantile(mins.clone(), 0.5),
        quantile(mins.clone(), 0.1),
        quantile(mins, 0.9),
        mean(&|r| f64::from(r.turns)),
        mean(&|r| f64::from(r.host_events)),
        mean(&|r| f64::from(r.duels)),
        mean(&|r| f64::from(r.black_hole_trips)),
        mean(&|r| f64::from(r.fear_draws)),
        mean(&|r| f64::from(r.time_cards_played)),
    )
}
