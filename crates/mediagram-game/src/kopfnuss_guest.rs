//! A guest round of the show: another game, started as the lobby would start it, run inside Kopfnuss.

use std::collections::BTreeMap;

use crate::game::Game;
use crate::kopfnuss_show::Pays;
use crate::protocol::{GameKind, PlayerId, ServerTime};

pub(crate) struct Guest {
    pub game: Box<dyn Game>,
    pub kind: GameKind,
    pub pays: Pays,
    /// Every score before the round; the round counts its own from 0.
    pub before: BTreeMap<PlayerId, i32>,
    /// Since when the drawing board is away, while it is.
    pub board_away_since: Option<ServerTime>,
}
