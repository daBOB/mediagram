//! A Gipfelsturm puzzle on the buzzer: the first buzz takes the floor and says the answer out loud, the
//! solution reaches that phone a moment later and its player judges themself. Wrong is out for this
//! puzzle. The clock stops while someone answers; a right answer pays by the hint showing at the buzz.

use std::collections::BTreeSet;

use crate::game::ActionError;
use crate::kopfnuss_hill_config::HillConfig;
use crate::kopfnuss_hill_material::Puzzle;
use crate::protocol::{HillQuiz, PlayerId, ServerTime};
use crate::room_seats::Player;

/// Hints of a Folge, stages of a Vokale; a right answer pays 3, 2 or 1 by the one showing.
pub(crate) const STAGES: u8 = 3;

/// The buzz key while the puzzle is open; "Richtig" and "Falsch" on the answerer's phone.
const BUZZ: u8 = 0;
const RIGHT: u8 = 0;
const WRONG: u8 = 1;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum PuzzleStage {
    /// The clock runs from `since`, on top of what it used before.
    Open { since: ServerTime },
    /// `player` buzzed at `since` while stage `stage` showed, and answers out loud.
    Floor { player: PlayerId, since: ServerTime, stage: u8 },
    Solution { winner: Option<(PlayerId, u8)>, ends_at: ServerTime },
    Done,
}

pub(crate) struct PuzzleRound {
    cfg: HillConfig,
    pub puzzle: Puzzle,
    pub stage: PuzzleStage,
    /// Who plays this puzzle: whoever was here when it opened.
    pub playing: BTreeSet<PlayerId>,
    pub out: BTreeSet<PlayerId>,
    /// Clock time spent before the current run.
    used: ServerTime,
    result: Option<(PlayerId, u8)>,
    early: crate::early_lock::EarlyLock,
}

impl PuzzleRound {
    pub(crate) fn new(cfg: &HillConfig, puzzle: Puzzle, players: &[Player], now: ServerTime) -> Self {
        Self {
            cfg: cfg.clone(),
            puzzle,
            stage: PuzzleStage::Open { since: now },
            playing: players.iter().filter(|p| p.connected()).map(|p| p.id).collect(),
            out: BTreeSet::new(),
            used: 0.0,
            result: None,
            early: Default::default(),
        }
    }

    fn total_ms(&self) -> ServerTime {
        f64::from(STAGES) * self.cfg.hint_ms
    }

    /// Clock time used so far; it stands still on the floor and in the gap after a wrong answer.
    pub(crate) fn elapsed(&self, now: ServerTime) -> ServerTime {
        match self.stage {
            PuzzleStage::Open { since } => (self.used + (now - since).max(0.0)).min(self.total_ms()),
            _ => self.used,
        }
    }

    /// The hint or stage showing at `now`, from 0.
    pub(crate) fn stage_at(&self, now: ServerTime) -> u8 {
        ((self.elapsed(now) / self.cfg.hint_ms) as u8).min(STAGES - 1)
    }

    /// What the TV shows: a Folge one more hint per stage, a Verbindung two of its four things and one more per
    /// stage, a Vokale all four at once.
    pub(crate) fn shown(&self, now: ServerTime) -> &[String] {
        let first = if self.puzzle.quiz == HillQuiz::Verbindung { 2 } else { 1 };
        let count = match (self.puzzle.quiz, self.stage) {
            (HillQuiz::Vokale, _) | (_, PuzzleStage::Solution { .. } | PuzzleStage::Done) => self.puzzle.shown.len(),
            (_, PuzzleStage::Floor { stage, .. }) => usize::from(stage) + first,
            (_, PuzzleStage::Open { .. }) => usize::from(self.stage_at(now)) + first,
        };
        &self.puzzle.shown[..count.min(self.puzzle.shown.len())]
    }

    pub(crate) fn may_buzz(&self, player: PlayerId) -> bool {
        self.playing.contains(&player) && !self.out.contains(&player)
    }

    /// One tap of `player`: the buzz while the puzzle is open, the verdict on the floor.
    pub(crate) fn tap(&mut self, player: PlayerId, index: u8, now: ServerTime) -> Result<(), ActionError> {
        match self.stage {
            PuzzleStage::Open { since }
                if index == BUZZ
                    && self.may_buzz(player)
                    && self.elapsed(now) < self.total_ms()
                    && self.early.lets(player, now, since, self.cfg.early_ms) =>
            {
                let stage = self.stage_at(now);
                self.used = self.elapsed(now);
                self.stage = PuzzleStage::Floor { player, since: now, stage };
            }
            // Nobody judges before the solution is on the phone: an early tap is the late half of the buzz.
            PuzzleStage::Floor { player: on, since, stage } if on == player && now >= since + self.cfg.reveal_ms - self.cfg.early_ms => {
                match index {
                    RIGHT => self.solve(Some((player, STAGES - stage)), now),
                    WRONG => self.wrong(player, now),
                    _ => return Err(ActionError::Ignored),
                }
            }
            _ => return Err(ActionError::Ignored),
        }
        Ok(())
    }

    fn wrong(&mut self, player: PlayerId, now: ServerTime) {
        self.out.insert(player);
        self.stage = PuzzleStage::Open { since: now + self.cfg.gap_ms };
    }

    fn solve(&mut self, winner: Option<(PlayerId, u8)>, now: ServerTime) {
        self.result = winner;
        self.stage = PuzzleStage::Solution { winner, ends_at: now + self.cfg.solution_ms };
    }

    pub(crate) fn tick(&mut self, players: &[Player], now: ServerTime) {
        match self.stage {
            PuzzleStage::Open { .. } => {
                let nobody_left = !players.iter().any(|p| p.connected() && self.may_buzz(p.id));
                if self.elapsed(now) >= self.total_ms() || nobody_left {
                    self.used = self.elapsed(now);
                    self.solve(None, now);
                }
            }
            PuzzleStage::Floor { player, since, .. } if now >= since + self.cfg.reveal_ms + self.cfg.verdict_ms => {
                self.wrong(player, now);
            }
            PuzzleStage::Solution { ends_at, .. } if now >= ends_at => self.stage = PuzzleStage::Done,
            _ => {}
        }
    }

    /// Who solved it, and for how many points.
    pub(crate) fn winner(&self) -> Option<(PlayerId, u8)> {
        self.result
    }

    pub(crate) fn done(&self) -> bool {
        self.stage == PuzzleStage::Done
    }
}

#[cfg(test)]
#[path = "kopfnuss_puzzle_tests.rs"]
mod tests;
