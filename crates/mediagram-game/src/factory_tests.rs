use std::sync::Arc;

use super::*;
use crate::general::general_pack;

#[test]
fn a_cloned_night_shares_what_was_shown_and_asked() {
    let night = Night::for_test(Arc::new(TitlePool::new(vec![], false)), Arc::new(general_pack()), Arc::default());
    let copy = night.clone();
    copy.shown.lock().unwrap().insert("B0TEST".into());
    copy.history().insert("eine Frage".into());
    assert!(night.shown.lock().unwrap().contains("B0TEST"));
    assert!(night.history().contains("eine Frage"));
}

fn seeded(seed: Option<u64>) -> Night {
    Night { seed, ..Night::for_test(Arc::new(TitlePool::new(vec![], false)), Arc::new(general_pack()), Arc::default()) }
}

#[test]
fn a_seeded_night_draws_the_same_sequence() {
    use rand::Rng;
    let draws = |n: &Night| (0..3).map(|_| n.rng().random::<u64>()).collect::<Vec<_>>();
    let (a, b, c) = (seeded(Some(7)), seeded(Some(7)), seeded(Some(8)));
    assert_eq!(draws(&a), draws(&b));
    assert_ne!(draws(&seeded(Some(7))), draws(&c));
    let first = draws(&seeded(Some(7)));
    assert_ne!(first[0], first[1], "each draw of a night is its own");
}

#[test]
fn an_unseeded_night_draws_as_before() {
    use rand::Rng;
    let (a, b) = (seeded(None), seeded(None));
    assert_ne!(a.rng().random::<u64>(), b.rng().random::<u64>());
}

#[test]
fn a_seeded_night_starts_im_bilde_with_the_same_pictures() {
    use crate::game::{GameCtx, ViewCtx};
    use crate::protocol::GameKind;
    use crate::room_seats::Player;
    let settings = LobbySettings { game: GameKind::ImBilde, ..crate::room_settings::initial_settings(false) };
    let scene = |night: &mut Night| {
        let mut players = vec![Player::for_test(1, "Ana", true)];
        let game = (crate::im_bilde::ENTRY.start)(night, &mut GameCtx { now: 0.0, players: &mut players }, &settings);
        format!("{:?}", game.tv_scene(&ViewCtx { now: 0.0, players: &players, leader: None }))
    };
    assert_eq!(scene(&mut seeded(Some(3))), scene(&mut seeded(Some(3))));
}
