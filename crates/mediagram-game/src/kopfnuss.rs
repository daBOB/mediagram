//! Kopfnuss: the show. It walks the steps of `kopfnuss_show::SHOW`: question rounds where players vote
//! the category and throw power plays at each other's phones before every question, the other games as guest
//! rounds, and Gipfelsturm's hill at the end. The questions run in a contained buzzer `Quiz` (its timing, fair
//! taps and scoring); Kopfnuss adds the votes and power plays.

use std::collections::{BTreeMap, BTreeSet};

use rand::rngs::StdRng;

use crate::factory::Night;
use crate::game::{ActionError, Game, GameCtx, ViewCtx};
use crate::kopfnuss_hill::Hill;
use crate::kopfnuss_hot_seat::HotSeat;
use crate::kopfnuss_config::KopfnussConfig;
use crate::kopfnuss_guest::Guest;
use crate::kopfnuss_picks::{Sheet, Step};
use crate::kopfnuss_power::Landed;
use crate::kopfnuss_supply::QuestionSupply;
use crate::protocol::{
    Action, BoardAct, BoardScreen, Buzz, DrawOp, LobbySettings, PhoneScreen, PlayerId, PowerPlay, Ranking, PowerHit, ServerTime, ShowRow,
    TvScene,
};
use crate::quiz::Quiz;
use crate::room_seats::Player;

pub(crate) use crate::kopfnuss_stage::Stage;

pub struct KopfnussGame {
    pub(crate) cfg: KopfnussConfig,
    pub(crate) supply: QuestionSupply,
    pub(crate) rng: StdRng,
    /// What the guest rounds are started from.
    pub(crate) night: Night,
    /// The lobby's settings the show was started with; a guest round takes its tempo.
    pub(crate) settings: LobbySettings,
    /// The show's step, an index into `SHOW`.
    pub(crate) step: usize,
    /// Questions asked in this step so far.
    pub(crate) asked: u8,
    pub(crate) stage: Stage,
    pub(crate) categories: Vec<String>,
    pub(crate) sheets: BTreeMap<PlayerId, Sheet>,
    pub(crate) votes: Vec<u8>,
    pub(crate) chosen: u8,
    pub(crate) hits: Vec<PowerHit>,
    /// What works on each phone during this vote's question, after cancels.
    pub(crate) landed: Landed,
    pub(crate) quiz: Option<Quiz>,
    /// The film or series the current insider question is about.
    pub(crate) from: Option<String>,
    pub(crate) hill: Option<Hill>,
    pub(crate) hot_seat: Option<HotSeat>,
    pub(crate) order: Vec<PlayerId>,
    /// The guest round that runs, while one does.
    pub(crate) guest: Option<Guest>,
    /// The standings after the last guest round.
    pub(crate) rows: Vec<ShowRow>,
    /// Why the current step falls out.
    pub(crate) skip_reason: String,
    /// Whether the drawing board is connected, as the room last said.
    pub(crate) board_present: bool,
    /// The power plays each player holds, three at most: one is dealt when a quiz round opens, one may be
    /// thrown at each vote, and what is left is thrown on Gipfelsturm's hill.
    pub(crate) bag: BTreeMap<PlayerId, Vec<PowerPlay>>,
    /// Who has answered the current practice item.
    pub(crate) practiced: BTreeSet<PlayerId>,
    /// Who has tapped "Verstanden" on the current announcement.
    pub(crate) understood: BTreeSet<PlayerId>,
    /// Closings of the admin's points book: a paid-out guest round, the hill's head start.
    pub(crate) booked: Vec<crate::points_book::Booked>,
}

impl Game for KopfnussGame {
    fn on_action(&mut self, ctx: &mut GameCtx, player: PlayerId, action: &Action) -> Result<(), ActionError> {
        if let (Stage::Guest, Some(guest)) = (self.stage, self.guest.as_mut()) {
            return guest.game.on_action(ctx, player, action);
        }
        if let Action::Estimate { hundredths } = action {
            return self.typed(player, *hundredths, ctx.now);
        }
        let Action::Choose { index, .. } = *action else { return Err(ActionError::Ignored) };
        match self.stage {
            Stage::Pick { .. } => {
                let (offered, gap, early) = (self.categories.len(), self.cfg.next_gap_ms, self.cfg.quiz.early_tolerance_ms);
                let sheet = self.sheets.get_mut(&player).ok_or(ActionError::Ignored)?;
                sheet.tap(index, offered, ctx.now, gap, early).then_some(()).ok_or(ActionError::Ignored)
            }
            // A player whose buttons burnt down has no answer left, past the same tolerance as an early tap.
            Stage::Question if self.burns_at(player).is_some_and(|b| ctx.now > b + self.cfg.quiz.early_tolerance_ms) => {
                Err(ActionError::Ignored)
            }
            Stage::Question => self.quiz.as_mut().map_or(Err(ActionError::Ignored), |q| q.on_action(ctx, player, action)),
            Stage::Hill => self.hill.as_mut().map_or(Err(ActionError::Ignored), |h| h.tap(player, index, ctx.now)),
            Stage::HotSeat => self.hot_seat_tap(player, index, ctx.now),
            Stage::Practice { ends_at, .. } => self.practice_tap(player, ctx.now, ends_at),
            Stage::Announce { .. } => {
                self.understood.insert(player);
                Ok(())
            }
            _ => Err(ActionError::Ignored),
        }
    }

