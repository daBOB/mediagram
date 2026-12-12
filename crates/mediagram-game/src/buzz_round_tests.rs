use super::*;
use crate::protocol::{GameLength, GameSpeed};

pub(crate) fn picture(key: &str, answer: &str) -> Picture {
    Picture {
        image: format!("/fragen/{key}.webp"),
        ask: "Welcher Begriff steckt im Bild?".into(),
        category: None,
        answer: answer.into(),
        also: Vec::new(),
    }
}

/// Three players at a table with two pictures; the first showed a beat ago, so its buzzers open at 0.
pub(crate) struct Table {
    pub game: BuzzRoundGame,
    pub players: Vec<Player>,
    pub now: ServerTime,
}

impl Table {
    pub fn new() -> Self {
        let players: Vec<Player> = (1..=3).map(|id| Player::for_test(id, &format!("P{id}"), true)).collect();
        let pictures = vec![picture("a", "Mitgift"), picture("b", "Papier ist geduldig.")];
        let beat = BuzzRoundConfig::default().gap_ms;
        let game = BuzzRoundGame::new(BuzzRoundConfig::default(), "Eulenspiegel", pictures, &players, -beat);
        Self { game, players, now: 0.0 }
    }

    pub fn at(&mut self, now: ServerTime) {
        self.now = now;
        self.game.tick(&mut self.players, now);
    }

    pub fn tap(&mut self, player: PlayerId, index: u8) -> Result<(), ActionError> {
        self.game.tap(&mut self.players, player, index, self.now)
    }

    pub fn score(&self, player: PlayerId) -> i32 {
        self.players.iter().find(|p| p.id == player).unwrap().score
    }

    /// The clock runs until the stage changes from `Solution` to the next picture or the end.
    pub fn after_solution(&mut self) {
        let Stage::Solution { ends_at, .. } = self.game.stage else { panic!("no solution: {:?}", self.game.stage) };
        self.at(ends_at);
    }
}

#[test]
fn the_first_buzz_takes_the_floor_and_a_second_is_ignored() {
    let mut t = Table::new();
    t.at(1_000.0);
    assert_eq!(t.tap(1, 0), Ok(()));
    assert_eq!(t.game.stage, Stage::Floor { player: 1, since: 1_000.0 });
    assert_eq!(t.tap(2, 0), Err(ActionError::Ignored));
}

#[test]
fn a_buzz_cannot_be_judged_before_the_solution_is_on_the_phone() {
    let mut t = Table::new();
    t.at(1_000.0);
    t.tap(1, 0).unwrap();
    t.at(3_999.0);
    assert_eq!(t.tap(1, 0), Err(ActionError::Ignored));
    t.at(4_000.0);
    assert_eq!(t.tap(1, 0), Ok(()));
    assert_eq!(t.score(1), 1000);
}

#[test]
fn right_pays_1000_and_ends_the_picture() {
    let mut t = Table::new();
    t.tap(1, 0).unwrap();
    t.at(3_000.0);
    t.tap(1, 0).unwrap();
    assert_eq!(t.score(1), 1000);
    assert_eq!(t.game.stage, Stage::Solution { winner: Some(1), ends_at: 9_000.0 });
}

#[test]
fn wrong_is_out_and_the_buzzers_open_again_for_the_others() {
    let mut t = Table::new();
    t.tap(1, 0).unwrap();
    t.at(3_000.0);
    t.tap(1, 1).unwrap();
    assert_eq!(t.game.out, BTreeSet::from([1]));
    assert_eq!(t.game.stage, Stage::Open { opens_at: 4_000.0, closes_at: 34_000.0 });
    t.at(4_000.0);
    assert_eq!(t.tap(1, 0), Err(ActionError::Ignored));
    assert_eq!(t.tap(2, 0), Ok(()));
    assert_eq!(t.score(1), 0);
}

#[test]
fn when_everyone_is_out_or_has_passed_the_solution_shows() {
    let mut t = Table::new();
    t.tap(1, 1).unwrap();
    for (player, now) in [(2, 1_000.0), (3, 5_000.0)] {
        t.at(now);
        t.tap(player, 0).unwrap();
        t.at(now + 3_000.0);
        t.tap(player, 1).unwrap();
    }
    assert_eq!(t.game.stage, Stage::Solution { winner: None, ends_at: 14_000.0 });
}

#[test]
fn thirty_seconds_without_a_buzz_show_the_solution() {
    let mut t = Table::new();
    t.at(29_999.0);
    assert!(matches!(t.game.stage, Stage::Open { .. }));
    t.at(30_000.0);
    assert_eq!(t.game.stage, Stage::Solution { winner: None, ends_at: 36_000.0 });
}

#[test]
fn an_answerer_who_never_judges_counts_as_wrong() {
    let mut t = Table::new();
    t.tap(1, 0).unwrap();
    t.at(17_999.0);
    assert!(matches!(t.game.stage, Stage::Floor { .. }));
    t.at(18_000.0);
    assert_eq!(t.game.out, BTreeSet::from([1]));
    assert!(matches!(t.game.stage, Stage::Open { .. }));
}

#[test]
fn after_the_last_picture_the_game_ranks_by_points() {
    let mut t = Table::new();
    t.tap(2, 0).unwrap();
    t.at(3_000.0);
    t.tap(2, 0).unwrap();
    t.after_solution();
    assert_eq!((t.game.index, t.game.out.len()), (1, 0));
    assert!(t.game.final_ranking(&t.players).is_none());
    t.at(t.now + t.game.cfg.gap_ms + 30_000.0);
    t.after_solution();
    assert_eq!(t.game.stage, Stage::Final);
    let ranking = t.game.final_ranking(&t.players).unwrap();
    assert_eq!((ranking.places.len(), ranking.place_of(2)), (3, Some(1)));
}

#[test]
fn a_finger_drumming_through_the_solution_meets_the_early_lock_on_the_next_picture() {
    let mut t = Table::new();
    t.tap(1, 0).unwrap();
    t.at(3_000.0);
    t.tap(1, 0).unwrap();
    t.after_solution();
    let Stage::Open { opens_at, .. } = t.game.stage else { panic!("{:?}", t.game.stage) };
    assert_eq!(opens_at, t.now + 1_000.0, "the buzzers open a beat after the picture shows");
    for drum in [300.0, 600.0, 900.0, 1_200.0] {
        t.at(opens_at - 1_000.0 + drum);
        assert_eq!(t.tap(2, 0), Err(ActionError::Ignored));
    }
    assert_eq!(t.tap(3, 0), Ok(()), "a clean press after the opening takes the floor");
}

#[test]
fn a_game_without_pictures_is_over_at_once() {
    let players = [Player::for_test(1, "P1", true)];
    let game = BuzzRoundGame::new(BuzzRoundConfig::default(), "Im Bilde", Vec::new(), &players, 0.0);
    assert_eq!(game.stage, Stage::Final);
}

#[test]
fn length_and_tempo() {
    let cfg = BuzzRoundConfig::default;
    assert_eq!([GameLength::Short, GameLength::Normal, GameLength::Long].map(|l| cfg().sized(l).pictures), [3, 5, 8]);
    assert_eq!(cfg().at(GameSpeed::Relaxed).idle_ms, 60_000.0);
    assert_eq!(cfg().at(GameSpeed::Relaxed).reveal_ms, 3_000.0);
}
