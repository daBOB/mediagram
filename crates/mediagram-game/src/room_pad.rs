//! Pad frames: a phone's stick and buttons, passed on to the TV untouched.

use crate::protocol::{ClientMsg, Role, ServerMsg};
use crate::room::{ConnId, Outbox, Room, encode};

impl Room {
    /// One `ServerMsg::Pad` per TV when `msg` is a pad frame from a seated
    /// phone and the running game takes pads; empty otherwise.
    pub(crate) fn relay_pad(&self, conn: ConnId, msg: &ClientMsg) -> Outbox {
        let ClientMsg::Pad { seq, at, x, y, buttons, throw } = msg else { return Vec::new() };
        let Some(c) = self.conns.get(&conn) else { return Vec::new() };
        let Some(player) = c.player.filter(|_| c.role == Some(Role::Phone)) else { return Vec::new() };
        if !self.game.as_ref().is_some_and(|g| g.takes_pads()) {
            return Vec::new();
        }
        let json = encode(&ServerMsg::Pad { player, seq: *seq, at: *at, x: *x, y: *y, buttons: *buttons, throw: *throw });
        self.conns.iter().filter(|(_, c)| c.role == Some(Role::Tv)).map(|(id, _)| (*id, json.clone())).collect()
    }
}
