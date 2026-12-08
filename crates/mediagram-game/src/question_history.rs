//! What the games drew since each pack last started over, kept across nights:
//! every key a game adds is appended to a file (`asked`), every key a pack
//! forgets when it starts over too (`cleared`), and the host replays the file
//! when it starts. So a new night repeats nothing an earlier night asked until
//! that pack has run out, without the games knowing. The same file, served to
//! the LAN, shows the question editor (`tools/question-editor`) how worn each
//! question is.
//!
//! A key is what a game marks: a general question's text, `lw:` + a Letztes
//! Wort prompt, `spruch:` + a proverb's start, `land:` + a country code, `gug:` + a
//! Gleich und Gleich set's two topics, `drn:` + a Der Reihe nach set's items,
//! `still:`/`year:`/`director:`/`cast:`/`ensemble:`/`poster:` + a title key.
//!
//! The file counts draws, not questions shown: a Kopfnuss finale deck counts
//! whole. Lines are written per lock, from the set's change under it, so a pack
//! that starts over and draws the same question again under one lock (most
//! games do) writes neither line for it: the replayed set is right, the count
//! is one short.

use std::collections::HashSet;
use std::ops::{Deref, DerefMut};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use axum::extract::State;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};

use crate::game_log::append_log;
use crate::server::AppState;

/// Kept beside the game log, in the app's files folder.
const FILE_NAME: &str = "question-history.jsonl";

pub(crate) fn beside(log: &Path) -> PathBuf {
    log.with_file_name(FILE_NAME)
}

#[derive(Default)]
pub(crate) struct Asked {
    /// The keys asked since their pack last started over.
    current: Mutex<HashSet<String>>,
    /// `None` keeps nothing beyond this run of the host.
    file: Option<PathBuf>,
}

impl Asked {
    /// Picks up where the file left off, or starts empty without one.
    pub(crate) fn new(file: Option<PathBuf>) -> Self {
        let current = file.as_deref().map(replay).unwrap_or_default();
        Self { current: Mutex::new(current), file }
    }

    /// The set; what changes through the guard is appended to the file when it drops.
    pub(crate) fn lock(&self) -> AskedGuard<'_> {
        // A poisoned lock still holds a usable set; losing it only risks a repeat.
        let set = self.current.lock().unwrap_or_else(|e| e.into_inner());
        let before = self.file.as_ref().map(|_| set.clone());
        AskedGuard { set, before, file: self.file.as_deref() }
    }
}

pub(crate) struct AskedGuard<'a> {
    set: MutexGuard<'a, HashSet<String>>,
    /// The set when locked, to tell what changed since; only kept with a file.
    before: Option<HashSet<String>>,
    file: Option<&'a Path>,
}

impl Deref for AskedGuard<'_> {
    type Target = HashSet<String>;
    fn deref(&self) -> &HashSet<String> {
        &self.set
    }
}

impl DerefMut for AskedGuard<'_> {
    fn deref_mut(&mut self) -> &mut HashSet<String> {
        &mut self.set
    }
}

impl Drop for AskedGuard<'_> {
    fn drop(&mut self) {
        if let (Some(file), Some(before)) = (self.file, &self.before) {
            let asked = self.set.difference(before).map(|key| serde_json::json!({ "asked": key }));
            let cleared = before.difference(&self.set).map(|key| serde_json::json!({ "cleared": key }));
            append_log(file, asked.chain(cleared).collect());
        }
    }
}

/// The set the file's lines leave behind. A missing file is an empty set; a line
/// cut short (the box lost power mid-append) is skipped.
fn replay(file: &Path) -> HashSet<String> {
    let mut set = HashSet::new();
    for line in std::fs::read_to_string(file).unwrap_or_default().lines() {
        let Ok(line) = serde_json::from_str::<serde_json::Value>(line) else { continue };
        if let Some(key) = line["asked"].as_str() {
            set.insert(key.to_string());
        } else if let Some(key) = line["cleared"].as_str() {
            set.remove(key);
        }
    }
    set
}

/// The history file, fetched over the LAN like the game log.
pub(crate) async fn serve_history(State(state): State<AppState>) -> Response {
    let Some(log) = &state.log else {
        return StatusCode::NOT_FOUND.into_response();
    };
    match tokio::fs::read(beside(log)).await {
        Ok(bytes) => ([(header::CONTENT_TYPE, "text/plain; charset=utf-8"), (header::CACHE_CONTROL, "no-store")], bytes).into_response(),
        // Nothing asked yet is an empty history, not a missing page.
        Err(_) => ([(header::CACHE_CONTROL, "no-store")], "").into_response(),
    }
}

#[cfg(test)]
#[path = "question_history_tests.rs"]
mod tests;
