use super::*;
use crate::protocol::{PadKind, PhoneScreen};

fn players(n: u8) -> Vec<Player> {
    (0..n).map(|i| Player::for_test(i, ["Ana", "Bo", "Cem"][usize::from(i)], true)).collect()
}

fn view(ps: &[Player]) -> ViewCtx<'_> {
    ViewCtx { now: 0.0, players: ps, leader: Some(0) }
}

#[test]
fn probe_shows_every_phone_the_stick() {
    let ps = players(3);
    let g = SpielwieseGame::new(&ps, 0.0);
    for p in &ps {
        let PhoneScreen::Pad { pad, calibrate, .. } = g.phone_screen(&view(&ps), p.id) else { panic!("not a pad") };
        assert_eq!((pad, calibrate), (PadKind::Stick, false));
    }
}

#[test]
fn probe_takes_pads() {
    let ps = players(2);
    assert!(SpielwieseGame::new(&ps, 0.0).takes_pads());
}

#[test]
fn probe_has_no_ranking_and_does_not_act() {
    let mut ps = players(2);
    let mut g = SpielwieseGame::new(&ps, 0.0);
    assert!(g.ranking(&ps).is_none());
    assert!(g.on_action(&mut GameCtx { now: 0.0, players: &mut ps }, 0, &Action::BackToLobby).is_err());
}
