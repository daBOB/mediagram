//! Pad frames: a phone's stick and buttons, passed on to the TV untouched.

use crate::protocol::{Action, ClientMsg, PlayerId, RumbleKind, ErrorCode, Role, ServerMsg, ServerTime};
use crate::room::{ConnId, Outbox, Room, encode, error};

/// What a frame produced. A relay goes straight to other connections and
/// changes no view, so the caller must not re-render every screen for it.
pub enum Handled {
    Reply(Outbox),
    Relay(Outbox),
}

impl Room {
    /// Handles one raw text frame. Returns direct replies (welcome, pong,
    /// errors). Views go out through [`Room::flush`].
    pub fn handle(&mut self, conn: ConnId, text: &str, now: ServerTime) -> Outbox {
        match self.handle_frame(conn, text, now) {
            Handled::Reply(out) | Handled::Relay(out) => out,
        }
    }

    /// Like [`Room::handle`], but says whether views may have changed.
    pub fn handle_frame(&mut self, conn: ConnId, text: &str, now: ServerTime) -> Handled {
        let reply = match serde_json::from_str::<ClientMsg>(text) {
            Ok(pad @ ClientMsg::Pad { .. }) => return Handled::Relay(self.relay_pad(conn, &pad)),
            Ok(ClientMsg::Action { action: Action::Rumble { player, kind } }) => {
                return Handled::Relay(self.relay_rumble(conn, player, kind));
            }
            Ok(msg) => self.handle_msg(conn, msg, now),
            Err(_) => Some(error(ErrorCode::BadMessage, "Nachricht nicht lesbar.".into())),
        };
        Handled::Reply(reply.map(|m| vec![(conn, encode(&m))]).unwrap_or_default())
    }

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

    /// One `ServerMsg::Rumble` to each phone seated as `player`, when the
    /// sender is a TV and the running game takes pads; empty otherwise.
    pub(crate) fn relay_rumble(&self, conn: ConnId, player: PlayerId, kind: RumbleKind) -> Outbox {
        if self.conns.get(&conn).is_none_or(|c| c.role != Some(Role::Tv)) || !self.game.as_ref().is_some_and(|g| g.takes_pads()) {
            return Vec::new();
        }
        let json = encode(&ServerMsg::Rumble { kind });
        self.conns.iter().filter(|(_, c)| c.role == Some(Role::Phone) && c.player == Some(player)).map(|(id, _)| (*id, json.clone())).collect()
    }
}
