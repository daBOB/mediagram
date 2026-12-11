//! What the TV shows of Gipfelsturm's hill.

use crate::kopfnuss_hill::{Hill, Moment};
use crate::kopfnuss_puzzle::{PuzzleRound, PuzzleStage};
use crate::protocol::{BuzzSeat, BuzzSeatState, HillClimb, HillClock, HillGuess, HillMoment, HillSolution, PlayerId, ServerTime};

impl Hill {
    pub(crate) fn scene(&self, now: ServerTime) -> HillMoment {
        let question = || self.estimate.as_ref().map_or_else(String::new, |e| e.text.clone());
        match self.moment {
            Moment::Window { closes_at, .. } => HillMoment::Window {
                closes_at,
                holders: self.sheets.keys().copied().collect(),
                done: self.sheets.iter().filter(|(_, s)| s.done()).map(|(&p, _)| p).collect(),
            },
            Moment::Thrown { ends_at } => HillMoment::Thrown { throws: self.throws.clone(), critical: self.critical.clone(), ends_at },
            // The show starts the game in the same tick; until then, and for the beat after it, the card that
            // names it stands.
            Moment::Game => HillMoment::Window { closes_at: now, holders: Vec::new(), done: Vec::new() },
            Moment::Back { ends_at } => HillMoment::Window { closes_at: ends_at, holders: Vec::new(), done: Vec::new() },
            Moment::Puzzle { index } => match &self.puzzle {
                Some(p) => self.puzzle_scene(p, index, now),
                None => self.moved(now),
            },
            Moment::Guess { a, b, closes_at, .. } => {
                HillMoment::Guess { a, b, question: question(), closes_at, sent: self.guesses.keys().copied().collect() }
            }
            Moment::GuessReveal { ends_at } => HillMoment::GuessReveal {
                question: question(),
                answer: self.estimate.as_ref().map_or_else(String::new, |e| e.answer.clone()),
                guesses: self
                    .first
                    .iter()
                    .chain(&self.second)
                    .filter(|player| !self.level.contains(player))
                    .map(|&player| HillGuess { player, value: self.guesses.get(&player).map(|g| g.0) })
                    .collect(),
                first: self.first.unwrap_or_default(),
                ends_at,
            },
            Moment::Moved { ends_at } => self.moved(ends_at),
            // The show moves on to the summit in the same tick, so this is only for completeness.
            Moment::Top => self.moved(now),
        }
    }

    fn moved(&self, ends_at: ServerTime) -> HillMoment {
        let climbs = self
            .first
            .iter()
            .chain(&self.second)
            .map(|&player| HillClimb { player, steps: self.gain(player), braked: self.brakes.get(&player).copied().unwrap_or(0) })
            .collect();
        HillMoment::Moved { climbs, ends_at }
    }

    fn puzzle_scene(&self, p: &PuzzleRound, index: u8, now: ServerTime) -> HillMoment {
        let stage = match p.stage {
            PuzzleStage::Floor { stage, .. } => stage,
            _ => p.stage_at(now),
        };
        // What is left of the stage showing: running down, or standing while someone answers.
        let left = f64::from(stage + 1) * self.cfg.hint_ms - p.elapsed(now);
        let clock = match p.stage {
            PuzzleStage::Open { .. } => HillClock::Running { ends_at: now + left },
            _ => HillClock::Stopped { left_ms: left.max(0.0) },
        };
        let winner = p.winner();
        let seat = |player: PlayerId| match p.stage {
            PuzzleStage::Floor { player: on, .. } if on == player => BuzzSeatState::Answering,
            _ if winner.is_some_and(|(w, _)| w == player) => BuzzSeatState::Right,
            _ if p.out.contains(&player) => BuzzSeatState::Out,
            _ => BuzzSeatState::Waiting,
        };
        let over = matches!(p.stage, PuzzleStage::Solution { .. } | PuzzleStage::Done);
        HillMoment::Puzzle {
            index: index + 1,
            of: self.puzzles.len() as u8,
            category: p.puzzle.category.clone(),
            shown: p.shown(now).to_vec(),
            stage,
            clock,
            seats: p.playing.iter().map(|&player| BuzzSeat { player, state: seat(player) }).collect(),
            solution: over.then(|| HillSolution {
                answers: p.puzzle.answers.clone(),
                rule: p.puzzle.rule.clone(),
                winner: winner.map(|(w, _)| w),
                points: winner.map_or(0, |(_, points)| points),
            }),
        }
    }
}
