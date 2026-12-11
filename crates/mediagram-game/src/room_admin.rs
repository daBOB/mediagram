//! The game admin in the room: chosen by the leader in the lobby, the leader by default, and the only player
//! who may correct the points book. Every correction is shown on the TV for a while.

use crate::points_book::Book;
use crate::protocol::{AdminChoice, AdminPlayer, AdminSheet, ErrorCode, FixNote, PlayerId, ServerMsg, ServerTime};
use crate::room::{Room, error};

/// How long the TV shows a correction.
const NOTE_MS: ServerTime = 6_000.0;

#[derive(Debug, Default)]
pub(crate) struct AdminState {
    /// The leader's pick; `None`, or a player who left, means the leader.
    chosen: Option<PlayerId>,
    pub(crate) book: Book,
    note: Option<FixNote>,
}

impl AdminState {
    /// A new game starts with no corrections to make and none to show.
    pub(crate) fn clear(&mut self) {
        self.book.clear();
        self.note = None;
    }
}

impl Room {
    /// Who may correct points: the leader's pick while they are at the table, else the leader.
    pub(crate) fn admin(&self) -> Option<PlayerId> {
        let present = |id: PlayerId| self.players.iter().any(|p| p.id == id && p.connected());
        self.admin.chosen.filter(|&id| present(id)).or_else(|| self.leader())
    }

    #[allow(clippy::result_large_err)] // the room answers with a ServerMsg, as handle_action does
    pub(crate) fn admin_action(&mut self, by: Option<PlayerId>, is_leader: bool, action: crate::protocol::Action, now: ServerTime) -> Result<(), ServerMsg> {
        use crate::protocol::Action;
        match action {
            Action::SetAdmin { player } if is_leader && self.game.is_none() && self.player(player).is_some() => {
                self.admin.chosen = Some(player);
                Ok(())
            }
            Action::FixPoints { entry, from, to } if by.is_some() && by == self.admin() && self.game.is_some() => {
                let note = self.admin.book.fix(entry, from, to, &mut self.players).map_err(|m| error(ErrorCode::NotAllowed, m.into()))?;
                self.admin.note = Some(FixNote { text: note, until: now + NOTE_MS });
                Ok(())
            }
            _ => Err(error(ErrorCode::NotAllowed, "Das darf nur der Schiedsrichter.".into())),
        }
    }

    /// The leader's phone in the lobby: whom they may name.
    pub(crate) fn admin_choice(&self, player: PlayerId) -> Option<AdminChoice> {
        if self.game.is_some() || Some(player) != self.leader() {
            return None;
        }
        let players = self.players.iter().filter(|p| p.connected()).map(|p| AdminPlayer { id: p.id, name: p.name.clone() }).collect();
        Some(AdminChoice { admin: self.admin()?, players })
    }

    /// The admin's phone while a game runs: what they may still correct.
    pub(crate) fn admin_sheet(&self, player: PlayerId) -> Option<AdminSheet> {
        (self.game.is_some() && Some(player) == self.admin()).then(|| self.admin.book.sheet(&self.players)).flatten()
    }

    pub(crate) fn fix_note(&self, now: ServerTime) -> Option<FixNote> {
        self.admin.note.clone().filter(|n| n.until > now)
    }
}

#[cfg(test)]
#[path = "room_admin_tests.rs"]
mod tests;
