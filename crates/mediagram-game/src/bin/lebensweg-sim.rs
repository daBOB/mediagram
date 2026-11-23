//! Plays many Lebensweg games with bots on the original board (original money)
//! and on ours (stretched by --more), and prints how often each way, habit
//! and career wins against its fair share (1.00 = fair), for tuning the numbers.
//!
//! cargo run --release -p mediagram-game --bin lebensweg-sim -- \
//!   [--games 2000] [--players 2,4,6] [--more 1.3]
//!
//! --fields prints the stretched board's fields in order instead.

use mediagram_game::lebensweg::board::Board;
use mediagram_game::lebensweg::cards::CARDS;
use mediagram_game::lebensweg::play::{play, Record};
use mediagram_game::lebensweg::rules::Rules;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let games: u64 = flag("--games").map_or(2000, |v| v.parse().expect("--games N"));
    let players: Vec<usize> = flag("--players").unwrap_or("2,4,6".into()).split(',').map(|p| p.parse().expect("--players 2,4,6")).collect();
    let more: f64 = flag("--more").map_or(Rules::default().more, |v| v.parse().expect("--more 1.3"));
    if args.iter().any(|a| a == "--fields") {
        return print_fields(more);
    }
    let boards = [("original", Rules { more: 1.0, ..Rules::default() }), ("ours", Rules { more, ..Rules::default() })];
    println!("{games} games per row; ours stretched × {more}\n");
    println!("| Board | Players | Minutes p50 (p10–p90) | Turns / player | Studium / Ausbildung | Hochzeit ja / nein | Kinder ja / nein | Freie Fahrt / Krise | Vorruhestand ja / nein | Geldanlage / keine | Haus / keins | Winner worth p50 | Seats with loans |");
    println!("|---|---|---|---|---|---|---|---|---|---|---|---|---|");
    let mut careers = Vec::new();
    for (name, rules) in &boards {
        for &n in &players {
            let recs: Vec<Record> = (0..games).map(|i| play(n as u64 * 1_000_000 + i, n, rules.clone())).collect();
            println!("{}", row(name, n, &recs));
            if n == 4 {
                careers.push((name, career_row(&recs)));
            }
        }
    }
    println!("\nCareers retired with, 4 players (win vs fair):");
    for (name, r) in careers {
        println!("- {name}: {r}");
    }
}

/// Wins × players ÷ seats for the seats that `pick` selects: 1.00 is a fair share.
fn fair(recs: &[Record], pick: &dyn Fn(&Record, usize) -> bool) -> String {
    let (mut seats, mut wins) = (0usize, 0usize);
    for r in recs {
        let n = r.worth.len();
        for p in 0..n {
            if pick(r, p) {
                seats += 1;
                if r.winner == p {
                    wins += n;
                }
            }
        }
    }
    if seats == 0 { "–".into() } else { format!("{:.2}", wins as f64 / seats as f64) }
}

fn pair(recs: &[Record], pick: &dyn Fn(&Record, usize) -> Option<bool>) -> String {
    format!("{} / {}", fair(recs, &|r, p| pick(r, p) == Some(true)), fair(recs, &|r, p| pick(r, p) == Some(false)))
}

fn quantile(mut v: Vec<f64>, q: f64) -> f64 {
    v.sort_by(f64::total_cmp);
    v[((v.len() - 1) as f64 * q).round() as usize]
}

fn row(name: &str, n: usize, recs: &[Record]) -> String {
    let minutes: Vec<f64> = recs.iter().map(|r| r.seconds / 60.0).collect();
    let way = |i: usize| move |r: &Record, p: usize| r.ways[p][i].map(|b| b == 0);
    let seats = (recs.len() * n) as f64;
    let loans = recs.iter().map(|r| r.loans).sum::<usize>() as f64 / seats;
    let winners: Vec<f64> = recs.iter().map(|r| r.worth[r.winner] as f64 / 1000.0).collect();
    format!(
        "| {name} | {n} | {:.0} ({:.0}–{:.0}) | {:.0} | {} | {} | {} | {} | {} | {} | {} | {:.0}k | {:.0} % |",
        quantile(minutes.clone(), 0.5), quantile(minutes.clone(), 0.1), quantile(minutes, 0.9),
        recs.iter().map(|r| r.turns as f64).sum::<f64>() / seats,
        pair(recs, &way(0)), pair(recs, &way(1)), pair(recs, &way(2)), pair(recs, &way(3)), pair(recs, &way(4)),
        pair(recs, &|r, p| Some(r.invest[p])), pair(recs, &|r, p| Some(r.house[p])),
        quantile(winners, 0.5), 100.0 * loans,
    )
}

fn career_row(recs: &[Record]) -> String {
    CARDS.careers.iter().enumerate().map(|(c, k)| format!("{} {}", k.title, fair(recs, &|r, p| r.career[p] == Some(c)))).collect::<Vec<_>>().join(" · ")
}

/// One row per field: its stretch, kind and age.
fn print_fields(more: f64) {
    let board = Board::new(more);
    println!("| # | Stretch | Branch | Kind | Age |\n|---|---|---|---|---|");
    for (i, f) in board.fields.iter().enumerate() {
        let cell = |v: Option<u8>| v.map_or(String::new(), |v| v.to_string());
        println!("| {i} | {} | {} | {:?} | {} |", f.name, cell(f.branch), f.kind, cell(f.age));
    }
}