    fn on_tick(&mut self, ctx: &mut GameCtx) {
        let now = ctx.now;
        match self.stage {
            Stage::Bumper { ends_at, .. } if now >= ends_at => self.leave_bumper(ctx.players, now),
            Stage::Announce { at_least, ends_at, practice } => {
                let all = ctx.players.iter().filter(|p| p.connected()).all(|p| self.understood.contains(&p.id));
                if practice && (now >= ends_at || (now >= at_least && all)) {
                    self.start_practice(0, now);
                } else if now >= ends_at || (now >= at_least && all) {
                    self.enter_step(ctx.players, now);
                }
            }
            Stage::Pick { closes_at } => {
                let all_done = ctx.players.iter().filter(|p| p.connected()).all(|p| self.sheets.get(&p.id).is_none_or(|s| s.step() == Step::Done));
                if now >= closes_at || all_done {
                    self.resolve(ctx.players, now);
                }
            }
            Stage::Resolve { ends_at } if now >= ends_at => self.start_question(ctx.players, now),
            Stage::Question => {
                // Burnt only once a late tap could no longer count either, so the question does not end under it.
                let late = self.cfg.quiz.early_tolerance_ms;
                let burnt: Vec<_> = ctx.players.iter().map(|p| p.id).filter(|&p| self.burns_at(p).is_some_and(|b| now > b + late)).collect();
                let Some(quiz) = self.quiz.as_mut() else { return };
                burnt.into_iter().for_each(|p| quiz.burn(p));
                quiz.on_tick(ctx);
                if quiz.ranking(ctx.players).is_some() {
                    self.end_question(ctx.players, now);
                }
            }
            Stage::Hill => self.hill_tick(ctx.players, now),
            Stage::HotSeat => self.hot_seat_tick(ctx.players, now),
            Stage::Guest => self.guest_tick(ctx),
            Stage::Standings { ends_at } | Stage::Skipped { ends_at } if now >= ends_at => self.next_step(ctx.players, now),
            Stage::Practice { index, ends_at } => self.practice_tick(ctx.players, now, index, ends_at),
            Stage::Summit { ends_at } if now >= ends_at => self.stage = Stage::Final,
            _ => {}
        }
    }

    fn phone_screen(&self, view: &ViewCtx, player: PlayerId) -> PhoneScreen {
        self.phone_view(view, player)
    }

    fn tv_scene(&self, view: &ViewCtx) -> TvScene {
        self.tv_view(view)
    }

    fn ranking(&self, _players: &[Player]) -> Option<Ranking> {
        (self.stage == Stage::Final).then(|| Ranking::in_order(self.order.iter().copied()).without_points())
    }

    // During a guest round the guest answers for itself: who it seats, the drawing board, the buzz.
    // Who joins during it plays from the next step on, so a guest seats at most who was there.
    fn seats(&self) -> Option<Vec<PlayerId>> {
        self.guest.as_ref().map(|g| g.game.seats().unwrap_or_else(|| g.before.keys().copied().collect()))
    }

    fn on_board(&mut self, ctx: &mut GameCtx, act: &BoardAct) -> Result<(), ActionError> {
        self.guest.as_mut().map_or(Err(ActionError::Ignored), |g| g.game.on_board(ctx, act))
    }

    fn on_board_presence(&mut self, now: ServerTime, present: bool) {
        self.board_presence(now, present);
    }

    fn board_screen(&self, view: &ViewCtx) -> BoardScreen {
        match &self.guest {
            Some(g) => g.game.board_screen(view),
            None => BoardScreen::Wait { title: "Zeichenbrett".into(), text: Some("Gerade läuft ein anderes Spiel.".into()), can_leave: true },
        }
    }

    fn drawing(&self) -> Option<(u32, &[DrawOp])> {
        self.guest.as_ref().and_then(|g| g.game.drawing())
    }

    fn take_booked(&mut self) -> Vec<crate::points_book::Booked> {
        let inner = self.quiz.as_mut().map(Game::take_booked).into_iter().chain(self.guest.as_mut().map(|g| g.game.take_booked()));
        std::mem::take(&mut self.booked).into_iter().chain(inner.flatten()).collect()
    }

    fn sim_answer(&self, view: &ViewCtx, player: PlayerId) -> Option<crate::sim_answer::SimAnswer> {
        self.answer_for_sim(view, player)
    }

    fn phone_bag(&self, player: PlayerId) -> Vec<PowerPlay> {
        self.held(player)
    }

    fn hides_points(&self) -> bool {
        matches!(self.stage, Stage::Hill | Stage::Summit { .. } | Stage::Final) || self.on_hill()
    }

    fn grip_points(&self, player: PlayerId) -> Option<i32> {
        self.guest.as_ref().and_then(|g| g.before.get(&player).copied())
    }

    fn phone_buzz(&self, view: &ViewCtx, player: PlayerId) -> Option<Buzz> {
        self.guest.as_ref().and_then(|g| g.game.phone_buzz(view, player))
    }
}

#[cfg(test)]
#[path = "kopfnuss_tests.rs"]
pub(crate) mod tests;
