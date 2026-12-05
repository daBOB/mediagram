//! Spielwiese's entry in the catalogue.

use crate::catalogue::{CatalogueEntry, Kids, Need, Seats};
use crate::spielwiese::SpielwieseGame;

pub(crate) const ENTRY: CatalogueEntry = CatalogueEntry {
    name: "Spielwiese", seats: Seats::Range(2, 8), timed: false, sized: false,
    kids: Kids::Plays, board: false, pads: true, needs: Need::Nothing,
    start: |_, ctx, _| Box::new(SpielwieseGame::new(ctx.players, ctx.now)),
};
