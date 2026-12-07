//! The stages of a Kopfnuss show, and the bumper films that announce its parts.

use crate::kopfnuss::KopfnussGame;
use crate::protocol::ServerTime;
use crate::room_seats::Player;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Stage {
    /// The TV plays the film that names the part coming next; the phones wait.
    Bumper { film: Bumper, ends_at: ServerTime },
    Pick { closes_at: ServerTime },
    Resolve { ends_at: ServerTime },
    Question,
    Climb,
    /// The winner on top, before the ceremony.
    Summit { ends_at: ServerTime },
    Final,
}

/// A part of the show that has a film of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Bumper {
    Questions,
    Climb,
}

impl Bumper {
    /// The film's file name on the TV, without its ending.
    pub(crate) fn film(self) -> &'static str {
        match self {
            Self::Questions => "questions",
            Self::Climb => "climb",
        }
    }

    /// The name the film shows and calls out; the TV and the phones show it too.
    pub(crate) fn title(self) -> &'static str {
        match self {
            Self::Questions => "Fragerunde",
            Self::Climb => "Gipfelsturm",
        }
    }
}

impl KopfnussGame {
    /// Goes to the part `film` announces, through its bumper when bumpers are on.
    pub(crate) fn announce(&mut self, film: Bumper, players: &[Player], now: ServerTime) {
        if self.cfg.bumper_ms > 0.0 {
            // Left by this clock alone: a TV that plays nothing holds nobody up.
            self.stage = Stage::Bumper { film, ends_at: now + self.cfg.bumper_ms };
        } else {
            self.enter(film, players, now);
        }
    }

    /// What follows the bumper of `film`.
    pub(crate) fn enter(&mut self, film: Bumper, players: &[Player], now: ServerTime) {
        match film {
            Bumper::Questions => self.open_pick(players, now),
            Bumper::Climb => self.enter_climb(players, now),
        }
    }
}

#[cfg(test)]
#[path = "kopfnuss_bumper_tests.rs"]
mod tests;
