use std::collections::BTreeMap;

use crate::game::{Game, GameCtx, GameFactory};
use crate::protocol::{ClientMsg, ErrorCode, LobbySettings, PlayerId, Role, ServerMsg, ServerTime};
#[cfg(test)] // the room's test modules take it from here with `use super::*`
use crate::protocol::Action;
use crate::room_seats::{Conn, LOBBY_GRACE_MS, Player};
use crate::room_settings::initial_settings;

pub use crate::room_pad::Handled;
pub type ConnId = u64;

/// Serialized messages to send, addressed by connection.
pub type Outbox = Vec<(ConnId, String)>;

#[path = "room_start.rs"]
mod start;
pub use start::{RoomConfig, START_COUNTDOWN_MS};

#[path = "room_pause.rs"]
mod pause;
pub use pause::{PAUSE_AFTER_MS, RESUME_MS};

#[path = "room_actions.rs"]
mod actions;

/// Transport-agnostic room state. The server feeds it connection events and
/// ticks; everything here is synchronous and deterministic given `now`.
pub struct Room {
    pub(crate) cfg: RoomConfig,
    pub(crate) players: Vec<Player>,
    pub(crate) conns: BTreeMap<ConnId, Conn>,
    pub(crate) game: Option<Box<dyn Game>>,
    pub(crate) factory: GameFactory,
    pub(crate) settings: LobbySettings,
    pub(crate) next_player_id: PlayerId,
    pub(crate) board: Option<crate::room_board::BoardSeat>,
    /// The game's ranking as it stood when the first player joined after its end.
    pub(crate) ended: Option<crate::protocol::Ranking>,
    pub(crate) admin: crate::room_admin::AdminState,
    /// When the started game begins: until then every screen counts down in the lobby.
    pub(crate) starts_at: Option<ServerTime>,
    /// The running game's own clock, which stands while it waits for a phone that went away.
    pub(crate) clock: pause::GameClock,
}

impl Room {
    pub fn new(cfg: RoomConfig, factory: GameFactory) -> Self {
        Self {
            settings: initial_settings(cfg.kids_locked),
            cfg,
            players: Vec::new(),
            conns: BTreeMap::new(),
            game: None,
            factory,
            next_player_id: 0,
            board: None,
            ended: None,
            admin: Default::default(),
            starts_at: None,
            clock: Default::default(),
        }
    }

    pub fn players(&self) -> &[Player] {
        &self.players
    }

    pub fn in_game(&self) -> bool {
        self.game.is_some()
    }

    /// Ends a running game, or calls a start off that still counts down. `true` if one was running.
    pub fn back_to_lobby(&mut self) -> bool {
        self.starts_at = None;
        self.reset_clock();
        self.game.take().is_some()
    }

    /// `local`: the peer is loopback. Only the box itself may show the TV page.
    pub fn connect(&mut self, conn: ConnId, local: bool) {
        self.conns.insert(conn, Conn { local, ..Conn::default() });
    }

    pub fn disconnect(&mut self, conn: ConnId, now: ServerTime) {
        self.release(conn, now);
        self.conns.remove(&conn);
    }

    pub fn tick(&mut self, now: ServerTime) {
        self.begin_when_counted_down(now);
        self.watch_pause(now);
        let clock = self.clock(now);
        match self.game.as_mut() {
            None => self.players.retain(|p| p.connected() || p.left_at.is_some_and(|t| now - t < LOBBY_GRACE_MS)),
            // a game that waits for a phone hears no time pass
            Some(_) if self.clock.pause.is_some() => {}
            Some(game) => {
                let mut ctx = GameCtx { now: clock, players: &mut self.players };
                game.on_tick(&mut ctx);
                self.admin.book.take(game.take_booked());
            }
        }
    }

    pub(crate) fn handle_msg(&mut self, conn: ConnId, msg: ClientMsg, now: ServerTime) -> Option<ServerMsg> {
        match msg {
            ClientMsg::Ping { t0 } => Some(ServerMsg::Pong { t0, now }),
            ClientMsg::Hello { role: Role::Tv, .. } => {
                let c = self.conns.get_mut(&conn)?;
                if !c.local {
                    return Some(error(
                        ErrorCode::NotAllowed,
                        "Der Fernseher-Bildschirm läuft nur auf der Box.".into(),
                    ));
                }
                c.role = Some(Role::Tv);
                self.release(conn, now);
                Some(ServerMsg::Welcome { player: None, token: None, now })
            }
            ClientMsg::Hello { role: Role::Board, token, .. } => Some(self.seat_board(conn, token, now)),
            ClientMsg::Hello { role: Role::Phone, name, token, avatar, pad } => {
                self.release(conn, now);
                Some(match self.seat_phone(conn, name, token, avatar, pad) {
                    Ok(id) => {
                        let token = self.player(id).map(|p| p.token.clone());
                        ServerMsg::Welcome { player: Some(id), token, now }
                    }
                    Err(e) => e,
                })
            }
            ClientMsg::Action { action } => self.handle_action(conn, action, now).err(),
            // `handle_frame` relays pads before they get here: they change no
            // view, so they must not trigger a flush.
            ClientMsg::Pad { .. } => None,
        }
    }

}

pub(crate) fn error(code: ErrorCode, message: String) -> ServerMsg {
    ServerMsg::Error { code, message }
}

fn not_allowed() -> ServerMsg {
    error(ErrorCode::NotAllowed, "Das geht gerade nicht.".into())
}

pub(crate) fn encode(msg: &ServerMsg) -> String {
    serde_json::to_string(msg).expect("protocol types always serialize")
}

#[cfg(test)]
#[path = "room_tests.rs"]
pub(crate) mod tests;
#[cfg(test)]
#[path = "room_sketch.rs"]
pub(crate) mod sketch;
#[cfg(test)]
#[path = "room_board_tests.rs"]
mod board_tests;
#[cfg(test)]
#[path = "room_draw_tests.rs"]
mod draw_tests;
#[cfg(test)]
#[path = "room_kritzelei_tests.rs"]
mod kritzelei_tests;
#[cfg(test)]
#[path = "room_avatar_tests.rs"]
mod avatar_tests;
#[cfg(test)]
#[path = "room_pad_tests.rs"]
mod pad_tests;
