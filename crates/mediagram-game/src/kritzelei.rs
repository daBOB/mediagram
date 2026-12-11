//! Kritzelei: one player draws a word on the iPad, the TV shows the line as it
//! grows, the room guesses out loud and the drawer taps who got it.

use crate::game::{ActionError, Game, GameCtx, ViewCtx};
use crate::kritzelei_clock::TurnClock;
pub use crate::kritzelei_config::KritzeleiConfig;
use crate::kritzelei_rules::turn_order;
use crate::protocol::{Action, BoardAct, BoardScreen, Buzz, DrawOp, PhoneScreen, PlayerId, Ranking, ServerTime, TvScene};
use crate::room_seats::Player;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Stage {
    /// The word stays hidden until the drawer taps "Ich bin dran".
    Handover,
    /// The drawer reads the word; nothing can be drawn and the clock waits until `starts_at`.
    Look { starts_at: ServerTime },
    Drawing,
    /// The who-got-it list is open; the clock stands. Opened by the time running out, it closes at `closes_at`.
    Picking { closes_at: Option<ServerTime> },
    Reveal { guesser: Option<PlayerId>, ends_at: ServerTime },
    Final,
}

pub struct KritzeleiGame {
    pub(crate) cfg: KritzeleiConfig,
    /// Who draws each turn.
    pub(crate) turns: Vec<PlayerId>,
    /// The word of each turn, by the same index.
    pub(crate) words: Vec<&'static str>,
    /// The topic every word comes from; none when the words are mixed.
    pub(crate) topic: Option<&'static str>,
    pub(crate) index: usize,
    pub(crate) stage: Stage,
    pub(crate) clock: TurnClock,
    /// The turn's drawing, append-only.
    pub(crate) ops: Vec<DrawOp>,
    /// Points `ops` hold.
    pub(crate) held: usize,
    /// The last Line was refused, so no `More` may continue the stroke before it.
    pub(crate) line_refused: bool,
    pub(crate) board_present: bool,
    pub(crate) booked: Vec<crate::points_book::Booked>,
}

impl KritzeleiGame {
    pub(crate) fn new(cfg: KritzeleiConfig, deck: Vec<&'static str>, players: &[Player], _now: ServerTime) -> Self {
        let turns = turn_order(players, cfg.two_rounds_below, cfg.length);
        Self {
            clock: TurnClock::new(cfg.draw_ms),
            stage: if turns.is_empty() { Stage::Final } else { Stage::Handover },
            turns,
            words: deck,
            topic: None,
            index: 0,
            ops: Vec::new(),
            held: 0,
            line_refused: false,
            booked: Vec::new(),
            board_present: true,
            cfg,
        }
    }

    pub(crate) fn with_topic(mut self, topic: Option<&'static str>) -> Self {
        self.topic = topic;
        self
    }

    /// `count` drawers by lot instead of once round the table, as a Gipfelsturm round plays it.
    pub(crate) fn with_drawers(mut self, count: usize, players: &[Player], rng: &mut impl rand::Rng) -> Self {
        use rand::seq::IndexedRandom;
        let here: Vec<PlayerId> = players.iter().filter(|p| p.connected()).map(|p| p.id).collect();
        self.turns = here.choose_multiple(rng, count).copied().collect();
        self
    }

    pub(crate) fn drawer(&self) -> PlayerId {
        self.turns.get(self.index).copied().unwrap_or_default()
    }

    /// The turn's word; the deck holds more words than any game has turns.
    pub(crate) fn word(&self) -> &'static str {
        self.words.get(self.index).copied().unwrap_or_default()
    }
}

impl Game for KritzeleiGame {
    fn take_booked(&mut self) -> Vec<crate::points_book::Booked> {
        std::mem::take(&mut self.booked)
    }

    /// Phones only watch; everything is done on the board.
    fn on_action(&mut self, _ctx: &mut GameCtx, _player: PlayerId, _action: &Action) -> Result<(), ActionError> {
        Err(ActionError::Ignored)
    }

