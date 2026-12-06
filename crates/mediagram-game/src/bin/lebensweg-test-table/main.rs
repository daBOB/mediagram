//! A test table for Lebensweg's rules in one browser tab: the real engine, a
//! plain page, each seat a person or a bot. For trying the 2021 rules, not the
//! game's look: no TV, no phones, no 3D board.
//!
//! cargo run -p mediagram-game --bin lebensweg-test-table   (then http://127.0.0.1:8793; `GAME_PORT` overrides)

use std::sync::{Arc, Mutex};

use axum::extract::State;
use axum::response::Html;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};

use mediagram_game::lebensweg::bots::Bot;
use mediagram_game::lebensweg::cards::CARDS;
use mediagram_game::lebensweg::rules::Rules;
use mediagram_game::lebensweg::turn::Game;

mod wording;
use wording::{effect, label, money, question};

const NAMES: [&str; 6] = ["Mia", "Ben", "Ilse", "Kai", "Nora", "Tom"];
const PAGE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tools/lebensweg-test-table/test-table.html");

struct Table {
    game: Game,
    /// A bot per seat, None where a person plays.
    bots: Vec<Option<Bot>>,
    seed: u64,
}

type Shared = Arc<Mutex<Option<Table>>>;

#[derive(Deserialize)]
struct New {
    bots: Vec<bool>,
    seed: Option<u64>,
    more: Option<f64>,
}

#[derive(Deserialize)]
struct Answer {
    choice: usize,
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let port: u16 = std::env::var("GAME_PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(8793);
    let app = Router::new()
        // read from disk on every load, so the page can change without a rebuild
        .route("/", get(|| async { Html(std::fs::read_to_string(PAGE).unwrap_or_else(|e| format!("{PAGE}: {e}"))) }))
        .route("/state", get(|State(s): State<Shared>| async move { Json(s.lock().unwrap().as_ref().map_or(Value::Null, view)) }))
        .route("/new", post(new))
        .route("/answer", post(answer))
        .with_state(Shared::default());
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
    println!("Lebensweg-Testtisch: http://127.0.0.1:{port}");
    axum::serve(listener, app).await
}

async fn new(State(s): State<Shared>, Json(n): Json<New>) -> Json<Value> {
    let players = n.bots.len().clamp(1, NAMES.len());
    let seed = n.seed.unwrap_or_else(rand::random);
    let rules = Rules { more: n.more.unwrap_or(Rules::default().more), ..Rules::default() };
    let bots = (0..players).map(|p| n.bots[p].then(|| Bot::new(seed.wrapping_add(p as u64)))).collect();
    let mut t = Table { game: Game::new(players, rules, seed), bots, seed };
    play_bots(&mut t);
    let v = view(&t);
    *s.lock().unwrap() = Some(t);
    Json(v)
}

/// A person's answer: only to a pending ask of a person's seat, with an option that exists.
async fn answer(State(s): State<Shared>, Json(a): Json<Answer>) -> Json<Value> {
    let mut guard = s.lock().unwrap();
    let Some(t) = guard.as_mut() else { return Json(Value::Null) };
    if let Some(ask) = t.game.ask()
        && a.choice < ask.options.len()
        && t.bots[ask.player].is_none()
    {
        answer_logged(t, a.choice);
        play_bots(t);
    }
    Json(view(t))
}

/// Bots answer until a person is asked or the game is over.
fn play_bots(t: &mut Table) {
    while let Some(ask) = t.game.ask().cloned() {
        let Some(bot) = t.bots[ask.player].as_mut() else { break };
        let choice = bot.answer(&t.game, &ask);
        answer_logged(t, choice);
    }
}

/// Answers, then logs who gained or lost how much (the engine's news has the spins and cards, not the money).
fn answer_logged(t: &mut Table, choice: usize) {
    let tb = &t.game.table;
    let (p, was): (usize, Vec<i64>) = (t.game.ask().map_or(0, |a| a.player), tb.seats.iter().map(|s| s.cash).collect());
    t.game.answer(choice);
    let tb = &mut t.game.table;
    let moved: Vec<String> = tb.seats.iter().zip(&was).enumerate().filter(|(_, (s, w))| s.cash != **w)
        .map(|(q, (s, w))| format!("{} {}{}", NAMES[q], if s.cash > *w { "+" } else { "" }, money(s.cash - w))).collect();
    if !moved.is_empty() {
        tb.news.push((p, format!("Geld: {}", moved.join(", "))));
    }
}

fn view(t: &Table) -> Value {
    let (g, tb) = (&t.game, &t.game.table);
    let seats: Vec<Value> = tb.seats.iter().enumerate().map(|(p, s)| {
        let career = s.career.map(|c| &CARDS.careers[c]);
        json!({
            "name": NAMES[p], "bot": t.bots[p].is_some(), "field": s.field, "cash": s.cash, "loans": s.loans, "degree": s.degree,
            "career": career.map(|k| format!("{} · Gehalt {} · Bonus {}", k.title, money(k.salary), money(k.bonus))),
            "houses": s.houses.iter().map(|&h| CARDS.houses[h].title.clone()).collect::<Vec<_>>(),
            "partner": s.partner, "children": s.children, "pets": s.pets, "friends": s.friends,
            "invest": s.invest.map(|i| json!({ "number": i.number, "level": i.level })),
            "retired": s.retired,
        })
    }).collect();
    json!({
        "seed": t.seed,
        "more": tb.rules.more,
        "levels": tb.rules.invest_ladder(),
        "fields": tb.board.fields.iter().map(|f| json!({ "kind": f.kind, "name": f.name, "branch": f.branch, "age": f.age })).collect::<Vec<_>>(),
        "seats": seats,
        "ask": g.ask().map(|a| json!({
            "player": a.player,
            "question": question(g, a.question, a.player),
            "options": a.options.iter().map(|&o| label(g, a.question, o, a.player)).collect::<Vec<_>>(),
        })),
        "news": tb.news.iter().rev().take(80).map(|(p, n)| {
            let card = n.strip_prefix("Aktion: ").and_then(|title| CARDS.actions.iter().find(|a| a.title == title));
            json!({ "player": p, "text": card.map_or(n.clone(), |c| format!("{n} ({})", effect(c.effect))) })
        }).collect::<Vec<_>>(),
        "over": g.over,
    })
}
