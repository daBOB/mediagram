//! Lebensweg's cards (2021 edition: 55 Aktion, 20 Beruf, 11 Haus), read from
//! the card list that also makes their pictures
//! (`tools/lebensweg-cards/lebensweg-cards.json`): a card's title, picture and
//! what it does are one entry and cannot drift apart. The amounts are the
//! original's, card by card; names and texts are our own.

use std::sync::LazyLock;

use serde_json::Value;

pub struct Career {
    pub title: String,
    pub salary: i64,
    /// Paid instead of the salary on landing on a Zahltag.
    pub bonus: i64,
    /// Only for who passed the exam ("Nur mit Studium").
    pub degree: bool,
}

pub struct House {
    pub title: String,
    pub price: i64,
    /// Sale price when the sale's spin is red, and when black.
    pub red: i64,
    pub black: i64,
}

pub struct Action {
    pub id: String,
    pub title: String,
    pub effect: Effect,
}

/// Who pays or is paid besides the player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Who {
    Bank,
    /// One other player, the player picks.
    One,
    /// Every other player.
    Each,
}

/// What one line of a card does; amounts are signed from the player's side.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Money(i64, Who),
    /// So much per peg in the car (the card says "je Mitfahrer").
    PerPeg(i64),
    /// A peg joins the car.
    Peg,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effect {
    Do(Part),
    /// The spun number × `per`, from the bank or from one other player.
    Spin { per: i64, who: Who },
    /// One spin: red pays or costs `red`, black `black` (from or to the bank).
    Colour { red: i64, black: i64 },
    /// Everyone spins; the highest number gets `prize` from every other player or from the bank.
    AllSpin { prize: i64, who: Who },
    /// The player and one other spin; the higher number gets `prize` from the bank.
    Duel(i64),
    /// The player picks A or B.
    Choice(Part, Part),
}

pub struct Cards {
    pub careers: Vec<Career>,
    pub houses: Vec<House>,
    pub actions: Vec<Action>,
}

pub static CARDS: LazyLock<Cards> = LazyLock::new(|| read(include_str!("../../tools/lebensweg-cards/lebensweg-cards.json")));

/// Reads the card list; a card whose effect line the rules cannot read stops the game from starting (a test reads them all).
fn read(json: &str) -> Cards {
    let list: Value = serde_json::from_str(json).expect("the card list is JSON");
    let mut cards = Cards { careers: vec![], houses: vec![], actions: vec![] };
    for job in list["jobs"].as_array().expect("the card list has jobs") {
        let (id, title) = (job["id"].as_str().unwrap_or(""), job["title"].as_str().unwrap_or("").to_string());
        let line = job["effect"].as_str().unwrap_or("");
        match job["deck"].as_str() {
            Some("Aktion") => cards.actions.push(Action { id: id.into(), title, effect: effect(line).unwrap_or_else(|| unreadable(id, line)) }),
            Some("Beruf") => {
                let [salary, bonus] = amounts::<2>(line).unwrap_or_else(|| unreadable(id, line));
                cards.careers.push(Career { title, salary, bonus, degree: job["degree"].as_bool().unwrap_or(false) });
            }
            Some("Haus") => {
                let [price, red, black] = amounts::<3>(line).unwrap_or_else(|| unreadable(id, line));
                cards.houses.push(House { title, price, red, black });
            }
            _ => {}
        }
    }
    cards
}

fn unreadable<T>(id: &str, line: &str) -> T {
    panic!("card {id}: cannot read \"{line}\"")
}

/// "+30.000", "−30.000" (or "-"), "30.000".
fn money(s: &str) -> Option<i64> {
    let (sign, digits) = match s.strip_prefix(['−', '-']) {
        Some(rest) => (-1, rest),
        None => (1, s.strip_prefix('+').unwrap_or(s)),
    };
    digits.replace('.', "").parse::<i64>().ok().map(|a| sign * a)
}

/// The first `N` amounts in a line ("Gehalt 80.000 · Bonus 160.000").
fn amounts<const N: usize>(line: &str) -> Option<[i64; N]> {
    let found: Vec<i64> = line.split_whitespace().filter_map(money).collect();
    found.get(..N)?.try_into().ok()
}

fn who(s: &str) -> Option<Who> {
    match s {
        "Bank" | "von der Bank" => Some(Who::Bank),
        "von einem" | "an einen" => Some(Who::One),
        "von jedem" | "an jeden" => Some(Who::Each),
        _ => None,
    }
}

/// One line: "+20.000 Bank", "−30.000 an einen", "+10.000 Bank je Mitfahrer", "ein Mitfahrer".
fn part(s: &str) -> Option<Part> {
    if s == "ein Mitfahrer" {
        return Some(Part::Peg);
    }
    let (amount, rest) = s.split_once(' ')?;
    let a = money(amount)?;
    match rest {
        "Bank je Mitfahrer" => Some(Part::PerPeg(a)),
        _ => Some(Part::Money(a, who(rest)?)),
    }
}

/// A card's effect line, as the card list writes it.
pub fn effect(line: &str) -> Option<Effect> {
    if let Some(rest) = line.strip_prefix("A ") {
        let (a, b) = rest.split_once(" · B ")?;
        return Some(Effect::Choice(part(a)?, part(b)?));
    }
    if let Some(rest) = line.strip_prefix("Dreh × ") {
        let (per, from) = rest.split_once(' ')?;
        return Some(Effect::Spin { per: money(per)?, who: who(from)? });
    }
    if let Some(rest) = line.strip_prefix("Rot ") {
        let (red, black) = rest.split_once(" · Schwarz ")?;
        let bank = |s: &str| s.strip_suffix(" Bank").and_then(money);
        return Some(Effect::Colour { red: bank(red)?, black: bank(black)? });
    }
    if let Some(rest) = line.strip_prefix("alle drehen, die höchste Zahl bekommt ") {
        let (prize, from) = rest.split_once(' ')?;
        return Some(Effect::AllSpin { prize: money(prize)?, who: who(from)? });
    }
    if let Some(rest) = line.strip_prefix("du und ein Mitspieler drehen, die höhere Zahl bekommt ") {
        return Some(Effect::Duel(money(rest.strip_suffix(" von der Bank")?)?));
    }
    part(line).map(Effect::Do)
}
