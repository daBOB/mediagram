//! Where the show stands.

use crate::protocol::ServerTime;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Stage {
    /// The show's opening: the intro film until `walk_from`, then the players walk in one after another
    /// (`KopfnussGame::entrants`), until `ends_at`.
    Intro { walk_from: ServerTime, ends_at: ServerTime },
    /// Practice item `index` of the round that teaches the power plays before question 1.
    Practice { index: u8, ends_at: ServerTime },
    /// The TV plays the film that names step `step`; the phones wait.
    Bumper { step: usize, ends_at: ServerTime },
    /// After a step's film: its name and how it goes, on the TV and every phone, while the host says his word on
    /// it. Over once everyone has tapped "Verstanden", but not before `at_least`; at `ends_at` in any case.
    /// `practice`: the power plays are announced, and the practice round follows instead of a step.
    Announce { at_least: ServerTime, ends_at: ServerTime, practice: bool },
    Pick { closes_at: ServerTime },
    Resolve { ends_at: ServerTime },
    Question,
    /// A guest game runs: the phones and the TV are its own.
    Guest,
    /// What the last guest round paid, and the totals.
    Standings { ends_at: ServerTime },
    /// The step cannot be played tonight; the TV says why.
    Skipped { ends_at: ServerTime },
    /// The Hot Seat: one player after another answers alone while the others bet on them.
    HotSeat,
    /// Gipfelsturm: the hill, round by round.
    Hill,
    /// The winner on top, before the ceremony.
    Summit { ends_at: ServerTime },
    Final,
}

#[cfg(test)]
#[path = "kopfnuss_bumper_tests.rs"]
mod tests;
