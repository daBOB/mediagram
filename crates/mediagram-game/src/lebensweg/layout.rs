//! The 2021 board as its makers laid it out: the stretches, STOPs and forks in
//! order (the user's own board, `research/spiel-des-lebens-2021-board-from-photo.md`).
//! `board.rs` builds the field graph from it.

use super::board::Stop;

/// One stretch of the original board. `seq` is its fields in order: a Aktion,
/// z Zahltag, f Freund, p Haustier, y Baby, t Zwillinge, h Haus, b Beruf, g Geldanlage.
pub(super) enum Part {
    Stop { name: &'static str, stop: Stop, stage: u8, age: u8 },
    Run { name: &'static str, stage: u8, seq: &'static str, age_end: Option<u8> },
    /// Two branches after the STOP before it; both lead into the next part.
    Fork { stage: u8, branches: [Branch; 2] },
}

pub(super) struct Branch {
    pub(super) name: &'static str,
    pub(super) seq: &'static str,
    /// A STOP at the branch's end that only this branch passes.
    pub(super) last: Option<(&'static str, Stop)>,
}

pub(super) const PARTS: &[Part] = &[
    Part::Stop { name: "Start", stop: Stop::Start, stage: 0, age: 18 },
    Part::Fork { stage: 0, branches: [
        Branch { name: "Studium", seq: "afafafa", last: Some(("Prüfung", Stop::Exam)) },
        Branch { name: "Ausbildung", seq: "zagafabaz", last: None },
    ] },
    Part::Run { name: "Beruf", stage: 1, seq: "ahazafa", age_end: None },
    Part::Stop { name: "Hochzeit?", stop: Stop::Wedding, stage: 1, age: 27 },
    Part::Fork { stage: 1, branches: [
        Branch { name: "Hochzeit", seq: "aaazahag", last: None },
        Branch { name: "Ledig", seq: "bazag", last: None },
    ] },
    Part::Run { name: "Eigenes Heim", stage: 1, seq: "aha", age_end: None },
    Part::Stop { name: "Nachwuchs?", stop: Stop::Family, stage: 2, age: 31 },
    Part::Fork { stage: 2, branches: [
        Branch { name: "Familie", seq: "ayazahatapaaya", last: None },
        Branch { name: "Zu zweit", seq: "abazagpa", last: None },
    ] },
    Part::Run { name: "Familienjahre", stage: 2, seq: "zahazafabag", age_end: Some(44) },
    Part::Stop { name: "Lebensmitte", stop: Stop::Midlife, stage: 3, age: 45 },
    Part::Fork { stage: 3, branches: [
        Branch { name: "Freie Fahrt", seq: "azafa", last: None },
        Branch { name: "Krise", seq: "gabahazapaga", last: None },
    ] },
    Part::Run { name: "Goldene Jahre", stage: 4, seq: "zagahab", age_end: Some(57) },
    Part::Run { name: "Ruhestand naht", stage: 5, seq: "gzafaa", age_end: None },
    Part::Stop { name: "Vorruhestand?", stop: Stop::RetireEarly, stage: 5, age: 62 },
    Part::Fork { stage: 5, branches: [
        Branch { name: "Vorruhestand", seq: "za", last: None },
        Branch { name: "Weiterarbeiten", seq: "abgpazahapaza", last: None },
    ] },
    Part::Stop { name: "Ruhestand", stop: Stop::Retire, stage: 5, age: 67 },
];
