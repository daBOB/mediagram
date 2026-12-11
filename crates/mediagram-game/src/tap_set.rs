//! A tap set game: every player solves the same small touch task on their own phone
//! while the TV waits, then the TV shows the solution and each player's result.
//! Each set is announced, played against the clock, solved and scored.

use std::collections::BTreeMap;

use rand::rngs::StdRng;

use crate::ask::HOUSE_GRACE_MS;
use crate::game::{ActionError, Game, GameCtx, ViewCtx};
use crate::protocol::{Action, PhoneScreen, PlayerId, Ranking, ServerTime, TvScene};
use crate::room_seats::Player;
pub use crate::tap_set_config::TapSetConfig;
use crate::tap_set_rules::{Sheet, Task, accepts, deal, next_right, points, right};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Stage {
    /// The TV names the set; the phones open at `opens_at`.
    Announce { opens_at: ServerTime },
    Play { opens_at: ServerTime, closes_at: ServerTime },
    /// The solution alone.
    Solution { ends_at: ServerTime },
    /// The first `shown` rows count; the next step comes at `next_at`.
    Scores { shown: usize, next_at: ServerTime },
    Final,
}

/// One player's result of the current set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Row {
    pub player: PlayerId,
    pub right: u8,
    pub points: u32,
}

pub struct TapSetGame {
    pub(crate) cfg: TapSetConfig,
    pub(crate) tasks: Vec<Task>,
    pub(crate) index: usize,
    pub(crate) stage: Stage,
    /// Who plays the current set, each with their own order of it: whoever is here while it is announced.
    pub(crate) sheets: BTreeMap<PlayerId, Sheet>,
    /// The current set's results from its solution on, fewest right first.
    pub(crate) rows: Vec<Row>,
    pub(crate) totals: BTreeMap<PlayerId, u32>,
    rng: StdRng,
}

impl TapSetGame {
    /// Plays up to `cfg.sets` of `tasks` in the order given.
    pub(crate) fn new(cfg: TapSetConfig, tasks: Vec<Task>, players: &[Player], now: ServerTime, rng: StdRng) -> Self {
        let tasks: Vec<Task> = tasks.into_iter().take(cfg.sets).collect();
        let mut game = Self {
            cfg,
            tasks,
            index: 0,
            stage: Stage::Final,
            sheets: BTreeMap::new(),
            rows: Vec::new(),
            totals: players.iter().map(|p| (p.id, 0)).collect(),
            rng,
        };
        if !game.tasks.is_empty() {
            game.announce(players, now);
        }
        game
    }

    /// The current set; in the final stage the last one played.
    pub(crate) fn task(&self) -> Option<&Task> {
        self.tasks.get(self.index)
    }

    fn announce(&mut self, players: &[Player], now: ServerTime) {
        self.sheets.clear();
        self.rows.clear();
        self.stage = Stage::Announce { opens_at: now + self.cfg.announce_ms };
        self.seat(players);
    }

    /// Deals the set to every player who is here and has none yet. Phones fall asleep during a
    /// reveal, so one that wakes while the set is still being announced plays it like the others.
    fn seat(&mut self, players: &[Player]) {
        let Self { tasks, index, rng, sheets, .. } = self;
        let Some(task) = tasks.get(*index) else { return };
        for p in players.iter().filter(|p| p.connected()) {
            sheets.entry(p.id).or_insert_with(|| deal(&task.body, rng));
        }
    }

    /// One tap of `player`; `step` is how many taps the phone knew of. Anything that does not
    /// fit (not open, not playing, a tap sent twice, a taken item) is dropped without a message.
    pub(crate) fn tap(&mut self, player: PlayerId, step: u8, pick: u8) -> Result<(), ActionError> {
        let (Stage::Play { .. }, Some(task)) = (self.stage, self.tasks.get(self.index)) else { return Err(ActionError::Ignored) };
        let Some(sheet) = self.sheets.get_mut(&player) else { return Err(ActionError::Ignored) };
        if !accepts(&task.body, sheet, step, pick) {
            return Err(ActionError::Ignored);
        }
        sheet.taps.push(pick);
        Ok(())
    }

