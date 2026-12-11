//! Gipfelsturm's material: the Folge and Vokale puzzles of the Sag's doch einfach pack, which only
//! Gipfelsturm asks, and the Outquizzed estimates that settle a tie at the top. Both go through the
//! night's question history, so an evening repeats none until its kind is spent.

use std::collections::HashSet;
use std::sync::LazyLock;

use rand::Rng;
use rand::seq::{IndexedRandom, SliceRandom};
use serde::Deserialize;

use crate::im_bilde::outquizzed;
use crate::protocol::HillQuiz;

/// The estimate keypad's largest number, in hundredths: 100.000,00.
pub(crate) const ESTIMATE_MAX: u32 = 10_000_000;

/// One puzzle as Gipfelsturm plays it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Puzzle {
    pub id: String,
    pub quiz: HillQuiz,
    /// What a Vokale puzzle's four items are.
    pub category: Option<String>,
    /// Folge: the three items in their order. Vokale: the four items without their vowels. Verbindung: the four
    /// things that belong together.
    pub shown: Vec<String>,
    /// Folge: the fourth item. Vokale: the four items, in the order of `shown`. Verbindung: what connects them.
    pub answers: Vec<String>,
    /// Why a Folge runs as it does, for the solution.
    pub rule: Option<String>,
}

#[derive(Deserialize)]
struct Item {
    shown: String,
    answer: String,
}

/// A Folge, Vokale or Verbindung entry of the pack; each kind fills its own fields.
#[derive(Deserialize)]
struct Raw {
    id: String,
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    category: Option<String>,
    #[serde(default)]
    items: Vec<Item>,
    #[serde(default)]
    shown: Vec<String>,
    #[serde(default)]
    clues: Vec<String>,
    #[serde(default)]
    answer: Option<String>,
    #[serde(default)]
    rule: Option<String>,
}

pub(crate) static PUZZLES: LazyLock<Vec<Puzzle>> = LazyLock::new(|| {
    let all: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("../questions/sags-doch-einfach.json")).expect("bundled puzzles parse");
    // The pack's last kind (Mauer) has fields of its own shape and no game yet, so only these three are read.
    all.into_iter()
        .filter(|v| matches!(v["type"].as_str(), Some("folge" | "vokale" | "verbindung")))
        .map(|v| {
            let raw: Raw = serde_json::from_value(v).expect("a Folge, Vokale or Verbindung puzzle parses");
            match raw.kind.as_str() {
                "verbindung" => Puzzle {
                    id: raw.id,
                    quiz: HillQuiz::Verbindung,
                    category: None,
                    shown: raw.clues,
                    answers: raw.answer.into_iter().collect(),
                    rule: None,
                },
                "folge" => Puzzle {
                    id: raw.id,
                    quiz: HillQuiz::Folge,
                    category: None,
                    shown: raw.shown,
                    answers: raw.answer.into_iter().collect(),
                    rule: raw.rule,
                },
                _ => Puzzle {
                    id: raw.id,
                    quiz: HillQuiz::Vokale,
                    category: raw.category,
                    shown: raw.items.iter().map(|i| i.shown.clone()).collect(),
                    answers: raw.items.into_iter().map(|i| i.answer).collect(),
                    rule: None,
                },
            }
        })
        .collect()
});

fn key(p: &Puzzle) -> String {
    format!("sde:{}", p.id)
}

/// `count` puzzles of `quiz` not asked since the kind last started over; when too few are left, the
/// kind starts over, the other packs' history kept.
pub(crate) fn draw_puzzles(quiz: HillQuiz, count: usize, rng: &mut impl Rng, used: &mut HashSet<String>) -> Vec<Puzzle> {
    let of_kind = || PUZZLES.iter().filter(move |p| p.quiz == quiz);
    if of_kind().filter(|p| !used.contains(&key(p))).count() < count {
        of_kind().for_each(|p| {
            used.remove(&key(p));
        });
    }
    let mut fresh: Vec<&Puzzle> = of_kind().filter(|p| !used.contains(&key(p))).collect();
    fresh.shuffle(rng);
    fresh.truncate(count);
    used.extend(fresh.iter().map(|p| key(p)));
    fresh.into_iter().cloned().collect()
}

/// An estimate question and its answer.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Estimate {
    pub text: String,
    pub hundredths: u32,
    /// The answer as the pack writes it, `11,7`.
    pub answer: String,
}

/// The estimates the keypad can take: above zero, up to [`ESTIMATE_MAX`].
pub(crate) static ESTIMATES: LazyLock<Vec<Estimate>> = LazyLock::new(|| {
    outquizzed()
        .into_iter()
        .filter(|s| s.kind == "schaetzung")
        .filter_map(|s| {
            let hundredths = hundredths(&s.correct).filter(|&h| h > 0 && h <= ESTIMATE_MAX)?;
            Some(Estimate { text: s.text, hundredths, answer: s.correct })
        })
        .collect()
});

/// A number as the pack writes it, `11,7` or `1971`, in hundredths; `None` for anything else, a minus included.
pub(crate) fn hundredths(text: &str) -> Option<u32> {
    let (whole, part) = text.split_once(',').unwrap_or((text, ""));
    if whole.is_empty() || part.len() > 2 || !whole.bytes().chain(part.bytes()).all(|b| b.is_ascii_digit()) {
        return None;
    }
    let total = whole.parse::<u64>().ok()? * 100 + format!("{part:0<2}").parse::<u64>().ok()?;
    u32::try_from(total).ok()
}

fn estimate_key(e: &Estimate) -> String {
    format!("schaetzung:{}", e.text)
}

/// One estimate not asked since they last started over; when all were, they start over.
pub(crate) fn draw_estimate(rng: &mut impl Rng, used: &mut HashSet<String>) -> Option<Estimate> {
    if ESTIMATES.iter().all(|e| used.contains(&estimate_key(e))) {
        ESTIMATES.iter().for_each(|e| {
            used.remove(&estimate_key(e));
        });
    }
    let fresh: Vec<&Estimate> = ESTIMATES.iter().filter(|e| !used.contains(&estimate_key(e))).collect();
    let pick = (*fresh.choose(rng)?).clone();
    used.insert(estimate_key(&pick));
    Some(pick)
}

#[cfg(test)]
#[path = "kopfnuss_hill_material_tests.rs"]
mod tests;
