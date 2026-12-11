//! The shared points book. Every game in the admin's scope hands the room each finished question, and the
//! admin may correct each of them once: take one player's points away, give them to another player, or grant
//! a right answer's points to someone who answered wrong or to anyone when nobody got it.

use std::collections::BTreeMap;

use crate::game::name;
use crate::protocol::{AdminAward, AdminEntry, AdminPlayer, AdminSheet, PlayerId};
use crate::room_seats::Player;

/// The newest entries the admin's list shows.
const SHOWN: usize = 5;

/// What a game hands the room through `Game::take_booked`.
#[derive(Debug, Clone, PartialEq)]
pub enum Booked {
    Question(Question),
    /// The points before now are settled (a guest round paid out, a head start given): nothing older may change.
    Close,
}

/// One finished question as the game scored it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Question {
    pub label: String,
    /// Who got points from it; zero for a wrong answer.
    pub awards: Vec<(PlayerId, i32)>,
    /// What a player who answered wrong would have got with a right answer at their speed.
    pub worth: BTreeMap<PlayerId, i32>,
    /// What anyone else gets when the question is given to them; 0 where it cannot be given.
    pub default_worth: i32,
    /// Points that come with a win that is given (Kritzelei's drawer point).
    pub bonus: Vec<(PlayerId, i32)>,
}

impl Question {
    fn has_points(&self, player: PlayerId) -> bool {
        self.awards.iter().any(|&(p, pts)| p == player && pts != 0)
    }

    fn worth_for(&self, player: PlayerId) -> i32 {
        self.worth.get(&player).copied().unwrap_or(self.default_worth)
    }
}

#[derive(Debug)]
struct Entry {
    id: u32,
    question: Question,
    fixed: Option<String>,
    open: bool,
}

#[derive(Debug, Default)]
pub struct Book {
    entries: Vec<Entry>,
    /// Kept across games, so a late tap on an old list never fixes a new entry with the same number.
    next: u32,
}

impl Book {
    /// A new game starts with an empty book.
    pub fn clear(&mut self) {
        self.entries.clear();
    }

    pub fn take(&mut self, booked: Vec<Booked>) {
        for b in booked {
            match b {
                Booked::Question(question) => {
                    self.next += 1;
                    self.entries.push(Entry { id: self.next, question, fixed: None, open: true });
                }
                Booked::Close => self.entries.iter_mut().for_each(|e| e.open = false),
            }
        }
    }

    /// The admin's list, newest first; `None` while there is nothing to correct.
    pub fn sheet(&self, players: &[Player]) -> Option<AdminSheet> {
        let entries: Vec<AdminEntry> = self.entries.iter().rev().filter(|e| e.open).take(SHOWN).map(|e| view(e, players)).collect();
        if entries.is_empty() {
            return None;
        }
        let players = players.iter().map(|p| AdminPlayer { id: p.id, name: p.name.clone() }).collect();
        Some(AdminSheet { entries, players })
    }

    /// Applies one correction to entry `id` and says what was done, for the TV: `from` with no `to` takes
    /// `from`'s points away, `from` and `to` moves them, `to` alone grants `to` a right answer's points.
    pub fn fix(&mut self, id: u32, from: Option<PlayerId>, to: Option<PlayerId>, players: &mut [Player]) -> Result<String, &'static str> {
        let entry = self.entries.iter_mut().find(|e| e.id == id && e.open).ok_or("Diese Frage lässt sich nicht mehr ändern.")?;
        if entry.fixed.is_some() {
            return Err("Diese Frage ist schon korrigiert.");
        }
        let seated = |p: PlayerId| players.iter().any(|s| s.id == p);
        if to.is_some_and(|t| !seated(t)) {
            return Err("Diesen Spieler gibt es nicht.");
        }
        let q = &mut entry.question;
        let note = match (from, to) {
            (Some(f), to) => {
                let slot = q.awards.iter_mut().find(|(p, pts)| *p == f && *pts != 0).ok_or("Dieser Spieler hat dafür keine Punkte.")?;
                let pts = std::mem::take(&mut slot.1);
                add(players, f, -pts);
                match to {
                    Some(t) if t != f => {
                        add(players, t, pts);
                        q.awards.push((t, pts));
                        format!("{pts} Punkte von {} an {}", name(players, f), name(players, t))
                    }
                    Some(_) => return Err("Das wäre derselbe Spieler."),
                    None => format!("{pts} Punkte von {} gestrichen", name(players, f)),
                }
            }
            (None, Some(t)) => {
                let pts = q.worth_for(t);
                if q.has_points(t) || pts <= 0 {
                    return Err("Dafür gibt es keine Punkte zu vergeben.");
                }
                add(players, t, pts);
                q.awards.push((t, pts));
                for &(p, b) in &q.bonus {
                    add(players, p, b);
                }
                format!("{} bekommt {pts} Punkte", name(players, t))
            }
            (None, None) => return Err("Nichts zu ändern."),
        };
        // what happened first; the question by its short name ("Frage 3"), its text is on the screen already
        let note = format!("Korrektur: {note} · {}", q.label.split(':').next().unwrap_or(&q.label));
        entry.fixed = Some(note.clone());
        Ok(note)
    }
}

fn add(players: &mut [Player], id: PlayerId, pts: i32) {
    if let Some(p) = players.iter_mut().find(|p| p.id == id) {
        p.score += pts;
    }
}

fn view(e: &Entry, players: &[Player]) -> AdminEntry {
    let q = &e.question;
    let awards = q.awards.iter().filter(|&&(_, pts)| pts != 0).map(|&(player, points)| AdminAward { player, points }).collect();
    let can_give = players.iter().map(|p| p.id).filter(|&p| !q.has_points(p) && q.worth_for(p) > 0).collect();
    AdminEntry { id: e.id, label: q.label.clone(), awards, can_give, fixed: e.fixed.clone() }
}

#[cfg(test)]
#[path = "points_book_tests.rs"]
mod tests;
