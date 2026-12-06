//! How a car moves after a spin: field by field along the graph, counting the
//! Zahltage it enters, halting early at a STOP, at a fork with no way chosen
//! yet (Start: the player picks, then the walk goes on with the steps left) or
//! at Ruhestand.

use super::board::{Board, Kind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Halt {
    /// Every step taken; the car stands on `Walk::to`.
    Landed,
    /// A STOP field ends the move, whatever was spun.
    Stop,
    /// The car stands where the path splits with `left` steps still to go.
    Fork { left: u8 },
    /// Ruhestand: the car is out of the race.
    Home,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Walk {
    /// Every field entered, the last is where the car stands.
    pub path: Vec<usize>,
    pub to: usize,
    /// Zahltage entered, the one landed on included.
    pub paydays: u32,
    pub halt: Halt,
}

impl Walk {
    /// Landing on a Zahltag pays the bonus salary instead of the salary.
    pub fn landed_on_payday(&self, board: &Board) -> bool {
        self.halt == Halt::Landed && !self.path.is_empty() && board.fields[self.to].kind == Kind::Payday
    }
}

/// Walks `steps` fields from `from`. At a fork the walk halts unless `branch`
/// says which way (it is used for the first fork only).
pub fn walk(board: &Board, from: usize, steps: u8, mut branch: Option<usize>) -> Walk {
    let (mut at, mut path, mut paydays) = (from, Vec::new(), 0);
    for taken in 0..steps {
        let next = &board.fields[at].next;
        at = match (next.len(), branch.take()) {
            (0, _) => break,
            (1, _) => next[0],
            (_, Some(b)) => next[b.min(next.len() - 1)],
            (_, None) => return Walk { to: at, path, paydays, halt: Halt::Fork { left: steps - taken } },
        };
        path.push(at);
        let field = &board.fields[at];
        if field.kind == Kind::Payday {
            paydays += 1;
        }
        if board.is_end(at) {
            return Walk { to: at, path, paydays, halt: Halt::Home };
        }
        if field.kind == Kind::Stop {
            return Walk { to: at, path, paydays, halt: Halt::Stop };
        }
    }
    Walk { to: at, path, paydays, halt: Halt::Landed }
}
