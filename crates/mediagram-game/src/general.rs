//! The bundled general-knowledge pack.

use std::collections::HashMap;
use std::sync::{Arc, LazyLock};

use serde::Deserialize;

use crate::quiz_config::Question;

/// The categories every pack entry belongs to.
pub const CATEGORIES: [&str; 17] = [
    "Geografie",
    "Natur & Tiere",
    "Geschichte",
    "Wissenschaft & Technik",
    "Sport",
    "Musik",
    "Kunst & Literatur",
    "Essen & Trinken",
    "Sprache",
    "Film & Fernsehen",
    "Kinderwissen",
    "Alltag",
    "Sternenstaub",
    "Videospiele",
    "Popkultur",
    "Promis",
    "Gesellschaft",
];

/// One pack entry as written in `questions/allgemein.json`.
#[derive(Debug, Clone, Deserialize)]
pub struct GeneralEntry {
    pub category: String,
    pub text: String,
    pub correct: String,
    pub wrong: [String; 3],
    /// Where the fact was checked; kept in the file only.
    pub source: String,
    /// A picture shown with the question, a file in `client/public/fragen/`. It shows
    /// something the question names, never the answer.
    #[serde(default)]
    pub image: Option<String>,
    /// Where the picture comes from; kept in the file only.
    #[serde(default)]
    pub image_source: Option<String>,
    /// Where the question comes from; "Insider: <title>" marks a question about a film or series of the library.
    #[serde(default)]
    pub origin: Option<String>,
}

/// The app files' folder (`client/public/`) that holds the questions' pictures.
pub(crate) const IMAGE_DIR: &str = "fragen";

/// The 18+ category, kept in `allgemein.json` with the rest but asked only when the lobby's
/// *Matratzensport (ab 18)* switch is on, which kids mode keeps off.
pub const ADULT_CATEGORY: &str = "Matratzensport";

/// The insider questions: each one's text and the film or series it is about. Kopfnuss asks them in
/// Stammpublikum only.
pub(crate) static INSIDER: LazyLock<Arc<HashMap<String, String>>> = LazyLock::new(|| {
    let titled = all_entries().into_iter().filter_map(|e| {
        let title = e.origin.as_deref()?.strip_prefix("Insider:")?.trim().to_string();
        Some((e.text, title))
    });
    Arc::new(titled.collect())
});

fn all_entries() -> Vec<GeneralEntry> {
    serde_json::from_str(include_str!("../questions/allgemein.json")).expect("bundled pack parses")
}

/// Every entry but the 18+ ones.
pub fn general_pack_entries() -> Vec<GeneralEntry> {
    all_entries().into_iter().filter(|e| e.category != ADULT_CATEGORY).collect()
}

pub fn adult_pack_entries() -> Vec<GeneralEntry> {
    all_entries().into_iter().filter(|e| e.category == ADULT_CATEGORY).collect()
}

fn questions(entries: Vec<GeneralEntry>) -> Vec<Question> {
    entries
        .into_iter()
        .map(|e| Question {
            category: e.category,
            text: e.text,
            correct: e.correct,
            wrong: e.wrong,
            image: e.image.map(|file| format!("/{IMAGE_DIR}/{file}")),
        })
        .collect()
}

pub fn general_pack() -> Vec<Question> {
    questions(general_pack_entries())
}

pub fn adult_pack() -> Vec<Question> {
    questions(adult_pack_entries())
}

#[cfg(test)]
#[path = "general_tests.rs"]
mod tests;
