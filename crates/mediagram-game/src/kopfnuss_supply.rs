//! Where Kopfnuss gets its questions: the general pack by category, plus the
//! film questions as one category of their own. Asked questions are marked in
//! the shared history as they are taken, so a later game, tonight or on a later
//! night (Kopfnuss or Quiz), does not repeat them.

use std::collections::HashMap;
use std::sync::Arc;

use rand::rngs::StdRng;
use rand::seq::{IndexedRandom, SliceRandom};

use crate::question_history::{Asked, AskedGuard};
use crate::quiz_config::Question;

/// The category the film questions from the library are filed under.
pub(crate) const FILMS: &str = "Eure Filme";

pub(crate) struct QuestionSupply {
    general: Arc<Vec<Question>>,
    /// Drawn by the factory and already in the night's history.
    films: Vec<Question>,
    used: Arc<Asked>,
    /// After [`QuestionSupply::split_insider`]: the insider questions' texts and titles, kept out of
    /// every draw but the insider ones.
    insider: Option<Arc<HashMap<String, String>>>,
    /// Open questions a game may ask; fewer left tonight and they start over.
    needed: usize,
}

impl QuestionSupply {
    /// Starts the general pack over when fewer than `needed` of it are left
    /// tonight, like the buzzer quiz does.
    pub(crate) fn new(
        general: Arc<Vec<Question>>,
        films: Vec<Question>,
        used: Arc<Asked>,
        needed: usize,
    ) -> Self {
        let films = films.into_iter().map(|f| Question { category: FILMS.into(), ..f }).collect();
        let supply = Self { general, films, used, insider: None, needed };
        supply.start_over_if_short();
        supply
    }

    /// Starts the open questions over when fewer than `needed` are left tonight. Only their keys go:
    /// the film and insider histories share this set.
    fn start_over_if_short(&self) {
        let open: Vec<&Question> = self.general.iter().filter(|q| self.insider.as_ref().is_none_or(|t| !t.contains_key(&q.text))).collect();
        let mut used = self.history();
        if open.iter().filter(|q| !used.contains(&q.text)).count() < self.needed {
            used.retain(|k| !open.iter().any(|q| q.text == *k));
        }
    }

    pub(crate) fn history(&self) -> AskedGuard<'_> {
        self.used.lock()
    }

    /// Unasked questions of `category`, or of every general category with `None`.
    fn fresh(&self, category: Option<&str>) -> Vec<&Question> {
        if category == Some(FILMS) {
            return self.films.iter().collect();
        }
        let used = self.history();
        let open = |q: &&Question| self.insider.as_ref().is_none_or(|t| !t.contains_key(&q.text));
        self.general
            .iter()
            .filter(|q| category.is_none_or(|c| q.category == c) && !used.contains(&q.text))
            .filter(open)
            .collect()
    }

    /// From now on the open draws ask no insider question; those are asked by
    /// [`QuestionSupply::take_insider`] alone.
    pub(crate) fn split_insider(mut self, titles: Arc<HashMap<String, String>>) -> Self {
        self.insider = Some(titles);
        // The check in `new` counted the insider questions too, which the open draws no longer ask.
        self.start_over_if_short();
        self
    }

    /// The insider questions of the pack, unasked or not.
    fn insider_questions(&self) -> Vec<&Question> {
        let Some(titles) = &self.insider else { return Vec::new() };
        self.general.iter().filter(|q| titles.contains_key(&q.text)).collect()
    }

    /// Whether the library gives insider questions at all tonight.
    pub(crate) fn has_insider(&self) -> bool {
        !self.insider_questions().is_empty()
    }

    /// `count` categories by lot among those with an unasked insider question. When fewer are left,
    /// the categories that ran out start over first, so the doors stay full.
    pub(crate) fn offer_insider(&mut self, count: usize, rng: &mut StdRng) -> Vec<String> {
        let insider = self.insider_questions();
        let mut all: Vec<&str> = insider.iter().map(|q| q.category.as_str()).collect();
        all.sort_unstable();
        all.dedup();
        let mut used = self.history();
        let open = |used: &AskedGuard| -> Vec<&str> {
            all.iter().copied().filter(|c| insider.iter().any(|q| q.category == *c && !used.contains(&q.text))).collect()
        };
        if open(&used).len() < count {
            let spent: Vec<&str> = all.iter().copied().filter(|c| !open(&used).contains(c)).collect();
            used.retain(|k| !insider.iter().any(|q| q.text == *k && spent.contains(&q.category.as_str())));
        }
        open(&used).choose_multiple(rng, count).map(|c| c.to_string()).collect()
    }

    /// One unasked insider question of `category` with its film's or series' title, now marked as asked.
    pub(crate) fn take_insider(&mut self, category: &str, rng: &mut StdRng) -> Option<(Question, String)> {
        let titles = self.insider.clone()?;
        let question = {
            let used = self.history();
            let fresh: Vec<&Question> =
                self.insider_questions().into_iter().filter(|q| q.category == category && !used.contains(&q.text)).collect();
            (*fresh.choose(rng)?).clone()
        };
        self.history().insert(question.text.clone());
        let title = titles.get(&question.text).cloned().unwrap_or_default();
        Some((question, title))
    }

    pub(crate) fn left(&self, category: &str) -> usize {
        self.fresh(Some(category)).len()
    }

    /// Up to `count` distinct categories that can still fill a round of `per_round`.
    pub(crate) fn offer(&self, rng: &mut StdRng, count: usize, per_round: usize) -> Vec<String> {
        let mut categories: Vec<&str> = self.general.iter().map(|q| q.category.as_str()).collect();
        categories.sort_unstable();
        categories.dedup();
        let open: Vec<&str> =
            categories.into_iter().chain([FILMS]).filter(|c| self.left(c) >= per_round.max(1)).collect();
        open.choose_multiple(rng, count).map(|c| c.to_string()).collect()
    }

    /// Up to `n` unasked questions of `category`, now marked as asked.
    pub(crate) fn take(&mut self, category: &str, n: usize, rng: &mut StdRng) -> Vec<Question> {
        if category == FILMS {
            let keep = self.films.len().saturating_sub(n);
            return self.films.split_off(keep);
        }
        self.draw(Some(category), n, rng)
    }

    /// Up to `n` unasked general questions of any category, for the finale.
    pub(crate) fn deck(&mut self, n: usize, rng: &mut StdRng) -> Vec<Question> {
        self.draw(None, n, rng)
    }

    fn draw(&mut self, category: Option<&str>, n: usize, rng: &mut StdRng) -> Vec<Question> {
        let mut fresh: Vec<Question> = self.fresh(category).into_iter().cloned().collect();
        fresh.shuffle(rng);
        fresh.truncate(n);
        self.history().extend(fresh.iter().map(|q| q.text.clone()));
        fresh
    }
}

#[cfg(test)]
#[path = "kopfnuss_supply_tests.rs"]
mod tests;
