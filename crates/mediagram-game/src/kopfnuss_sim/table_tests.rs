use super::*;
use crate::protocol::TvScene;

#[test]
fn three_phones_start_kopfnuss_and_reach_its_first_step() {
    let mut t = Table::new(&Material::bundled(), 1, false);
    let seats: Vec<usize> = ["Ana", "Ben", "Cem"].into_iter().map(|n| t.join(n)).collect();
    t.start_kopfnuss(seats[0], Default::default());
    t.step(1_000.0);
    let scene = t.tv().map(|v| v.scene);
    assert!(matches!(scene, Some(TvScene::Kopfnuss { .. })), "{scene:?}");
    assert!(seats.iter().all(|&s| t.phone(s).is_some()), "every phone has a screen");
}

#[test]
fn a_phone_that_leaves_comes_back_as_the_same_player() {
    let mut t = Table::new(&Material::bundled(), 1, false);
    let ana = t.join("Ana");
    let before = t.phone(ana).map(|v| v.me.id);
    t.leave(ana);
    assert!(t.phone(ana).is_none(), "a phone that left sees nothing");
    t.rejoin(ana);
    assert_eq!(t.phone(ana).map(|v| v.me.id), before);
}
