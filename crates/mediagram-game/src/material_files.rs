//! A night's material from disk, for the dev host and the simulation: a title list whose image paths are
//! relative to the workspace root, and a Preisfrage article folder with `articles.json` and its photos.

use std::path::PathBuf;
use std::sync::Arc;

use crate::{ArticleList, GameTitle, ImageKind, ImageLookup};

const WORKSPACE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

/// The titles of `path`, their posters and stills found from the workspace root.
pub fn load_titles(path: &str) -> std::io::Result<Vec<GameTitle>> {
    let mut titles: Vec<GameTitle> = serde_json::from_str(&std::fs::read_to_string(path)?)?;
    for t in &mut titles {
        for image in [&mut t.poster, &mut t.still].into_iter().flatten() {
            *image = std::path::Path::new(WORKSPACE).join(&*image);
        }
    }
    Ok(titles)
}

/// The list in `dir` and a lookup that answers each photo from beside it.
pub fn load_articles(dir: &str) -> std::io::Result<(ArticleList, ImageLookup)> {
    let list = ArticleList::from_json(&std::fs::read_to_string(PathBuf::from(dir).join("articles.json"))?)?;
    let dir = PathBuf::from(dir);
    let lookup: ImageLookup = Arc::new(move |asin, kind| {
        let photo = dir.join(format!("photos-{asin}.jpg"));
        Box::pin(async move { (kind == ImageKind::Article && photo.is_file()).then_some(photo) })
    });
    Ok((list, lookup))
}
