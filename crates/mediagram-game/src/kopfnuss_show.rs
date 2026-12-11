//! The show Kopfnuss plays, in the user's order (2026-11-24, with the changes of 2026-12-09): question
//! rounds with a vote before every question, the other games as guest rounds, Gipfelsturm at the end.

use crate::protocol::GameKind;

/// What a guest round adds to the show's totals.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Pays {
    /// A prize by the round's places.
    Prize,
    /// The round's own points, as they are.
    Own,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StepKind {
    /// `count` questions, a vote before each; insider questions only, or none at all.
    Questions { count: u8, insider: bool },
    Guest { game: GameKind, pays: Pays },
    HotSeat,
    Climb,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct ShowStep {
    /// The name the TV and the phones show.
    pub title: &'static str,
    /// The bumper film's file name; a TV without it shows the title instead.
    pub film: &'static str,
    pub kind: StepKind,
}

const fn guest(title: &'static str, film: &'static str, game: GameKind, pays: Pays) -> ShowStep {
    ShowStep { title, film, kind: StepKind::Guest { game, pays } }
}

const QUAL_DER_WAHL: ShowStep =
    ShowStep { title: "Qual der Wahl", film: "questions", kind: StepKind::Questions { count: 3, insider: false } };

pub(crate) const SHOW: [ShowStep; 15] = [
    QUAL_DER_WAHL,
    guest("Kritzelei", "kritzelei", GameKind::Kritzelei, Pays::Prize),
    guest("Gleich und Gleich", "gleich-und-gleich", GameKind::GleichUndGleich, Pays::Own),
    QUAL_DER_WAHL,
    guest("Der Reihe nach", "der-reihe-nach", GameKind::DerReiheNach, Pays::Own),
    ShowStep { title: "Stammpublikum", film: "stammpublikum", kind: StepKind::Questions { count: 2, insider: true } },
    guest("Spruchreif", "spruchreif", GameKind::Spruchreif, Pays::Prize),
    guest("Poster-Raten", "poster-raten", GameKind::Poster, Pays::Prize),
    guest("Grenzfall", "grenzfall", GameKind::Grenzfall, Pays::Prize),
    guest("Letztes Wort", "letztes-wort", GameKind::LetztesWort, Pays::Prize),
    ShowStep { title: "Hot Seat", film: "hot-seat", kind: StepKind::HotSeat },
    guest("Preisfrage", "preisfrage", GameKind::Preisfrage, Pays::Prize),
    guest("Eulenspiegel", "eulenspiegel", GameKind::Eulenspiegel, Pays::Own),
    guest("Im Bilde", "im-bilde", GameKind::ImBilde, Pays::Own),
    ShowStep { title: "Gipfelsturm", film: "climb", kind: StepKind::Climb },
];

/// The show's numbered questions: the votes' questions, with Gleich und Gleich and Der Reihe nach as
/// question 4 and 8.
pub(crate) const QUESTIONS: u8 = 10;

/// How many numbers `step` takes.
fn numbered(step: &ShowStep) -> u8 {
    match step.kind {
        StepKind::Questions { count, .. } => count,
        StepKind::Guest { game: GameKind::GleichUndGleich | GameKind::DerReiheNach, .. } => 1,
        _ => 0,
    }
}

/// The show's question number of the `asked`-th question (0-based) of step `step`, if it is one.
pub(crate) fn question_number(step: usize, asked: u8) -> Option<u8> {
    let before: u8 = SHOW.iter().take(step).map(numbered).sum();
    (asked < SHOW.get(step).map_or(0, numbered)).then_some(before + asked + 1)
}

#[cfg(test)]
#[path = "kopfnuss_show_tests.rs"]
mod tests;
