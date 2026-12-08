//! What the phones and the TV get for each stage of a tap set. A phone gets its own
//! order of the set and never a note or a topic's names; the TV gets who is done.

use crate::protocol::{PlayerId, ServerTime, TapSetItem, TapSetPhone, TapSetRow, TapSetScene, TapSetSolution, TapSetStage};
use crate::tap_set::{Stage, TapSetGame};
use crate::tap_set_rules::{Body, Sheet, Task};

fn wait(title: impl Into<String>, text: impl Into<String>) -> TapSetPhone {
    TapSetPhone::Wait { title: title.into(), text: text.into() }
}

/// A phone with nothing left to tap, until the TV shows its result.
fn look_up(sheet: &Sheet) -> TapSetPhone {
    wait(if sheet.done() { "Fertig." } else { "Zeit um." }, "Schau zum Fernseher.")
}

/// The open set as one player sees it: the next name, or every item in their own order.
fn open(task: &Task, sheet: &Sheet, opens_at: ServerTime, closes_at: ServerTime) -> TapSetPhone {
    let (title, line) = (task.title.to_string(), task.line.to_string());
    let (step, of) = (sheet.taps.len() as u8, sheet.order.len() as u8);
    match &task.body {
        Body::Topics { topics, names } => {
            let name = names[usize::from(sheet.order[usize::from(step)])].0.clone();
            TapSetPhone::Topics { title, task: line, opens_at, closes_at, step, of, name, topics: topics.clone() }
        }
        Body::Order { items } => {
            let shown = sheet.order.iter().map(|&item| items[usize::from(item)].0.clone()).collect();
            let taken = (0..of).map(|slot| sheet.taps.iter().position(|&tapped| tapped == slot).map(|n| n as u8 + 1)).collect();
            TapSetPhone::Order { title, task: line, opens_at, closes_at, step, of, items: shown, taken }
        }
    }
}

fn solution(body: &Body) -> TapSetSolution {
    match body {
        Body::Topics { names, .. } => {
            let of = |topic: u8| names.iter().filter(|(_, t)| *t == topic).map(|(name, _)| name.clone()).collect();
            TapSetSolution::Topics { names: [of(0), of(1)] }
        }
        Body::Order { items } => {
            TapSetSolution::Order { items: items.iter().map(|(text, note)| TapSetItem { text: text.clone(), note: note.clone() }).collect() }
        }
    }
}

impl TapSetGame {
    pub(crate) fn phone(&self, player: PlayerId) -> TapSetPhone {
        let Some(task) = self.task() else { return wait("", "") };
        if self.stage == Stage::Final {
            // The room shows the player's place instead.
            return wait("", "");
        }
        let Some(sheet) = self.sheets.get(&player) else {
            return wait(format!("{} läuft", task.title), "Beim nächsten Satz bist du dabei.");
        };
        match self.stage {
            Stage::Announce { .. } => wait(task.title, "Gleich geht's los"),
            Stage::Play { opens_at, closes_at } if !sheet.done() => open(task, sheet, opens_at, closes_at),
            Stage::Scores { shown, .. } => match self.rows.iter().take(shown).find(|row| row.player == player) {
                Some(row) => wait(format!("{} von {}", row.right, task.body.len()), format!("{} Punkte", row.points)),
                None => look_up(sheet),
            },
            _ => look_up(sheet),
        }
    }

    pub(crate) fn scene(&self) -> TapSetScene {
        let Some(task) = self.task() else {
            return TapSetScene { title: String::new(), task: String::new(), round: 0, rounds: 0, topics: None, stage: TapSetStage::Final };
        };
        let stage = match self.stage {
            Stage::Announce { opens_at } => TapSetStage::Announce { opens_at },
            Stage::Play { opens_at, closes_at } => TapSetStage::Play {
                opens_at,
                closes_at,
                playing: self.playing.iter().copied().collect(),
                done: self.sheets.iter().filter(|(_, sheet)| sheet.done()).map(|(&player, _)| player).collect(),
            },
            Stage::Solution { .. } => TapSetStage::Solution { solution: solution(&task.body) },
            Stage::Scores { shown, .. } => {
                let of = task.body.len() as u8;
                let row = |r: &crate::tap_set::Row| TapSetRow { player: r.player, right: r.right, of, points: r.points };
                TapSetStage::Scores { solution: solution(&task.body), rows: self.rows.iter().take(shown).map(row).collect(), of: self.rows.len() as u8 }
            }
            Stage::Final => TapSetStage::Final,
        };
        let topics = match &task.body {
            Body::Topics { topics, .. } => Some(topics.clone()),
            Body::Order { .. } => None,
        };
        TapSetScene { title: task.title.into(), task: task.line.into(), round: self.index as u8 + 1, rounds: self.tasks.len() as u8, topics, stage }
    }
}

#[cfg(test)]
#[path = "tap_set_views_tests.rs"]
mod tests;
