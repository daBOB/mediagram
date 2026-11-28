//! What the games drew: tonight's set, which keeps a night from repeating
//! itself, and the file every newly drawn question is appended to across
//! nights, served to the LAN for the question editor
//! (`tools/question-editor`) to show how worn each question is.
//!
//! A key is what a game marks: a general question's text, `lw:` + a Letztes
//! Wort prompt, `spruch:` + a proverb's start, `land:` + a country code,
//! `still:`/`year:`/`director:`/`cast:`/`poster:` + a title key.
//!
//! The file counts draws, not questions shown: a Kopfnuss finale deck counts
//! whole. A key is written when a lock adds it, so a pack that starts over and
//! draws the same question again under one lock (most games do) counts it once
//! that night; its first draw each night is always written.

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
    tonight: Mutex<HashSet<String>>,
    /// `None` keeps no history beyond tonight.
    file: Option<PathBuf>,
}

impl Asked {
    pub(crate) fn new(file: Option<PathBuf>) -> Self {
        Self { tonight: Mutex::default(), file }
    }

    /// Tonight's set; keys added through the guard are appended to the file when it drops.
    pub(crate) fn lock(&self) -> AskedGuard<'_> {
        // A poisoned lock still holds a usable set; losing it only risks a repeat.
        let set = self.tonight.lock().unwrap_or_else(|e| e.into_inner());
        let before = self.file.as_ref().map(|_| set.clone());
        AskedGuard { set, before, file: self.file.as_deref() }
    }
}

pub(crate) struct AskedGuard<'a> {
    set: MutexGuard<'a, HashSet<String>>,
    /// The set when locked, to tell the keys added since; only kept with a file.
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
            let lines = self.set.difference(before).map(|key| serde_json::json!({ "asked": key })).collect();
            append_log(file, lines);
        }
    }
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
