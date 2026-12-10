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

#[test]
fn a_phone_that_comes_back_keeps_its_one_seat() {
    let mut t = Table::new(&Material::bundled(), 1, false);
    let ana = t.join("Ana");
    t.join("Ben");
    for _ in 0..3 {
        t.leave(ana);
        t.rejoin(ana);
    }
    assert_eq!(t.phones.len(), 2, "no seat appears for a phone that came back");
    t.leave(ana);
    assert!((0..t.phones.len()).all(|s| !t.phones[s].here || t.phone(s).is_some()), "every phone still here has a screen");
}

#[test]
fn a_show_that_never_starts_is_stuck_not_endless() {
    let mut t = Table::new(&Material::bundled(), 1, false);
    t.join("Ana");
    let mut watch = super::super::watch::Watch::default();
    assert_eq!(watch.observe(&t, 0.0), None);
    let end = watch.observe(&t, 6.0 * 3_600_000.0);
    assert!(matches!(end, Some(crate::kopfnuss_sim::End::Stuck { .. })), "{end:?}");
}
