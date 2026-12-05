//! Lebensweg's board as data: the life path up the Lebensberg from Start to
//! Ruhestand, field by field as on the 2021 edition's board (the user's own,
//! `research/spiel-des-lebens-2021-board-from-photo.md`), with a fork after
//! every STOP that rejoins further on. `more` stretches every stretch by one
//! factor for a longer game (`stretch.rs` picks which fields come twice).
//! Names of stretches and STOPs are ours (the look prototype's).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::layout::{Part, PARTS};
use super::stretch::Stretcher;

/// The factor the user's board uses: more fields for a longer game (2026-11-12).
pub const MORE: f64 = 1.3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, rename = "LebenswegFieldKind")]
pub enum Kind {
    /// The top Aktion card is turned over.
    Action,
    /// Zahltag: the salary when passing, the bonus salary when landing.
    Payday,
    /// A peg joins the car: a friend, a pet, a baby, twins (two).
    Friend,
    Pet,
    Baby,
    Twins,
    /// Buy a house, sell one, or neither.
    House,
    /// The top career card, or keep the old one.
    Career,
    /// Geldanlage: invest in a spinner number, or move it up a level.
    Invest,
    /// Every car stops here, whatever it spun.
    Stop,
}

/// What a STOP does; the decision STOPs lead into a fork whose branch 0 is Ja.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stop {
    /// Where every car starts; the first move picks Hochschule (branch 0) or Beruf.
    Start,
    /// The Hochschule's exam: spin to pass.
    Exam,
    Wedding,
    Family,
    /// The spin's colour picks the way: black branch 0, red branch 1.
    Midlife,
    RetireEarly,
    /// The finish: one house for everyone.
    Retire,
}

/// The forks in board order; `Field::fork` and `Seat::ways` index them.
pub const FORKS: [Stop; 5] = [Stop::Start, Stop::Wedding, Stop::Family, Stop::Midlife, Stop::RetireEarly];

pub const STAGES: [&str; 6] = ["Jugend", "Beruf & Heim", "Familie", "Lebensmitte", "Goldene Jahre", "Ruhestand"];

pub fn kind_of(c: char) -> Kind {
    match c {
        'a' => Kind::Action,
        'z' => Kind::Payday,
        'f' => Kind::Friend,
        'p' => Kind::Pet,
        'y' => Kind::Baby,
        't' => Kind::Twins,
        'h' => Kind::House,
        'b' => Kind::Career,
        'g' => Kind::Invest,
        _ => panic!("no field kind '{c}'"),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    pub kind: Kind,
    /// What the field does when it is a STOP.
    pub stop: Option<Stop>,
    pub stage: u8,
    /// The stretch, branch or STOP the field belongs to.
    pub name: &'static str,
    /// On a fork's branch: which fork (`FORKS`) and which branch.
    pub fork: Option<usize>,
    pub branch: Option<u8>,
    /// The age at this field, where the board fixes one (STOPs, ends of stretches).
    pub age: Option<u8>,
    /// Where a car goes next: two fields after a fork's STOP, none at Ruhestand.
    pub next: Vec<usize>,
}

#[derive(Debug, Clone)]
pub struct Board {
    pub fields: Vec<Field>,
}

impl Board {
    /// The original board stretched by `more` (1.0 = the original's 117 fields).
    pub fn new(more: f64) -> Self {
        let seqs: Vec<&str> = PARTS.iter().flat_map(|p| match p {
            Part::Run { seq, .. } => vec![*seq],
            Part::Fork { branches, .. } => branches.iter().map(|b| b.seq).collect(),
            Part::Stop { .. } => vec![],
        }).collect();
        let mut st = Stretcher::new(more, &seqs);
        let (mut fields, mut tails, mut forks) = (Vec::new(), Vec::new(), 0);
        let plain = |kind, name, stage| Field { kind, stop: None, stage, name, fork: None, branch: None, age: None, next: vec![] };
        let stop = |name, stop, stage| Field { stop: Some(stop), ..plain(Kind::Stop, name, stage) };
        for part in PARTS {
            match part {
                Part::Stop { name, stop: s, stage, age } => {
                    let id = push(&mut fields, &tails, stop(*name, *s, *stage));
                    fields[id].age = Some(*age);
                    tails = vec![id];
                }
                Part::Run { name, stage, seq, age_end } => {
                    for kind in st.stretch(&[seq]).remove(0) {
                        tails = vec![push(&mut fields, &tails, plain(kind, *name, *stage))];
                    }
                    fields[tails[0]].age = *age_end;
                }
                Part::Fork { stage, branches } => {
                    let from = std::mem::take(&mut tails);
                    let kinds = st.stretch(&[branches[0].seq, branches[1].seq]);
                    for (b, (branch, kinds)) in branches.iter().zip(kinds).enumerate() {
                        let mut prev = from.clone();
                        let at = |f: Field| Field { fork: Some(forks), branch: Some(b as u8), ..f };
                        for kind in kinds {
                            prev = vec![push(&mut fields, &prev, at(plain(kind, branch.name, *stage)))];
                        }
                        if let Some((name, s)) = branch.last {
                            prev = vec![push(&mut fields, &prev, at(stop(name, s, *stage)))];
                        }
                        tails.push(prev[0]);
                    }
                    forks += 1;
                }
            }
        }
        Self { fields }
    }

    pub fn start(&self) -> usize {
        0
    }

    /// Ruhestand: where every car ends.
    pub fn is_end(&self, field: usize) -> bool {
        self.fields[field].next.is_empty()
    }
}

/// Appends `field` behind every field in `from` and returns its id.
fn push(fields: &mut Vec<Field>, from: &[usize], field: Field) -> usize {
    let id = fields.len();
    for &t in from {
        fields[t].next.push(id);
    }
    fields.push(field);
    id
}
