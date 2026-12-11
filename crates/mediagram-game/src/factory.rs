//! Builds the chosen game through its catalogue entry, from the lobby settings
//! and the night's material, remembering what was asked (across nights) and shown tonight.

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use rand::SeedableRng;
use rand::rngs::StdRng;

use crate::articles::ArticleList;
use crate::catalogue::entry;
use crate::film_questions::film_questions;
use crate::game::GameFactory;
use crate::general::adult_pack;
use crate::poster_lookup::PosterLookup;
use crate::protocol::LobbySettings;
use crate::question_history::{Asked, AskedGuard};
use crate::quiz_config::Question;
use crate::titles::TitlePool;

/// What a night's games are built from, and what they have used of it. A clone shares everything it
/// has used, so Kopfnuss keeps one to start its guest rounds from.
#[derive(Clone)]
pub(crate) struct Night {
    pub pool: Arc<TitlePool>,
    general: Arc<Vec<Question>>,
    /// The general pack plus *Matratzensport*, for nights with the 18+ switch on.
    with_adult: Arc<Vec<Question>>,
    pub textless: Option<PosterLookup>,
    pub articles: Arc<ArticleList>,
    /// Preisfrage's articles shown tonight, so a night repeats none until the list runs out.
    pub shown: Arc<Mutex<HashSet<String>>>,
    /// What was asked since each pack last started over, picked up from the last night's history.
    /// Shared with a running Kopfnuss, which marks questions as it asks them, and with Dreifelder.
    pub used: Arc<Asked>,
    /// A simulation's seed: every random draw of the night's games follows from it, so a show can be
    /// played again exactly. Real nights have none and draw at random.
    pub seed: Option<u64>,
    /// How many draws the night has handed out, so each one is its own.
    draws: Arc<AtomicU64>,
}

impl Night {
    /// The general questions the settings allow.
    pub(crate) fn general(&self, settings: &LobbySettings) -> &Arc<Vec<Question>> {
        if settings.asks_adult_questions() { &self.with_adult } else { &self.general }
    }

    pub(crate) fn new(
        pool: Arc<TitlePool>,
        general: Arc<Vec<Question>>,
        textless: Option<PosterLookup>,
        articles: Arc<ArticleList>,
        history: Option<PathBuf>,
        seed: Option<u64>,
    ) -> Self {
        let with_adult = Arc::new(general.iter().cloned().chain(adult_pack()).collect());
        let used = Arc::new(Asked::new(history));
        Night { pool, general, with_adult, textless, articles, shown: Arc::default(), used, seed, draws: Arc::default() }
    }

    /// The generator for one draw: the next of the seed's when the night has one, the OS's otherwise.
    pub(crate) fn rng(&self) -> StdRng {
        match self.seed {
            Some(seed) => StdRng::seed_from_u64(seed ^ self.draws.fetch_add(1, Ordering::Relaxed).wrapping_mul(0x9E37_79B9_7F4A_7C15)),
            None => StdRng::from_os_rng(),
        }
    }

    /// A seed for a game's own generator when the night has one; `None` keeps the game's random draw.
    pub(crate) fn game_seed(&self) -> Option<u64> {
        use rand::Rng;
        self.seed.map(|_| self.rng().random())
    }

    pub(crate) fn history(&self) -> AskedGuard<'_> {
        self.used.lock()
    }

    #[cfg(test)]
    pub(crate) fn for_test(pool: Arc<TitlePool>, general: Arc<Vec<Question>>, articles: Arc<ArticleList>) -> Self {
        Night {
            pool,
            with_adult: general.clone(),
            general,
            textless: None,
            articles,
            shown: Arc::default(),
            used: Arc::default(),
            seed: None,
            draws: Arc::default(),
        }
    }

    /// Up to `count` film questions, marked as asked tonight.
    pub(crate) fn films(&self, count: usize, rng: &mut StdRng) -> Vec<Question> {
        film_questions(&self.pool, &self.pool.eligible(false), rng, count, &mut self.history())
    }
}

/// The lobby blocks starting a game its material cannot supply, so none is
/// built short of it. `history` is the file every newly asked question is
/// appended to; `None` remembers only tonight.
pub fn game_factory(
    pool: Arc<TitlePool>,
    general: Arc<Vec<Question>>,
    textless: Option<PosterLookup>,
    articles: Arc<ArticleList>,
    history: Option<PathBuf>,
) -> GameFactory {
    night_factory(Night::new(pool, general, textless, articles, history, None))
}

/// The games of one night, built from `night`.
pub(crate) fn night_factory(mut night: Night) -> GameFactory {
    Box::new(move |ctx, settings| (entry(settings.game).start)(&mut night, ctx, settings))
}

#[cfg(test)]
#[path = "factory_tests.rs"]
mod tests;
