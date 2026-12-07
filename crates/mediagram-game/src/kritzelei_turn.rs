//! How a Kritzelei turn moves on: from the look at the word to the drawing, to who got it, to the next drawer.

use crate::game::{ActionError, GameCtx};
use crate::kritzelei::{KritzeleiGame, Stage};
use crate::kritzelei_clock::TurnClock;
use crate::protocol::{PlayerId, ServerTime};

const WHO: &str = "Wer soll das sein?";

impl KritzeleiGame {
    /// The look is over: drawing opens, and the clock runs from that moment if the board is there.
    pub(crate) fn begin_drawing_if_due(&mut self, now: ServerTime) {
        if let Stage::Look { starts_at } = self.stage {
            if now >= starts_at {
                self.stage = Stage::Drawing;
                if self.board_present {
                    self.clock.start(starts_at);
                }
            }
        }
    }

    pub(crate) fn next_turn(&mut self) {
        self.ops.clear();
        self.held = 0;
        self.clock = TurnClock::new(self.cfg.draw_ms);
        if self.index + 1 < self.turns.len() {
            self.index += 1;
            self.stage = Stage::Handover;
        } else {
            self.stage = Stage::Final;
        }
    }

    /// Who got it, or `None` for nobody; either way the word is revealed.
    pub(crate) fn pick(&mut self, ctx: &mut GameCtx, guesser: Option<PlayerId>) -> Result<(), ActionError> {
        let drawer = self.drawer();
        if let Some(guesser) = guesser {
            if guesser == drawer || !ctx.players.iter().any(|p| p.id == guesser) {
                return Err(ActionError::NotAllowed(WHO));
            }
            for p in ctx.players.iter_mut() {
                if p.id == guesser {
                    p.score += self.cfg.guesser_points;
                } else if p.id == drawer {
                    p.score += self.cfg.drawer_points;
                }
            }
        }
        self.stage = Stage::Reveal { guesser, ends_at: ctx.now + self.cfg.reveal_ms };
        Ok(())
    }
}
