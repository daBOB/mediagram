use std::collections::HashSet;

use rand::SeedableRng;
use rand::rngs::StdRng;

use super::*;
use crate::tap_set_rules::Body;

struct Fake(&'static str, bool);

impl PackSet for Fake {
    fn key(&self) -> String {
        format!("t:{}", self.0)
    }
    fn kids(&self) -> bool {
        self.1
    }
    fn task(&self, _rng: &mut impl rand::Rng) -> Task {
        Task { title: "", line: "", body: Body::Order { items: Vec::new() } }
    }
}

fn pack() -> Vec<Fake> {
    ["a", "b", "c", "d", "e", "f"].map(|name| Fake(name, false)).into()
}

fn names(drawn: &[&Fake]) -> HashSet<&'static str> {
    drawn.iter().map(|set| set.0).collect()
}

fn keys(drawn: &[&Fake]) -> HashSet<String> {
    drawn.iter().map(|set| set.key()).collect()
}

#[test]
fn a_game_gets_different_sets_and_marks_them_played() {
    let (pack, mut used) = (pack(), HashSet::new());
    let drawn = draw(&pack, 3, false, &mut StdRng::seed_from_u64(1), &mut used);
    assert_eq!((drawn.len(), names(&drawn).len()), (3, 3));
    assert_eq!(used, keys(&drawn));
}

#[test]
fn played_sets_come_back_only_when_the_pack_has_run_out() {
    let (pack, mut used, mut rng) = (pack(), HashSet::new(), StdRng::seed_from_u64(2));
    let first = names(&draw(&pack, 3, false, &mut rng, &mut used));
    let second = names(&draw(&pack, 3, false, &mut rng, &mut used));
    assert!(first.is_disjoint(&second));
    let third = draw(&pack, 3, false, &mut rng, &mut used);
    assert_eq!(third.len(), 3);
    assert_eq!(used, keys(&third), "the pack started over, this game's sets excepted");
}

#[test]
fn running_out_forgets_only_this_pack() {
    let (pack, mut rng) = (pack(), StdRng::seed_from_u64(3));
    let mut used = HashSet::from(["lw:x".to_string()]);
    draw(&pack, 6, false, &mut rng, &mut used);
    draw(&pack, 2, false, &mut rng, &mut used);
    assert!(used.contains("lw:x"));
    assert_eq!(used.len(), 3);
}

#[test]
fn kids_mode_never_falls_back_to_unmarked_sets() {
    let pack = [Fake("a", true), Fake("b", false), Fake("c", true), Fake("d", false), Fake("e", false), Fake("f", false)];
    let drawn = draw(&pack, 5, true, &mut StdRng::seed_from_u64(4), &mut HashSet::new());
    assert_eq!(names(&drawn), HashSet::from(["a", "c"]));
}

#[test]
fn a_game_longer_than_the_pack_plays_every_set_once() {
    let pack = pack();
    let drawn = draw(&pack, 9, false, &mut StdRng::seed_from_u64(5), &mut HashSet::new());
    assert_eq!((drawn.len(), names(&drawn).len()), (6, 6));
}

#[test]
fn a_show_set_is_one_set() {
    use std::sync::Arc;
    use crate::factory::Night;
    use crate::game::{GameCtx, ViewCtx};
    use crate::protocol::{GameKind, TvScene};
    use crate::room_seats::Player;
    use crate::titles::TitlePool;
    let mut night = Night::for_test(Arc::new(TitlePool::new(vec![], false)), Arc::new(Vec::new()), Arc::default());
    let mut players = vec![Player::for_test(1, "P1", true)];
    let settings = crate::protocol::LobbySettings { game: GameKind::GleichUndGleich, ..crate::room_settings::initial_settings(false) };
    let game = start_sets(&crate::gleich_und_gleich::SETS, 1, &mut night, &mut GameCtx { now: 0.0, players: &mut players }, &settings);
    let TvScene::TapSet { scene } = game.tv_scene(&ViewCtx { now: 0.0, players: &players, leader: None }) else { panic!() };
    assert_eq!(scene.rounds, 1);
}
