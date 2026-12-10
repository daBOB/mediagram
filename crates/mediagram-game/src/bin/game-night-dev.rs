//! Hosts the buzzer quiz on the LAN for development, without the app.
//! `GAME_PORT` overrides the port; `--kids-locked`
//! starts the night as a kids profile would. `--titles <file>` loads the
//! title list (image paths relative to the workspace root). `--articles <dir>`
//! loads Preisfrage's articles and photos from a folder that
//! `bun run fetch --dry-run <dir>` (tools/preisfrage-articles) wrote.

use mediagram_game::material_files::{load_articles, load_titles};
use mediagram_game::{ArticleList, start_game_night};
use qrcode::QrCode;
use qrcode::render::unicode;

fn env_or<T: std::str::FromStr>(key: &str, default: T) -> T {
    std::env::var(key).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();

    let args: Vec<String> = std::env::args().collect();
    let kids_locked = args.iter().any(|a| a == "--kids-locked");
    let titles = match args.iter().position(|a| a == "--titles").and_then(|i| args.get(i + 1)) {
        Some(path) => load_titles(path)?,
        None => Vec::new(),
    };
    let (articles, images) = match args.iter().position(|a| a == "--articles").and_then(|i| args.get(i + 1)) {
        Some(dir) => load_articles(dir).map(|(list, lookup)| (list, Some(lookup)))?,
        None => (ArticleList::default(), None),
    };
    let port = env_or("GAME_PORT", 8080);
    let host = start_game_night(titles, articles, kids_locked, port, None, images, None).await?;

    println!();
    if let Ok(code) = QrCode::new(host.join_url().as_bytes()) {
        let qr = code
            .render::<unicode::Dense1x2>()
            .dark_color(unicode::Dense1x2::Light)
            .light_color(unicode::Dense1x2::Dark)
            .build();
        println!("{qr}");
    }
    println!("  Spieltisch läuft.");
    println!("  Handys:  {}", host.join_url());
    println!("  TV:      {}", host.tv_url());
    println!();

    tokio::signal::ctrl_c().await?;
    host.stop().await;
    Ok(())
}
