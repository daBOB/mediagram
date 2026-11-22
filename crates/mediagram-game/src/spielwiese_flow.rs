//! Spielwiese's stage transitions and points.

use rand::Rng;

use crate::game::{ActionError, GameCtx};
use crate::protocol::{Minigame, PlayerId, ServerTime, SpielwieseStage};
use crate::spielwiese::SpielwieseGame;

pub(crate) const INTRO_MS: f64 = 5_000.0;
const CALIBRATE_MS: f64 = 20_000.0;
const COUNTDOWN_MS: f64 = 3_000.0;
/// How long the TV gets to report after the minigame's end before the round counts as lost.
const RESULT_WAIT_MS: f64 = 5_000.0;
const RESULT_MS: f64 = 8_000.0;
pub(crate) const ORDER: [Minigame; 4] =
    [Minigame::Wiesenlauf, Minigame::Kraehenschreck, Minigame::Hufeisen, Minigame::Seifenkiste];

/// Competition ranking: a shared place pushes the next one down by the group's size.
fn points(place: usize) -> u32 {
    match place {
        1 => 3,
        2 => 2,
        3 => 1,
        _ => 0,
    }
}

impl SpielwieseGame {
    pub(crate) fn advance(&mut self, ctx: &mut GameCtx) {
        let now = ctx.now;
        match self.stage.clone() {
            SpielwieseStage::Intro { until } if now >= until => self.start_round(0, now),
            SpielwieseStage::Calibrate { round, until, ready } => {
                let all = ctx.players.iter().filter(|p| self.seats.contains(&p.id) && p.connected()).all(|p| ready.contains(&p.id));
                if all || now >= until {
                    self.play(round, now);
                }
            }
            SpielwieseStage::Play { round, ends_at, .. } if now >= ends_at + RESULT_WAIT_MS => {
                self.show_result(ctx, round, &[]);
            }
            SpielwieseStage::Result { round, until, .. } if now >= until => {
                if (round as usize) + 1 < ORDER.len() {
                    self.start_round(round + 1, now);
                } else {
                    self.stage = SpielwieseStage::Final;
                }
            }
            _ => {}
        }
    }

    fn start_round(&mut self, round: u32, now: ServerTime) {
        if ORDER[round as usize] == Minigame::Kraehenschreck {
            self.stage = SpielwieseStage::Calibrate { round, until: now + CALIBRATE_MS, ready: Vec::new() };
        } else {
            self.play(round, now);
        }
    }

    fn play(&mut self, round: u32, now: ServerTime) {
        let minigame = ORDER[round as usize];
        let starts_at = now + COUNTDOWN_MS;
        let seed = self.rng.random();
        self.stage = SpielwieseStage::Play { round, minigame, seed, starts_at, ends_at: starts_at + minigame.length_ms() };
    }

    pub(crate) fn pad_ready(&mut self, player: PlayerId) -> Result<(), ActionError> {
        match &mut self.stage {
            SpielwieseStage::Calibrate { ready, .. } if self.seats.contains(&player) => {
                if !ready.contains(&player) {
                    ready.push(player);
                }
                Ok(())
            }
            _ => Err(ActionError::Ignored),
        }
    }

    pub(crate) fn result(&mut self, ctx: &mut GameCtx, round: u32, order: &[Vec<PlayerId>]) -> Result<(), ActionError> {
        match self.stage {
            SpielwieseStage::Play { round: current, ends_at, .. } if current == round && ctx.now >= ends_at => {
                self.show_result(ctx, round, order);
                Ok(())
            }
            _ => Err(ActionError::Ignored),
        }
    }

    fn show_result(&mut self, ctx: &mut GameCtx, round: u32, order: &[Vec<PlayerId>]) {
        // Each seated player counts once, so a repeated or unknown id can neither score twice nor push others down.
        let mut seen = Vec::new();
        let order: Vec<Vec<PlayerId>> = order
            .iter()
            .map(|group| {
                let mut fresh = Vec::new();
                for &id in group {
                    if self.seats.contains(&id) && !seen.contains(&id) {
                        seen.push(id);
                        fresh.push(id);
                    }
                }
                fresh
            })
            .filter(|group| !group.is_empty())
            .collect();
        let mut gained = Vec::new();
        let mut better = 0;
        for group in &order {
            gained.extend(group.iter().map(|&id| (id, points(better + 1))));
            better += group.len();
        }
        for &(id, pts) in &gained {
            if let Some(p) = ctx.players.iter_mut().find(|p| p.id == id) {
                p.score += pts as i32;
            }
        }
        self.stage = SpielwieseStage::Result {
            round,
            minigame: ORDER[round as usize],
            order,
            gained,
            until: ctx.now + RESULT_MS,
        };
    }
}
