//! Wire types of the TV view. The TV is allowed to be game specific: each
//! game adds a scene variant.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::protocol::{
    CardsScene, DreifelderScene, FixNote, FluechtigScene, GameEntry, GrandAlleeScene, KopfnussScene, KritzeleiScene,
    LetztesWortScene, LobbySettings, NachtwacheScene, Pause, PlayerId, PlayerInfo, PosterScene, PreisfrageScene,
    BuzzRoundScene, QuizScene, RaceScene, ServerTime, SpielwieseScene, TapSetScene, ZuendstoffScene,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TvView {
    pub join_url: String,
    pub players: Vec<PlayerInfo>,
    pub scene: TvScene,
    /// How the game placed its players once it is over; the awards ceremony shows it.
    // boxed: the TV view is already the largest message
    pub ranking: Option<Box<Ranking>>,
    /// The admin's last correction, shown until its `until`.
    pub note: Option<FixNote>,
    /// Set while the game waits for a phone that went away.
    #[serde(default)]
    pub pause: Option<Pause>,
    /// How far the game's clock is behind the host's: every time in the view is on the game's clock.
    #[serde(default)]
    pub clock_shift: ServerTime,
}

/// How a finished game placed its players, best first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Ranking {
    pub places: Vec<Placed>,
    /// A side won together (Flüchtig): its players share place 1, everyone else lost, and
    /// points carry nothing, so the TV stages only the winners and the phones say won or lost.
    pub side: bool,
    /// The ending shows places only: the points did not decide the order (Kopfnuss), so they would
    /// contradict the podium.
    pub hide_points: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Placed {
    pub player: PlayerId,
    /// 1 for the winner; players who tie share a place.
    pub place: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum TvScene {
    Lobby {
        min_players: u8,
        settings: LobbySettings,
        leader_name: Option<String>,
        /// Why the chosen game cannot start yet.
        blocked: Option<String>,
        /// The game catalogue, in lobby order.
        games: Vec<GameEntry>,
        /// A drawing board is connected.
        board: bool,
        /// The game was started and begins at this time: the lobby counts down to it.
        starts_at: Option<ServerTime>,
    },
    Quiz { scene: QuizScene },
    Poster { scene: PosterScene },
    Race { scene: RaceScene },
    Cards { scene: CardsScene },
    Kopfnuss { scene: KopfnussScene },
    GrandAllee { scene: GrandAlleeScene },
    Dreifelder { scene: DreifelderScene },
    Fluechtig { scene: FluechtigScene },
    Preisfrage { scene: PreisfrageScene },
    Kritzelei { scene: KritzeleiScene },
    Zuendstoff { scene: ZuendstoffScene },
    LetztesWort { scene: LetztesWortScene },
    TapSet { scene: TapSetScene },
    BuzzRound { scene: BuzzRoundScene },
    Nachtwache { scene: NachtwacheScene },
    Spielwiese { scene: SpielwieseScene },
}
