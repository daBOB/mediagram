//! Starting a game: the checks, the countdown every screen shows, and the launch.

use crate::game::GameCtx;
use crate::protocol::{ErrorCode, ServerMsg, ServerTime};
use crate::room::{Room, error};
use crate::room_settings::Readiness;

/// How long the game night's screens count down before a started game begins. The user: "when we
/// start a game give all a countdown".
pub const START_COUNTDOWN_MS: ServerTime = 3000.0;

#[derive(Debug, Clone)]
pub struct RoomConfig {
    /// URL phones open to join, shown as QR code on the TV.
    pub join_url: String,
    pub min_players: u8,
    pub max_players: u8,
    /// Set when a kids profile started the night: the toggle stays on.
    pub kids_locked: bool,
    pub readiness: Readiness,
    /// How long every screen counts down before a started game begins; 0 starts it at once.
    pub start_countdown_ms: ServerTime,
}

impl Room {
    /// Starts the chosen game: at once, or after the countdown the lobby shows on every screen. `anyway`: the leader
    /// starts without the players who have not tapped "Bereit", as with a phone that went away during a game.
    #[allow(clippy::result_large_err)]
    pub(crate) fn start_game(&mut self, now: ServerTime, anyway: bool) -> Result<(), ServerMsg> {
        if self.starts_at.is_some() {
            return Err(error(ErrorCode::NotAllowed, "Das Spiel startet schon.".into()));
        }
        self.may_start()?;
        if let Some(first) = self.unready().first().filter(|_| !anyway) {
            return Err(error(ErrorCode::NotAllowed, format!("{} ist noch nicht bereit.", first.name)));
        }
        if self.cfg.start_countdown_ms > 0.0 {
            self.starts_at = Some(now + self.cfg.start_countdown_ms);
        } else {
            self.launch(now);
        }
        Ok(())
    }

    /// The countdown has run out: the game begins. A table that can no longer play it by then
    /// (someone left, the drawing board went away) is back in its lobby, which says why.
    pub(crate) fn begin_when_counted_down(&mut self, now: ServerTime) {
        if self.starts_at.is_some_and(|at| now >= at) {
            self.starts_at = None;
            if self.may_start().is_ok() {
                self.launch(now);
            }
        }
    }

    /// Who a start still waits for: everyone at the table who has not tapped "Bereit", but the leader, whose start
    /// counts as theirs. The user: "before starting any game we need a lobby where the player clicked he is ready".
    pub(crate) fn unready(&self) -> Vec<&crate::room_seats::Player> {
        let leader = self.leader();
        self.players.iter().filter(|p| p.connected() && !p.ready && Some(p.id) != leader).collect()
    }

    #[allow(clippy::result_large_err)]
    fn may_start(&self) -> Result<(), ServerMsg> {
        if let Some(why) = self.blocked() {
            return Err(error(ErrorCode::NotAllowed, why));
        }
        if self.connected_count() < self.cfg.min_players {
            return Err(error(ErrorCode::NotAllowed, "Noch zu wenige Spieler.".into()));
        }
        Ok(())
    }

    /// Seats only the connected players, zeroes scores and builds the chosen game.
    fn launch(&mut self, now: ServerTime) {
        self.players.retain(|p| p.connected());
        self.reset_clock();
        for p in &mut self.players {
            p.score = 0;
            // the next game asks again
            p.ready = false;
        }
        let mut ctx = GameCtx { now, players: &mut self.players };
        self.game = Some((self.factory)(&mut ctx, &self.settings));
        self.ended = None;
        self.admin.clear();
        self.announce_board(now);
    }
}

#[cfg(test)]
#[path = "room_start_tests.rs"]
mod tests;
