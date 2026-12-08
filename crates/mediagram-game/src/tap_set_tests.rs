use rand::SeedableRng;
use rand::rngs::StdRng;

use super::*;
use crate::ask::HOUSE_GRACE_MS;
use crate::game::{Game, GameCtx};
use crate::protocol::Action;
use crate::protocol::{GameLength, GameSpeed};
use crate::tap_set_rules::Body;
use crate::tap_set_rules::tests::{order, topics};

/// A table that plays a topics set, then an order set.
pub(crate) struct Table {
    pub game: TapSetGame,
    pub players: Vec<Player>,
    pub now: ServerTime,
}

fn fresh(players: &[Player]) -> TapSetGame {
    let tasks = vec![
        Task { title: "Gleich und Gleich", line: "Wohin gehört das?", body: topics() },
        Task { title: "Der Reihe nach", line: "Was war zuerst?", body: order() },
    ];
    TapSetGame::new(TapSetConfig { sets: 2, ..TapSetConfig::default() }, tasks, players, 0.0, StdRng::seed_from_u64(1))
}

impl Table {
    pub fn new(seats: PlayerId) -> Self {
        let players: Vec<Player> = (1..=seats).map(|id| Player::for_test(id, &format!("P{id}"), true)).collect();
        Self { game: fresh(&players), players, now: 0.0 }
    }

    /// A fresh game with the table as it is now, at time 0.
    pub fn restart(&mut self) {
        self.now = 0.0;
        self.game = fresh(&self.players);
    }

    pub fn at(&mut self, now: ServerTime) {
        self.now = now;
        self.game.tick(&mut self.players, now);
    }

    pub fn tap(&mut self, player: PlayerId, step: u8, pick: u8) -> Result<(), ActionError> {
        self.game.tap(player, step, pick)
    }

    /// Taps the whole current set for `player` so that exactly `right` count; 0 taps nothing.
    pub fn finish(&mut self, player: PlayerId, right: u8) {
        let sheet = self.game.sheets[&player].clone();
        let picks: Vec<u8> = match &self.game.task().unwrap().body {
            _ if right == 0 => Vec::new(),
            // the first `right` names shown go under their own topic, the rest under the other
            Body::Topics { names, .. } => {
                let own = |name: u8| names[usize::from(name)].1;
                sheet.order.iter().enumerate().map(|(step, &name)| if step < usize::from(right) { own(name) } else { 1 - own(name) }).collect()
            }
            // the items right..5 in falling order, then 0..right rising
            Body::Order { .. } => {
                (right..5).rev().chain(0..right).map(|rank| sheet.order.iter().position(|&r| r == rank).unwrap() as u8).collect()
            }
        };
        for (step, pick) in picks.into_iter().enumerate() {
            self.tap(player, step as u8, pick).unwrap();
        }
    }

    pub fn connect(&mut self, player: PlayerId, on: bool) {
        let p = self.players.iter_mut().find(|p| p.id == player).unwrap();
        p.conn = on.then_some(u64::from(player));
    }

    /// The player's phone drops out now, as the room records it.
    pub fn leave(&mut self, player: PlayerId) {
        self.connect(player, false);
        let now = self.now;
        self.players.iter_mut().find(|p| p.id == player).unwrap().left_at = Some(now);
    }

    /// The clock runs to the stage's own end.
    fn step(&mut self) {
        let next = match self.game.stage {
            Stage::Announce { opens_at } => opens_at,
            Stage::Play { closes_at, .. } => closes_at,
            Stage::Solution { ends_at } => ends_at,
            Stage::Scores { next_at, .. } => next_at,
            Stage::Final => panic!("the game is over"),
        };
        self.at(next);
    }

    /// The clock runs to the moment the next set's play opens.
    pub fn next_set(&mut self) {
        let next = self.game.index + 1;
        while !(self.game.index == next && matches!(self.game.stage, Stage::Play { .. })) {
            self.step();
        }
    }

    /// The clock runs until the game is over.
    pub fn play_out(&mut self) {
        while self.game.stage != Stage::Final {
            self.step();
        }
    }

    /// The players' scores in seat order.
    pub fn scores(&self) -> Vec<i32> {
        self.players.iter().map(|p| p.score).collect()
    }
}

#[test]
fn a_set_is_announced_played_for_45_seconds_then_solved() {
    let mut t = Table::new(3);
    assert_eq!(t.game.stage, Stage::Announce { opens_at: 4_000.0 });
    assert_eq!(t.tap(1, 0, 0), Err(ActionError::Ignored));
    t.at(4_000.0);
    assert_eq!(t.game.stage, Stage::Play { opens_at: 4_000.0, closes_at: 49_000.0 });
    t.at(48_999.0);
    assert!(matches!(t.game.stage, Stage::Play { .. }));
    t.at(49_000.0);
    assert_eq!(t.game.stage, Stage::Solution { ends_at: 55_000.0 });
    assert_eq!(t.tap(1, 0, 0), Err(ActionError::Ignored)); // late taps are dropped without a message
}

#[test]
fn the_set_closes_early_once_every_connected_player_is_done() {
    let mut t = Table::new(3);
    t.at(4_000.0);
    t.connect(3, false);
    t.finish(1, 8);
    t.at(9_000.0);
    assert!(matches!(t.game.stage, Stage::Play { .. }));
    t.finish(2, 8);
    t.at(10_000.0);
    assert_eq!(t.game.stage, Stage::Solution { ends_at: 16_000.0 });
}

