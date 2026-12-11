//! Plays many Kopfnuss shows with bots, lobby to ceremony, and prints how many finished, how long the
//! evening and each step took, how the points came out, Gipfelsturm's figures, and every stuck show,
//! crash and broken rule with its seed.
//!
//! cargo run --release -p mediagram-game --bin kopfnuss-sim -- [--shows 200] [--players 2,4,6,8]
//!   [--mix normal|messy|chaos|all] [--titles <file>] [--articles <dir> | --sample] [--tempo normal|relaxed|speedrun]
//!   [--replay <seed> --players <n> --mix <mix>]

use mediagram_game::kopfnuss_sim::{Material, Mix, ShowSetup, play_show, report};
use mediagram_game::material_files::{load_articles, load_titles};
use mediagram_game::protocol::GameSpeed;

fn mix_of(name: &str) -> Vec<Mix> {
    match name {
        "normal" => vec![Mix::Normal],
        "messy" => vec![Mix::Messy],
        "chaos" => vec![Mix::Chaos],
        "all" => vec![Mix::Normal, Mix::Messy, Mix::Chaos],
        other => panic!("--mix normal|messy|chaos|all, not {other}"),
    }
}

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let shows: u64 = flag("--shows").map_or(200, |v| v.parse().expect("--shows <n>"));
    let players: Vec<usize> = flag("--players").unwrap_or_else(|| "2,4,6,8".into()).split(',').map(|s| s.parse().expect("--players 2,4")).collect();
    assert!(players.iter().all(|n| (2..=8).contains(n)), "--players: Kopfnuss seats 2 to 8");
    let mixes = mix_of(&flag("--mix").unwrap_or_else(|| "all".into()));
    let speed = match flag("--tempo").as_deref() {
        None | Some("normal") => GameSpeed::Normal,
        Some("relaxed") => GameSpeed::Relaxed,
        Some("speedrun") => GameSpeed::Speedrun,
        Some(other) => panic!("--tempo normal|relaxed|speedrun, not {other}"),
    };
    let titles = flag("--titles").map(|p| load_titles(&p)).transpose()?.unwrap_or_default();
    let articles = flag("--articles").map(|d| load_articles(&d).map(|(list, _)| list)).transpose()?.unwrap_or_default();
    // Without the library's title list or an article folder, `--sample` plays made-up films and articles.
    let material = if args.iter().any(|a| a == "--sample") { Material::sample() } else { Material { titles, articles } };
    let setup = |seed, players, mix| ShowSetup { seed, players, mix, material: material.clone(), board: None, log: false, speed };

    if let Some(seed) = flag("--replay") {
        let record = play_show(&ShowSetup { log: true, ..setup(seed.parse().expect("--replay <seed>"), players[0], mixes[0]) });
        record.log.iter().for_each(|line| println!("{line}"));
        println!("{:?} after {:.1} min; broken: {:?}", record.end, record.minutes, record.broken);
        return Ok(());
    }
    // A crash inside a show is reported with its seed; its panic text needs no line of its own while they run.
    let quiet = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let mut records = Vec::new();
    for (i, (&count, &mix)) in players.iter().flat_map(|c| mixes.iter().map(move |m| (c, m))).enumerate() {
        records.extend((1..=shows).map(|n| play_show(&setup(i as u64 * 100_000 + n, count, mix))));
    }
    std::panic::set_hook(quiet);
    let material_flags = if args.iter().any(|a| a == "--sample") { " --sample".to_string() } else { String::new() };
    let tempo = flag("--tempo").map(|t| format!(" --tempo {t}")).unwrap_or_default();
    println!("replay a seed with: --replay <seed> --players <n> --mix <mix>{material_flags}{tempo}");
    print!("{}", report(&records));
    Ok(())
}
