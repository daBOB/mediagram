//! The drawing board as a player sees it during Kritzelei: the drawer takes the board, draws for a while,
//! and says who guessed it. No strokes are sent: nobody judges the drawing.

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use crate::protocol::{BoardAct, BoardScreen, ServerTime};

pub(super) struct BoardBot {
    rng: StdRng,
    last: Option<String>,
}

impl BoardBot {
    pub(super) fn new(seed: u64) -> Self {
        Self { rng: StdRng::seed_from_u64(seed), last: None }
    }

    /// The board's next act on `screen` and when, once per new screen.
    pub(super) fn decide(&mut self, screen: &BoardScreen, now: ServerTime) -> Option<(ServerTime, BoardAct)> {
        let key = match screen {
            BoardScreen::Handover { turn, .. } => format!("handover {turn}"),
            BoardScreen::Drawing { turn, .. } => format!("drawing {turn}"),
            BoardScreen::Picking { turn, .. } => format!("picking {turn}"),
            // a pause puts the board on hold: a tap sent into it was lost, so the drawer looks again after it
            BoardScreen::Wait { .. } => {
                self.last = None;
                return None;
            }
            _ => return None,
        };
        if self.last.as_deref() == Some(key.as_str()) {
            return None;
        }
        self.last = Some(key);
        match screen {
            BoardScreen::Handover { .. } => Some((now + self.rng.random_range(2_000.0..=5_000.0), BoardAct::Ready)),
            // Someone guesses it in time six turns in ten; otherwise the clock runs out.
            BoardScreen::Drawing { .. } if self.rng.random_bool(0.6) => {
                Some((now + self.rng.random_range(10_000.0..=40_000.0), BoardAct::Guessed))
            }
            BoardScreen::Picking { guessers, .. } => {
                let player = (!guessers.is_empty() && self.rng.random_bool(0.7)).then(|| guessers[self.rng.random_range(0..guessers.len())].id);
                Some((now + self.rng.random_range(2_000.0..=4_000.0), BoardAct::Pick { player }))
            }
            _ => None,
        }
    }
}