    pub(crate) fn tick(&mut self, players: &mut [Player], now: ServerTime) {
        match self.stage {
            Stage::Announce { opens_at } => {
                self.seat(players);
                if now >= opens_at {
                    self.stage = Stage::Play { opens_at, closes_at: opens_at + self.cfg.play_ms };
                }
            }
            Stage::Play { closes_at, .. } => {
                // Only players of this set who are here hold it open; one whose phone dropped out
                // a moment ago still counts, so a blip does not end the set under them.
                let here = |p: &Player| p.connected() || p.left_at.is_some_and(|left| now - left < HOUSE_GRACE_MS);
                let waiting = players.iter().any(|p| here(p) && self.sheets.get(&p.id).is_some_and(|s| !s.done()));
                if now >= closes_at || !waiting {
                    self.solve(now);
                }
            }
            Stage::Solution { ends_at } if now >= ends_at => {
                self.stage = Stage::Scores { shown: 0, next_at: now + self.cfg.scores_hold_ms };
                self.show_row(players, now);
            }
            Stage::Scores { shown, next_at } if now >= next_at => {
                if shown < self.rows.len() {
                    self.show_row(players, now);
                } else if self.index + 1 < self.tasks.len() {
                    self.index += 1;
                    self.announce(players, now);
                } else {
                    self.stage = Stage::Final;
                }
            }
            _ => {}
        }
    }

    fn solve(&mut self, now: ServerTime) {
        let Some(task) = self.tasks.get(self.index) else { return };
        let row = |(&player, sheet): (&PlayerId, &Sheet)| {
            let right = right(&task.body, sheet);
            Row { player, right, points: points(&task.body, right) }
        };
        let mut rows: Vec<Row> = self.sheets.iter().map(row).collect();
        // Stable, so equal counts stay in seat order.
        rows.sort_by_key(|r| r.right);
        self.rows = rows;
        self.stage = Stage::Solution { ends_at: now + self.cfg.solution_ms };
    }

    /// The next row counts: its points reach the player's score only now, when the TV shows them.
    fn show_row(&mut self, players: &mut [Player], now: ServerTime) {
        let Stage::Scores { shown, .. } = self.stage else { return };
        let Some(row) = self.rows.get(shown) else { return };
        let total = self.totals.entry(row.player).or_default();
        *total += row.points;
        if let Some(p) = players.iter_mut().find(|p| p.id == row.player) {
            p.score = i32::try_from(*total).unwrap_or(i32::MAX);
        }
        let wait = if shown + 1 == self.rows.len() { self.cfg.scores_hold_ms } else { self.cfg.score_step_ms };
        self.stage = Stage::Scores { shown: shown + 1, next_at: now + wait };
    }
}

impl Game for TapSetGame {
    fn sim_answer(&self, _view: &ViewCtx, player: PlayerId) -> Option<crate::sim_answer::SimAnswer> {
        let (Stage::Play { .. }, Some(task)) = (self.stage, self.tasks.get(self.index)) else { return None };
        next_right(&task.body, self.sheets.get(&player)?).map(|(step, pick)| crate::sim_answer::SimAnswer::Tap { step, pick })
    }

    fn on_action(&mut self, _ctx: &mut GameCtx, player: PlayerId, action: &Action) -> Result<(), ActionError> {
        let Action::SetTap { step, pick } = *action else { return Err(ActionError::Ignored) };
        self.tap(player, step, pick)
    }

    fn on_tick(&mut self, ctx: &mut GameCtx) {
        self.tick(ctx.players, ctx.now);
    }

    fn phone_screen(&self, _view: &ViewCtx, player: PlayerId) -> PhoneScreen {
        PhoneScreen::TapSet { phone: self.phone(player) }
    }

    fn tv_scene(&self, _view: &ViewCtx) -> TvScene {
        TvScene::TapSet { scene: self.scene() }
    }

    fn ranking(&self, players: &[Player]) -> Option<Ranking> {
        (self.stage == Stage::Final).then(|| Ranking::by_score(players))
    }
}

#[cfg(test)]
#[path = "tap_set_tests.rs"]
pub(crate) mod tests;
