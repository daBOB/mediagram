//! A game that waits for a phone that went away. The room runs every game on a clock of its own: the host's
//! time minus the pauses so far. While a seated player's phone is gone the room stops that clock and no longer
//! ticks the game, so every deadline a game has set still holds when it goes on. The user, 2026-12-12: "when
//! a player dropped out of wifi we should pause the game", and the show waits for the leader to go on
//! without someone who does not come back.

use std::collections::BTreeSet;

use crate::protocol::{PlayerId, ServerTime};
use crate::room::Room;

/// How long a phone may be gone before the game stops: a Wi-Fi blink or a reconnect must not stop the show.
pub const PAUSE_AFTER_MS: ServerTime = 3000.0;
/// How long every screen counts down once everyone is back.
pub const RESUME_MS: ServerTime = 3000.0;

#[derive(Debug, Default)]
pub(crate) struct GameClock {
    /// How far the game's clock is behind the host's: the length of every pause so far.
    pub(crate) shift: ServerTime,
    pub(crate) pause: Option<Paused>,
    /// Players the leader went on without; they play again once their phone is back.
    pub(crate) let_go: BTreeSet<PlayerId>,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Paused {
    /// Host time the game stopped.
    pub(crate) since: ServerTime,
    /// Host time it goes on, once nobody is missing.
    pub(crate) resumes_at: Option<ServerTime>,
}

impl Room {
    /// The time a game sees, and every time the screens get while it runs: the host's time minus the pauses,
    /// standing still during one. Outside a game it is the host's time.
    pub(crate) fn clock(&self, now: ServerTime) -> ServerTime {
        if self.game.is_none() {
            return now;
        }
        self.clock.pause.map_or(now, |p| p.since) - self.clock.shift
    }

    pub(crate) fn paused(&self) -> bool {
        self.clock.pause.is_some()
    }

    /// The seated players the game waits for: gone for a moment (at once while it already waits), and not let go.
    pub(crate) fn missing(&self, now: ServerTime) -> Vec<PlayerId> {
        let Some(game) = &self.game else { return Vec::new() };
        if self.ranking().is_some() {
            return Vec::new();
        }
        let seats = game.seats();
        let clock = self.clock(now);
        let gone_long = |left: Option<ServerTime>| self.paused() || left.is_none_or(|t| clock - t >= PAUSE_AFTER_MS);
        self.players
            .iter()
            .filter(|p| !p.connected() && gone_long(p.left_at) && !self.clock.let_go.contains(&p.id))
            .filter(|p| seats.as_ref().is_none_or(|s| s.contains(&p.id)))
            .map(|p| p.id)
            .collect()
    }

    /// Stops the game's clock when someone is missing, and starts it again a countdown after everyone is back.
    pub(crate) fn watch_pause(&mut self, now: ServerTime) {
        let back: Vec<PlayerId> = self.players.iter().filter(|p| p.connected()).map(|p| p.id).collect();
        self.clock.let_go.retain(|id| !back.contains(id));
        let nobody_missing = self.missing(now).is_empty();
        let clock = &mut self.clock;
        match &mut clock.pause {
            None if nobody_missing => {}
            None => clock.pause = Some(Paused { since: now, resumes_at: None }),
            Some(p) if !nobody_missing => p.resumes_at = None,
            Some(p) => match p.resumes_at {
                None => p.resumes_at = Some(now + RESUME_MS),
                Some(at) if now >= at => {
                    clock.shift += now - p.since;
                    clock.pause = None;
                }
                Some(_) => {}
            },
        }
    }

    /// The leader (or the TV) goes on without everyone the game waits for.
    pub(crate) fn play_on(&mut self, now: ServerTime) -> bool {
        let missing = self.missing(now);
        if !self.paused() || missing.is_empty() {
            return false;
        }
        self.clock.let_go.extend(missing);
        self.watch_pause(now);
        true
    }

    /// A game ends or begins: its clock goes, and the absent players' leaving times go back on the host's clock,
    /// which the lobby's grace counts with.
    /// shortcut: the whole game's pauses are added, so pauses after someone left lengthen their lobby grace by as
    /// much (seconds, on a night with pauses); keep each player's shift at leaving if a ghost seat ever matters.
    pub(crate) fn reset_clock(&mut self) {
        let shift = self.clock.shift;
        for p in self.players.iter_mut().filter(|p| !p.connected()) {
            p.left_at = p.left_at.map(|t| t + shift);
        }
        self.clock = GameClock::default();
    }

    /// What the screens show of a pause, with the names of who the game waits for.
    pub(crate) fn pause_view(&self, now: ServerTime) -> Option<crate::protocol::Pause> {
        let p = self.clock.pause?;
        let missing = self.missing(now).iter().filter_map(|id| self.player(*id)).map(|p| p.name.clone()).collect();
        let leader = self.leader().and_then(|id| self.player(id)).map(|p| p.name.clone());
        Some(crate::protocol::Pause { missing, clock_at: self.clock(now), resumes_at: p.resumes_at, leader })
    }
}

#[cfg(test)]
#[path = "room_pause_tests.rs"]
mod tests;