    fn on_tick(&mut self, ctx: &mut GameCtx) {
        self.begin_drawing_if_due(ctx.now);
        match self.stage {
            // At 0 the list opens by itself, so a shout in the last second still counts.
            Stage::Drawing if self.clock.left(ctx.now) <= 0.0 => {
                self.clock.pause(ctx.now);
                self.stage = Stage::Picking { closes_at: Some(ctx.now + self.cfg.grace_ms) };
            }
            // Nobody was named in time. Naming nobody cannot be refused.
            Stage::Picking { closes_at: Some(at) } if ctx.now >= at && self.board_present => {
                let _ = self.pick(ctx, None);
            }
            Stage::Reveal { ends_at, .. } if ctx.now >= ends_at => self.next_turn(),
            _ => {}
        }
    }

    fn phone_screen(&self, view: &ViewCtx, player: PlayerId) -> PhoneScreen {
        self.phone_view(view, player)
    }

    fn tv_scene(&self, view: &ViewCtx) -> TvScene {
        self.tv_view(view)
    }

    fn board_screen(&self, view: &ViewCtx) -> BoardScreen {
        self.board_view(view)
    }

    fn phone_buzz(&self, _view: &ViewCtx, player: PlayerId) -> Option<Buzz> {
        self.buzz(player)
    }

    fn ranking(&self, players: &[Player]) -> Option<Ranking> {
        (self.stage == Stage::Final).then(|| Ranking::by_score(players))
    }

    fn on_board(&mut self, ctx: &mut GameCtx, act: &BoardAct) -> Result<(), ActionError> {
        let now = ctx.now;
        self.begin_drawing_if_due(now);
        match (self.stage, act) {
            (Stage::Handover, BoardAct::Ready) => {
                self.stage = Stage::Look { starts_at: now + self.cfg.look_ms };
                self.begin_drawing_if_due(now);
            }
            (Stage::Handover, BoardAct::Skip) => self.next_turn(),
            (Stage::Drawing, BoardAct::Guessed) => {
                self.clock.pause(now);
                // A tap that beats the tick after the time ran out opens the same list the tick would have.
                let time_up = self.clock.left(now) <= 0.0;
                self.stage = Stage::Picking { closes_at: time_up.then_some(now + self.cfg.grace_ms) };
            }
            (Stage::Picking { .. }, BoardAct::KeepDrawing) if self.clock.left(now) > 0.0 => {
                self.clock.start(now);
                self.stage = Stage::Drawing;
            }
            (Stage::Drawing | Stage::Picking { .. }, BoardAct::Pick { player }) => self.pick(ctx, *player)?,
            (Stage::Drawing, BoardAct::Draw { op }) => self.draw(op)?,
            _ => return Err(ActionError::Ignored),
        }
        Ok(())
    }

    /// Safe to hear twice: starting a running clock or pausing a paused one changes nothing.
    fn on_board_presence(&mut self, now: ServerTime, present: bool) {
        self.begin_drawing_if_due(now);
        let back = present && !self.board_present;
        self.board_present = present;
        // Nobody could tap a board that was away: its seconds to say who got it start again.
        if let (true, Stage::Picking { closes_at: Some(_) }) = (back, self.stage) {
            self.stage = Stage::Picking { closes_at: Some(now + self.cfg.grace_ms) };
        }
        if self.stage == Stage::Drawing {
            if present { self.clock.start(now) } else { self.clock.pause(now) }
        }
    }

    fn drawing(&self) -> Option<(u32, &[DrawOp])> {
        (self.stage != Stage::Final).then_some((self.index as u32 + 1, self.ops.as_slice()))
    }
}

#[cfg(test)]
#[path = "kritzelei_tests.rs"]
pub(crate) mod tests;

#[cfg(test)]
#[path = "kritzelei_game_clock_tests.rs"]
mod game_clock_tests;

#[cfg(test)]
#[path = "kritzelei_look_tests.rs"]
mod look_tests;

#[cfg(test)]
#[path = "kritzelei_grace_tests.rs"]
mod grace_tests;
