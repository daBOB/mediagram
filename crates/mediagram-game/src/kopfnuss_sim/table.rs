//! The simulation's table: a real room with phones, a TV and maybe the drawing board connected the way a
//! browser connects them, on the simulation's own clock. Views are read typed, never encoded.

use std::sync::Arc;

use crate::articles::ArticleList;
use crate::factory::{Night, night_factory};
use crate::game::ViewCtx;
use crate::general::general_pack;
use crate::host::ROOM_CAP;
use crate::protocol::{Action, BoardAct, BoardScreen, ClientMsg, GameKind, GameSpeed, PhoneView, QuizMode, Role, ServerMsg, ServerTime, TvView};
use crate::room::{ConnId, Room, RoomConfig};
use crate::room_settings::Readiness;
use crate::sim_answer::SimAnswer;
use crate::titles::{GameTitle, TitlePool};

/// One room tick of the simulation's clock, as often as the host ticks.
pub(crate) const TICK_MS: ServerTime = 100.0;

/// What the night's games are built from: the posters and films of a title list, Preisfrage's articles.
/// The general questions and the bundled packs come with the crate.
#[derive(Clone, Default)]
pub struct Material {
    pub titles: Vec<GameTitle>,
    pub articles: ArticleList,
}

impl Material {
    /// Only what ships with the crate: no posters, no films, no articles.
    pub fn bundled() -> Self {
        Self::default()
    }
}

/// A phone at the table.
pub(crate) struct Seat {
    pub conn: ConnId,
    pub token: Option<String>,
    pub here: bool,
}

pub(crate) struct Table {
    pub room: Room,
    pub now: ServerTime,
    pub phones: Vec<Seat>,
    pub tv: ConnId,
    pub board: Option<ConnId>,
    next_conn: ConnId,
}

impl Table {
    pub(crate) fn new(material: &Material, seed: u64, board: bool) -> Self {
        let pool = Arc::new(TitlePool::new(material.titles.clone(), false));
        let articles = Arc::new(material.articles.clone());
        let cfg = RoomConfig {
            join_url: "sim".into(),
            min_players: 1,
            max_players: ROOM_CAP,
            kids_locked: false,
            readiness: Readiness::of(&pool, &articles),
            // the simulation plays shows, not lobbies
            start_countdown_ms: 0.0,
        };
        let night = Night::new(pool, Arc::new(general_pack()), None, articles, None, Some(seed));
        let mut table = Self { room: Room::new(cfg, night_factory(night)), now: 0.0, phones: Vec::new(), tv: 0, board: None, next_conn: 0 };
        table.tv = table.connect(Role::Tv, None, None).0;
        if board {
            table.board = Some(table.connect(Role::Board, None, None).0);
        }
        table
    }

    /// A new connection greets the room as `role`; returns it and the token the room hands a phone.
    fn connect(&mut self, role: Role, name: Option<&str>, token: Option<String>) -> (ConnId, Option<String>) {
        self.next_conn += 1;
        let conn = self.next_conn;
        // The TV page only runs on the box itself; phones and the board come over the network.
        self.room.connect(conn, role == Role::Tv);
        let hello = ClientMsg::Hello { role, name: name.map(Into::into), token, avatar: None, pad: None };
        match self.room.handle_msg(conn, hello, self.now) {
            Some(ServerMsg::Welcome { token, .. }) => (conn, token),
            _ => (conn, None),
        }
    }

    /// A new phone joins as `name`; returns its seat.
    pub(crate) fn join(&mut self, name: &str) -> usize {
        let (conn, token) = self.connect(Role::Phone, Some(name), None);
        self.phones.push(Seat { conn, token, here: true });
        self.phones.len() - 1
    }

    /// The phone at `seat` drops off: switched off, asleep, out of reach.
    pub(crate) fn leave(&mut self, seat: usize) {
        let s = &mut self.phones[seat];
        if s.here {
            s.here = false;
            self.room.disconnect(s.conn, self.now);
        }
    }

    /// The phone at `seat` comes back on a new connection, with its token.
    pub(crate) fn rejoin(&mut self, seat: usize) {
        let (conn, token) = self.connect(Role::Phone, None, self.phones[seat].token.clone());
        let s = &mut self.phones[seat];
        (s.conn, s.here, s.token) = (conn, true, token.or(s.token.take()));
    }

    /// The phone at `seat` sends `action`; the game may ignore it, as it would a real tap.
    pub(crate) fn act(&mut self, seat: usize, action: Action) {
        let s = &self.phones[seat];
        if s.here {
            self.room.handle_msg(s.conn, ClientMsg::Action { action }, self.now);
        }
    }

    pub(crate) fn phone(&self, seat: usize) -> Option<PhoneView> {
        let s = self.phones.get(seat).filter(|s| s.here)?;
        match self.room.view_for(s.conn, self.now)? {
            ServerMsg::Phone { view } => Some(view),
            _ => None,
        }
    }

    pub(crate) fn tv(&self) -> Option<TvView> {
        match self.room.view_for(self.tv, self.now)? {
            ServerMsg::Tv { view } => Some(view),
            _ => None,
        }
    }

    pub(crate) fn board_screen(&self) -> Option<BoardScreen> {
        match self.room.view_for(self.board?, self.now)? {
            ServerMsg::Board { screen } => Some(screen),
            _ => None,
        }
    }

    /// The leader at `seat` picks Kopfnuss at `speed` and starts it, as in the lobby.
    pub(crate) fn start_kopfnuss(&mut self, seat: usize, speed: GameSpeed) {
        let configure = Action::Configure {
            game: GameKind::Kopfnuss,
            quiz_mode: QuizMode::Mixed,
            speed,
            length: Default::default(),
            kids_only: false,
            show_hideouts: true,
        };
        self.act(seat, configure);
        for other in 0..self.phones.len() {
            self.act(other, Action::SetReady { ready: true });
        }
        self.act(seat, Action::StartGame);
    }

    /// The TV goes on without the phones the game waits for.
    pub(crate) fn play_on(&mut self) {
        self.room.handle_msg(self.tv, ClientMsg::Action { action: Action::PlayOn }, self.now);
    }

        /// The drawing board does `act`.
    pub(crate) fn board_act(&mut self, act: BoardAct) {
        if let Some(board) = self.board {
            self.room.handle_msg(board, ClientMsg::Action { action: Action::Board { act } }, self.now);
        }
    }

    /// The clock moves on `ms`, the room ticking every [`TICK_MS`].
    pub(crate) fn step(&mut self, ms: ServerTime) {
        let until = self.now + ms;
        while self.now + TICK_MS <= until {
            self.now += TICK_MS;
            self.room.tick(self.now);
        }
    }

    /// The right action on `seat`'s screen, from the running game.
    pub(crate) fn answer(&self, seat: usize) -> Option<SimAnswer> {
        let player = self.phone(seat)?.me.id;
        let game = self.room.game.as_ref()?;
        game.sim_answer(&ViewCtx { now: self.now, players: &self.room.players, leader: self.room.leader() }, player)
    }
}

#[cfg(test)]
#[path = "table_tests.rs"]
mod tests;
