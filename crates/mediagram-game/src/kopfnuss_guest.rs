//! A guest round of the show: another game, started as the lobby would start it, run inside Kopfnuss.

use std::collections::BTreeMap;

use crate::catalogue::{Need, Seats, entry};
use crate::factory::Night;
use crate::game::{Game, GameCtx};
use crate::kopfnuss::{KopfnussGame, Stage};
use crate::kopfnuss_prizes::settle;
use crate::kopfnuss_show::Pays;
use crate::protocol::{GameKind, GameLength, LobbySettings, PlayerId, Ranking, ServerTime};
use crate::room_seats::Player;
use crate::room_settings::Readiness;
use crate::tap_set_draw::start_sets;

pub(crate) struct Guest {
    pub game: Box<dyn Game>,
    pub pays: Pays,
    /// Every score before the round; the round counts its own from 0.
    pub before: BTreeMap<PlayerId, i32>,
    /// The game is drawn on the board (Kritzelei): only then does a board away for long end it.
    pub draws: bool,
    /// Since when the drawing board is away, while it is.
    pub board_away_since: Option<ServerTime>,
    /// The game was drawn by a Gipfelsturm round: it pays nothing, its points go back to the hill. For the
    /// show's own two questions, the category of each and the film or series an insider question is from.
    pub hill: Option<Vec<(String, Option<String>)>>,
}

type Start = fn(&mut Night, &mut GameCtx, &LobbySettings) -> Box<dyn Game>;

fn one_set_of_gleich_und_gleich(night: &mut Night, ctx: &mut GameCtx, settings: &LobbySettings) -> Box<dyn Game> {
    start_sets(&crate::gleich_und_gleich::SETS, 1, night, ctx, settings)
}

fn one_set_of_der_reihe_nach(night: &mut Night, ctx: &mut GameCtx, settings: &LobbySettings) -> Box<dyn Game> {
    start_sets(&crate::der_reihe_nach::SETS, 1, night, ctx, settings)
}

/// How a guest game starts in the show: as the lobby starts it, but Gleich und Gleich and Der Reihe nach
/// play one set each.
fn guest_start(kind: GameKind) -> Start {
    match kind {
        GameKind::GleichUndGleich => one_set_of_gleich_und_gleich,
        GameKind::DerReiheNach => one_set_of_der_reihe_nach,
        _ => entry(kind).start,
    }
}

/// A guest round is the lobby's short game; the picture rounds play five pictures.
fn guest_length(kind: GameKind) -> GameLength {
    match kind {
        GameKind::Eulenspiegel | GameKind::ImBilde => GameLength::Normal,
        _ => GameLength::Short,
    }
}

fn in_words(n: u8) -> String {
    ["null", "eins", "zwei", "drei", "vier"].get(usize::from(n)).map_or_else(|| n.to_string(), |w| w.to_string())
}

impl KopfnussGame {
    /// Why `kind` cannot be played now, if it cannot: no drawing board, too few players, no material.
    pub(crate) fn skip_reason(&self, kind: GameKind, players: &[Player]) -> Option<String> {
        let game = entry(kind);
        let here = players.iter().filter(|p| p.connected()).count();
        if game.board && !self.board_present {
            return Some("Das Zeichenbrett ist nicht da.".into());
        }
        if let Seats::Range(min, _) = game.seats
            && here < usize::from(min)
        {
            return Some(format!("Dafür braucht es {} Spieler.", in_words(min)));
        }
        let ready = || Readiness::of(&self.night.pool, &self.night.articles);
        match game.needs {
            Need::Posters if !ready().poster => Some("Heute Abend gibt es keine Plakate.".into()),
            Need::Articles if !ready().preisfrage => Some("Heute Abend gibt es keine Artikel.".into()),
            _ => None,
        }
    }

    /// Starts the current step's guest round with every score kept aside, or says why it falls out.
    pub(crate) fn open_guest(&mut self, kind: GameKind, pays: Pays, players: &mut [Player], now: ServerTime) {
        if let Some(reason) = self.skip_reason(kind, players) {
            self.skip_reason = reason;
            self.stage = Stage::Skipped { ends_at: now + self.cfg.skipped_ms };
            return;
        }
        let before = players.iter().map(|p| (p.id, p.score)).collect();
        for p in players.iter_mut() {
            p.score = 0;
        }
        let settings = LobbySettings { game: kind, length: guest_length(kind), ..self.settings.clone() };
        let mut game = guest_start(kind)(&mut self.night, &mut GameCtx { now, players }, &settings);
        game.on_board_presence(now, self.board_present);
        self.guest = Some(Guest { game, pays, before, draws: entry(kind).board, board_away_since: None, hill: None });
        self.stage = Stage::Guest;
    }

    /// The guest's tick; when it ranks, or Kritzelei's board has stayed away, the round is settled.
    pub(crate) fn guest_tick(&mut self, ctx: &mut GameCtx) {
        let now = ctx.now;
        let Some(guest) = self.guest.as_mut() else { return self.next_step(ctx.players, now) };
        guest.game.on_tick(ctx);
        let lost = guest.board_away_since.is_some_and(|since| now - since >= self.cfg.board_wait_ms);
        let seated = guest.game.seats();
        let ranking = guest.game.ranking(ctx.players).or_else(|| {
            lost.then(|| Ranking::by_score(ctx.players.iter().filter(|p| seated.as_ref().is_none_or(|s| s.contains(&p.id)))))
        });
        if let Some(ranking) = ranking {
            self.settle_guest(&ranking, ctx.players, now);
        }
    }

    /// The round's points become prizes or stay as they are; every score is the show's total again.
    fn settle_guest(&mut self, ranking: &Ranking, players: &mut [Player], now: ServerTime) {
        let Some(mut guest) = self.guest.take() else { return };
        if guest.hill.is_some() {
            return self.hill_game_over(guest, ranking, players, now);
        }
        // the round is paid out from its points as they stand: its questions can no longer be corrected
        self.booked.extend(guest.game.take_booked());
        self.booked.push(crate::points_book::Booked::Close);
        let gained: BTreeMap<PlayerId, i32> = players.iter().map(|p| (p.id, p.score)).collect();
        // Who joined during the round plays from the next step on: the round pays those it started with.
        let seated = Ranking { places: ranking.places.iter().filter(|p| guest.before.contains_key(&p.player)).copied().collect(), side: false, hide_points: false };
        self.rows = settle(&seated, guest.pays, &gained, &guest.before);
        for p in players.iter_mut() {
            let kept = guest.before.get(&p.id).copied().unwrap_or(0);
            p.score = self.rows.iter().find(|r| r.player == p.id).map_or(kept, |r| r.total);
        }
        self.stage = Stage::Standings { ends_at: now + self.cfg.standings_ms };
    }

    /// The board's comings and goings; during Kritzelei the guest hears them too.
    pub(crate) fn board_presence(&mut self, now: ServerTime, present: bool) {
        self.board_present = present;
        if let Some(guest) = self.guest.as_mut() {
            guest.game.on_board_presence(now, present);
            if guest.draws {
                guest.board_away_since = if present { None } else { guest.board_away_since.or(Some(now)) };
            }
        }
    }
}

#[cfg(test)]
#[path = "kopfnuss_guest_tests.rs"]
mod tests;
