//! How the hill moves from one moment to the next.

use crate::kopfnuss_hill::{Hill, Moment};
use crate::kopfnuss_hill_material::draw_estimate;
use crate::kopfnuss_hill_rules::{Placing, climb, closer, land_throws, place};
use crate::kopfnuss_puzzle::PuzzleRound;
use crate::protocol::{HillThrow, PlayerId, ServerTime};
use crate::room_seats::Player;

impl Hill {
    pub(crate) fn tick(&mut self, players: &[Player], now: ServerTime) {
        match self.moment {
            Moment::Window { closes_at, at_least } => {
                let here = self.here(players);
                let all_done = self.sheets.iter().all(|(p, s)| s.done() || !here.contains(p));
                if now >= closes_at || (all_done && now >= at_least) {
                    self.close_window(players, now);
                }
            }
            Moment::Thrown { ends_at } if now >= ends_at => self.start_quiz(players, now),
            Moment::Puzzle { index } => {
                let Some(puzzle) = self.puzzle.as_mut() else { return };
                puzzle.tick(players, now);
                if !puzzle.done() {
                    return;
                }
                if let Some((player, points)) = puzzle.winner() {
                    match self.scored.iter_mut().find(|(p, _)| *p == player) {
                        Some((_, total)) => *total += u32::from(points),
                        None => self.scored.push((player, u32::from(points))),
                    }
                }
                self.start_puzzle(index + 1, players, now);
            }
            Moment::Guess { a, b, closes_at, .. } if now >= closes_at || [a, b].iter().all(|p| self.guesses.contains_key(p)) => {
                let answer = self.estimate.as_ref().map_or(0, |e| e.hundredths);
                let (first, second) = closer(answer, (a, self.guesses.get(&a).copied()), (b, self.guesses.get(&b).copied()));
                (self.first, self.second) = (Some(first), [second].into_iter().chain(self.level.iter().copied()).collect());
                self.moment = Moment::GuessReveal { ends_at: now + self.cfg.guess_reveal_ms };
            }
            Moment::GuessReveal { ends_at } if now >= ends_at => self.move_up(now),
            Moment::Back { ends_at } if now >= ends_at => self.place(now),
            Moment::Moved { ends_at } if now >= ends_at => match self.winner {
                Some(_) => self.moment = Moment::Top,
                None => self.open_round(players, now),
            },
            _ => {}
        }
    }

    /// Each finished throw spends a charge and lands; the TV shows them, or the first puzzle opens.
    fn close_window(&mut self, players: &[Player], now: ServerTime) {
        let here = self.here(players);
        let sheets = std::mem::take(&mut self.sheets);
        self.throws = sheets.iter().filter_map(|(&from, s)| Some(HillThrow { from, to: s.target?, play: s.play? })).collect();
        for t in &self.throws {
            self.bag.entry(t.from).and_modify(|n| *n = n.saturating_sub(1));
        }
        (self.brakes, self.critical) = land_throws(&mut self.steps, &here, &self.throws);
        if self.throws.is_empty() {
            // A moment later, so a throw tapped as the window closed cannot buzz a puzzle nobody saw.
            self.start_quiz(players, now + self.cfg.gap_ms);
        } else {
            self.moment = Moment::Thrown { ends_at: now + self.cfg.news_ms };
        }
    }

    /// The round's quiz: its first puzzle here, or the show's turn to play the game drawn.
    fn start_quiz(&mut self, players: &[Player], now: ServerTime) {
        match self.quiz.is_puzzle() {
            true => self.start_puzzle(0, players, now),
            false => self.moment = Moment::Game,
        }
    }

    /// The show has played the round's game: `scored` are its players with points, in the game's order. Who
    /// has no step yet joined during the round and places from the next one on.
    pub(crate) fn game_done(&mut self, scored: Vec<(PlayerId, u32)>, now: ServerTime) {
        self.scored = scored.into_iter().filter(|(player, _)| self.steps.contains_key(player)).collect();
        self.moment = Moment::Back { ends_at: now + self.cfg.back_ms };
    }

    /// Puzzle `index`, or the places once the round's puzzles are through.
    fn start_puzzle(&mut self, index: u8, players: &[Player], now: ServerTime) {
        let Some(puzzle) = self.puzzles.get(usize::from(index)).cloned() else { return self.place(now) };
        self.puzzle = Some(PuzzleRound::new(&self.cfg, puzzle, players, now));
        self.moment = Moment::Puzzle { index };
    }

    fn place(&mut self, now: ServerTime) {
        self.puzzle = None;
        match place(&self.scored) {
            Placing::Settled { first, second } => {
                (self.first, self.second) = (first, second);
                self.move_up(now);
            }
            Placing::Guess(a, b) => {
                // in a game where many score alike, more than two can be level at the top: the first two in
                // the game's order guess, and the others climb with whoever comes second
                let top = self.scored.iter().map(|&(_, points)| points).max();
                self.level = self.scored.iter().filter(|&&(p, points)| Some(points) == top && p != a && p != b).map(|&(p, _)| p).collect();
                self.open_guess(a, b, now)
            }
        }
    }

    fn open_guess(&mut self, a: PlayerId, b: PlayerId, now: ServerTime) {
        self.estimate = draw_estimate(&mut self.rng, &mut self.night.history());
        if self.estimate.is_none() {
            // No estimate to ask: the earlier scorer goes first.
            (self.first, self.second) = (Some(a), [b].into_iter().chain(self.level.iter().copied()).collect());
            return self.move_up(now);
        }
        self.moment = Moment::Guess { a, b, opens_at: now, closes_at: now + self.cfg.guess_ms };
    }

    fn move_up(&mut self, now: ServerTime) {
        self.winner = climb(&mut self.steps, self.first, &self.second, &self.brakes, self.cfg.steps);
        self.moment = Moment::Moved { ends_at: now + self.cfg.moved_ms };
    }
}