#[test]
fn a_second_tap_for_the_same_step_is_ignored() {
    let mut t = Table::new(1);
    t.at(4_000.0);
    assert_eq!([t.tap(1, 0, 0), t.tap(1, 0, 1)], [Ok(()), Err(ActionError::Ignored)]);
    assert_eq!(t.game.sheets[&1].taps, [0]);
}

#[test]
fn a_player_who_drops_and_returns_keeps_their_taps() {
    let mut t = Table::new(2);
    t.at(4_000.0);
    for step in 0..3 {
        t.tap(1, step, 0).unwrap();
    }
    t.connect(1, false);
    t.at(5_000.0);
    t.connect(1, true);
    assert_eq!(t.tap(1, 3, 1), Ok(()));
    assert_eq!(t.game.sheets[&1].taps.len(), 4);
}

#[test]
fn scores_count_row_by_row_fewest_right_first_then_the_next_set_is_announced() {
    let mut t = Table::new(3);
    t.at(4_000.0);
    t.finish(1, 5);
    t.finish(2, 2);
    t.finish(3, 2);
    t.at(10_000.0);
    assert_eq!(t.scores(), [0, 0, 0]);
    t.at(16_000.0);
    assert_eq!((t.game.stage, t.scores()), (Stage::Scores { shown: 1, next_at: 17_500.0 }, vec![0, 250, 0]));
    t.at(17_500.0);
    assert_eq!(t.scores(), [0, 250, 250]);
    t.at(19_000.0);
    assert_eq!((t.game.stage, t.scores()), (Stage::Scores { shown: 3, next_at: 23_000.0 }, vec![625, 250, 250]));
    t.at(23_000.0);
    assert_eq!((t.game.index, t.game.stage), (1, Stage::Announce { opens_at: 27_000.0 }));
}

#[test]
fn the_last_set_ends_the_game() {
    let mut t = Table::new(1);
    t.play_out();
    assert_eq!(t.game.stage, Stage::Final);
    assert_eq!(t.tap(1, 0, 0), Err(ActionError::Ignored));
}

#[test]
fn a_player_who_joins_mid_set_sits_it_out_and_plays_the_next() {
    let mut t = Table::new(2);
    t.connect(2, false);
    t.restart(); // announced with only player 1 at the table
    t.at(4_000.0);
    t.connect(2, true);
    assert_eq!(t.tap(2, 0, 0), Err(ActionError::Ignored));
    t.next_set();
    assert_eq!(t.tap(2, 0, 0), Ok(()));
}

#[test]
fn a_set_nobody_plays_runs_through() {
    let mut t = Table::new(1);
    t.connect(1, false);
    t.restart();
    t.play_out();
    assert_eq!((t.game.stage, t.scores()), (Stage::Final, vec![0]));
}

#[test]
fn a_game_without_sets_is_over_at_once() {
    let players = [Player::for_test(1, "P1", true)];
    let game = TapSetGame::new(TapSetConfig::default(), Vec::new(), &players, 0.0, StdRng::seed_from_u64(1));
    assert_eq!(game.stage, Stage::Final);
}

#[test]
fn length_gives_three_five_or_eight_sets_and_tempo_stretches_only_the_play_time() {
    let cfg = TapSetConfig::default;
    assert_eq!([GameLength::Short, GameLength::Normal, GameLength::Long].map(|l| cfg().sized(l).sets), [3, 5, 8]);
    assert_eq!([GameSpeed::Relaxed, GameSpeed::Normal, GameSpeed::Speedrun].map(|s| cfg().at(s).play_ms), [90_000.0, 45_000.0, 22_500.0]);
    assert_eq!(cfg().at(GameSpeed::Relaxed).announce_ms, 4_000.0);
}

#[test]
fn the_game_takes_set_taps_and_ranks_by_points_at_the_end() {
    let mut t = Table::new(2);
    t.at(4_000.0);
    let mut ctx = GameCtx { now: t.now, players: &mut t.players };
    assert_eq!(t.game.on_action(&mut ctx, 1, &Action::SetTap { step: 0, pick: 0 }), Ok(()));
    assert_eq!(t.game.on_action(&mut ctx, 1, &Action::Choose { index: 0, at: 0.0 }), Err(ActionError::Ignored));
    assert!(t.game.ranking(&t.players).is_none());
    t.play_out();
    assert_eq!(t.game.ranking(&t.players).map(|r| r.places.len()), Some(2));
}

#[test]
fn a_phone_that_drops_out_for_a_moment_still_holds_the_set_open() {
    let mut t = Table::new(2);
    t.at(4_000.0);
    t.finish(1, 8);
    t.at(10_000.0);
    t.leave(2);
    t.at(10_100.0);
    assert!(matches!(t.game.stage, Stage::Play { .. }), "a blip ended the set: {:?}", t.game.stage);
    t.connect(2, true);
    assert_eq!(t.tap(2, 0, 0), Ok(()));
    // Gone for longer than the house waits anywhere: the others need not wait for a sleeping phone.
    t.at(12_000.0);
    t.leave(2);
    t.at(12_000.0 + HOUSE_GRACE_MS);
    assert_eq!(t.game.stage, Stage::Solution { ends_at: 12_000.0 + HOUSE_GRACE_MS + 6_000.0 });
}

#[test]
fn a_phone_that_wakes_during_the_announce_plays_the_set() {
    let mut t = Table::new(2);
    t.connect(2, false);
    t.restart(); // announced with only player 1 at the table
    t.connect(2, true);
    t.at(2_000.0);
    t.at(4_000.0);
    assert_eq!(t.tap(2, 0, 0), Ok(()));
}
