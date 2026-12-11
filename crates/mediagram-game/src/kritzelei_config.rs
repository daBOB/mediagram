//! Kritzelei's numbers, in one place, and its catalogue entry.


use crate::catalogue::{CatalogueEntry, Kids, Need, Seats};
use crate::host::ROOM_CAP;
use crate::kritzelei::KritzeleiGame;
use crate::kritzelei_words::{kids_deck, topic_deck};
use crate::protocol::{GameLength, GameSpeed, ServerTime};

#[derive(Debug, Clone)]
pub struct KritzeleiConfig {
    /// The drawer alone with the word before the clock runs; the lobby's tempo does not stretch it.
    pub look_ms: ServerTime,
    pub draw_ms: ServerTime,
    /// Once the time is up, the who-got-it list stays open this long for a shout in the last second.
    pub grace_ms: ServerTime,
    pub reveal_ms: ServerTime,
    pub guesser_points: i32,
    pub drawer_points: i32,
    /// Fewer players than this draw twice each.
    pub two_rounds_below: usize,
    /// The lobby's length: how many times round the table, see `turn_order`.
    pub length: GameLength,
    /// Points one turn's drawing may hold; ops beyond are dropped.
    pub max_points: usize,
    /// Values (x and y each count) one op may carry.
    pub max_batch: usize,
}

impl Default for KritzeleiConfig {
    fn default() -> Self {
        Self {
            look_ms: 5_000.0,
            draw_ms: 90_000.0,
            grace_ms: 5_000.0,
            reveal_ms: 6_000.0,
            guesser_points: 2,
            drawer_points: 1,
            two_rounds_below: 5,
            length: GameLength::Normal,
            max_points: 20_000,
            max_batch: 512,
        }
    }
}

impl KritzeleiConfig {
    /// At the lobby's length: how many times everyone draws.
    pub fn sized(mut self, length: GameLength) -> Self {
        self.length = length;
        self
    }

    /// At the lobby's tempo: the time to draw.
    pub fn at(mut self, speed: GameSpeed) -> Self {
        self.draw_ms = speed.stretch(self.draw_ms);
        self
    }
}

pub(crate) const ENTRY: CatalogueEntry = CatalogueEntry {
    // One draws, at least one guesses.
    name: "Kritzelei", seats: Seats::Range(2, ROOM_CAP), timed: true, sized: true,
    kids: Kids::Plays, board: true, pads: false, needs: Need::Nothing,
    start: |night, ctx, settings| {
        let cfg = KritzeleiConfig::default().at(settings.speed).sized(settings.length);
        let mut rng = night.rng();
        // Kids mode stays one mixed list of simple words; normal mode plays one topic.
        let (topic, words) = if settings.kids_only { (None, kids_deck(&mut rng)) } else { let (t, w) = topic_deck(&mut rng); (Some(t), w) };
        let game = KritzeleiGame::new(cfg, words, ctx.players, ctx.now).with_topic(topic);
        Box::new(match settings.length {
            GameLength::Exactly(drawers) => game.with_drawers(drawers, ctx.players, &mut rng),
            _ => game,
        })
    },
};
