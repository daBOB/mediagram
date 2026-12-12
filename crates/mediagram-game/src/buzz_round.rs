//! A buzzer round of pictures, the rules of Eulenspiegel and Im Bilde: a picture on the TV, the first
//! buzz takes the floor and says the answer out loud, the solution reaches that phone a moment later and
//! its player judges themself. Wrong is out for this picture and the others may buzz.

use std::collections::BTreeSet;

pub use crate::buzz_round_config::BuzzRoundConfig;
use crate::early_lock::EarlyLock;
use crate::game::ActionError;
use crate::protocol::{PlayerId, Ranking, ServerTime};
use crate::room_seats::Player;

/// One picture as the round shows it.
#[derive(Debug, Clone)]
pub(crate) struct Picture {
    /// How the night's question history names it.
    /// Where the app serves it, `/fragen/<file>`.
    pub image: String,
    /// What the TV asks about it.
    pub ask: String,
    pub category: Option<String>,
    pub answer: String,
    /// Other answers that count.
    pub also: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Stage {
    Open { opens_at: ServerTime, closes_at: ServerTime },
    /// `player` buzzed at `since` and answers out loud.
    Floor { player: PlayerId, since: ServerTime },
    Solution { winner: Option<PlayerId>, ends_at: ServerTime },
    Final,
}

pub struct BuzzRoundGame {
    pub(crate) cfg: BuzzRoundConfig,
    /// The round's name.
    pub(crate) title: &'static str,
    pub(crate) pictures: Vec<Picture>,
    pub(crate) index: usize,
    pub(crate) stage: Stage,
    /// Who plays the current picture: whoever was here when it opened.
    pub(crate) playing: BTreeSet<PlayerId>,
    pub(crate) out: BTreeSet<PlayerId>,
    pub(crate) passed: BTreeSet<PlayerId>,
    pub(crate) early: EarlyLock,
}

/// The buzz key and "Passe" in the open picture; "Richtig" and "Falsch" on the answerer's phone.
const BUZZ: u8 = 0;
const PASS: u8 = 1;
const RIGHT: u8 = 0;
const WRONG: u8 = 1;

impl BuzzRoundGame {
    /// Shows up to `cfg.pictures` of `pictures` in the order given.
    pub(crate) fn new(cfg: BuzzRoundConfig, title: &'static str, pictures: Vec<Picture>, players: &[Player], now: ServerTime) -> Self {
        let pictures: Vec<Picture> = pictures.into_iter().take(cfg.pictures).collect();
        let mut game = Self {
            cfg,
            title,
            pictures,
            index: 0,
            stage: Stage::Final,
            playing: BTreeSet::new(),
            out: BTreeSet::new(),
            passed: BTreeSet::new(),
            early: EarlyLock::default(),
        };
        if !game.pictures.is_empty() {
            game.open(players, now);
        }
        game
    }

    pub(crate) fn picture(&self) -> Option<&Picture> {
        self.pictures.get(self.index)
    }

    fn open(&mut self, players: &[Player], now: ServerTime) {
        self.playing = players.iter().filter(|p| p.connected()).map(|p| p.id).collect();
        self.out.clear();
        self.passed.clear();
        // the buzzers open a beat after the picture shows: a finger drumming through the solution meets the early lock
        let opens_at = now + self.cfg.gap_ms;
        self.stage = Stage::Open { opens_at, closes_at: opens_at + self.cfg.idle_ms };
    }

    /// Whether `player` may still buzz on this picture.
    pub(crate) fn may_buzz(&self, player: PlayerId) -> bool {
        self.playing.contains(&player) && !self.out.contains(&player) && !self.passed.contains(&player)
    }

    fn nobody_left(&self, players: &[Player]) -> bool {
        !players.iter().any(|p| p.connected() && self.may_buzz(p.id))
    }

    fn solve(&mut self, winner: Option<PlayerId>, now: ServerTime) {
        self.stage = Stage::Solution { winner, ends_at: now + self.cfg.solution_ms };
    }

    /// One tap of `player`: buzz or pass while the picture is open, the verdict on the floor.
    pub(crate) fn tap(&mut self, players: &mut [Player], player: PlayerId, index: u8, now: ServerTime) -> Result<(), ActionError> {
        match self.stage {
            Stage::Open { opens_at, .. } if self.may_buzz(player) => match index {
                _ if !self.early.lets(player, now, opens_at, self.cfg.early_ms) => return Err(ActionError::Ignored),
                BUZZ => self.stage = Stage::Floor { player, since: now },
                PASS => {
                    self.passed.insert(player);
                    if self.nobody_left(players) {
                        self.solve(None, now);
                    }
                }
                _ => return Err(ActionError::Ignored),
            },
            // Nobody judges before the solution is on the phone: an early tap is the late half of the buzz.
            Stage::Floor { player: on, since } if on == player && now >= since + self.cfg.reveal_ms => match index {
                RIGHT => {
                    if let Some(p) = players.iter_mut().find(|p| p.id == player) {
                        p.score += self.cfg.points;
                    }
                    self.solve(Some(player), now);
                }
                WRONG => self.wrong(players, player, now),
                _ => return Err(ActionError::Ignored),
            },
            _ => return Err(ActionError::Ignored),
        }
        Ok(())
    }

    fn wrong(&mut self, players: &[Player], player: PlayerId, now: ServerTime) {
        self.out.insert(player);
        if self.nobody_left(players) {
            return self.solve(None, now);
        }
        let opens_at = now + self.cfg.gap_ms;
        self.stage = Stage::Open { opens_at, closes_at: opens_at + self.cfg.idle_ms };
    }

    pub(crate) fn tick(&mut self, players: &mut [Player], now: ServerTime) {
        match self.stage {
            Stage::Open { closes_at, .. } if now >= closes_at || self.nobody_left(players) => self.solve(None, now),
            Stage::Floor { player, since } if now >= since + self.cfg.reveal_ms + self.cfg.verdict_ms => {
                self.wrong(players, player, now);
            }
            Stage::Solution { ends_at, .. } if now >= ends_at => {
                if self.index + 1 < self.pictures.len() {
                    self.index += 1;
                    self.open(players, now);
                } else {
                    self.stage = Stage::Final;
                }
            }
            _ => {}
        }
    }

    pub(crate) fn final_ranking(&self, players: &[Player]) -> Option<Ranking> {
        (self.stage == Stage::Final).then(|| Ranking::by_score(players))
    }
}

#[cfg(test)]
#[path = "buzz_round_tests.rs"]
pub(crate) mod tests;
