//! Made-up material for simulated shows on a machine without the library's title list or Preisfrage's
//! article folder: enough films and series with posters, stills, years and casts for Poster-Raten and the
//! film questions, and enough articles for Preisfrage. Nothing here is ever shown to a person.

use std::path::PathBuf;

use super::table::Material;
use crate::articles::{Article, ArticleList};
use crate::titles::{GameTitle, TitleKind};

const FILMS: usize = 40;
const SERIES: usize = 20;
const ARTICLES: u32 = 40;

fn title(n: usize, kind: TitleKind) -> GameTitle {
    let word = if kind == TitleKind::Film { "Film" } else { "Serie" };
    GameTitle {
        key: format!("sample-{word}-{n}"),
        kind,
        title: format!("{word} Nummer {n}"),
        year: Some(1970 + (n as u16 * 7) % 55),
        poster: Some(PathBuf::from(format!("sample/{word}-{n}-poster.jpg"))),
        still: Some(PathBuf::from(format!("sample/{word}-{n}-still.jpg"))),
        directors: vec![format!("Regie {}", n % 13)],
        cast: (0..4).map(|c| format!("Darsteller {}", (n * 3 + c) % 37)).collect(),
        kids_ok: n.is_multiple_of(3),
    }
}

impl Material {
    /// Films, series and articles enough for every step of the show.
    pub fn sample() -> Self {
        let titles = (0..FILMS).map(|n| title(n, TitleKind::Film)).chain((0..SERIES).map(|n| title(n, TitleKind::Series))).collect();
        let articles = (0..ARTICLES)
            .map(|n| Article {
                asin: format!("B{n:09}"),
                name: format!("Ding {n}"),
                title: format!("Ein seltsames Ding Nummer {n}"),
                cents: 299 + n * 1_187 % 24_000,
                reviews: if n.is_multiple_of(2) { 5 } else { 800 },
            })
            .collect();
        Self { titles, articles: ArticleList { fetched: "2026-12-10T00:00:00Z".into(), articles } }
    }
}
