use crate::game::{Game, GameCtx};
use crate::kopfnuss::Stage;
use crate::kopfnuss::tests::{phone, run_until, scene, show_at, tap, tick, trio};
use crate::kopfnuss_show::{SHOW, StepKind};
use crate::protocol::{Action, HotSeatMoment, KopfnussStage, PhoneScreen};

/// The Hot Seat's step in the show.
fn step() -> usize {
    SHOW.iter().position(|s| s.kind == StepKind::HotSeat).expect("the show has a Hot Seat")
}

#[test]
fn the_hot_seat_sits_between_letztes_wort_and_preisfrage() {
    assert_eq!((SHOW[step() - 1].title, SHOW[step()].title, SHOW[step() + 1].title), ("Letztes Wort", "Hot Seat", "Preisfrage"));
    assert_eq!(SHOW[step()].film, "hot-seat");
}

#[test]
fn after_its_film_the_hot_seat_opens_with_the_bets_on_the_first_seat() {
    let mut players = trio();
    (players[0].score, players[1].score, players[2].score) = (900, 300, 600);
    let mut g = show_at(step(), &mut players, 9, 6200.0);
    tick(&mut g, &mut players, 6200.0);
    // the announcement first, as for every step: the host's word and how the Hot Seat goes
    let Stage::Announce { at_least, .. } = g.stage else { panic!("{:?}", g.stage) };
    (0..3).for_each(|p| tap(&mut g, &mut players, 6250.0, p, 0).unwrap());
    tick(&mut g, &mut players, at_least);
    assert_eq!(g.stage, Stage::HotSeat);
    let s = scene(&g, &players);
    let KopfnussStage::HotSeat { scene: hot } = s.stage else { panic!("{:?}", s.stage) };
    // the last place sits first
    assert_eq!((hot.seat, hot.index, hot.of), (1, 1, 3));
    assert!(matches!(hot.moment, HotSeatMoment::Bets { .. }));
    assert!(matches!(phone(&g, &players, 1), PhoneScreen::Wait { ref title, .. } if title == "Du sitzt auf dem Hot Seat"));
    assert!(matches!(phone(&g, &players, 0), PhoneScreen::Choice { .. }));
    assert_eq!(tap(&mut g, &mut players, at_least + 100.0, 0, 3), Ok(()));
}

#[test]
fn after_the_last_seat_the_standings_show_what_the_round_brought_and_the_show_goes_on() {
    let mut players = trio();
    (players[0].score, players[1].score, players[2].score) = (900, 300, 600);
    let mut g = show_at(step(), &mut players, 9, 0.0);
    assert_eq!(g.stage, Stage::HotSeat);
    // Ana bets 100 on "0 bis 2" for the first seat; nobody answers anything all round
    tap(&mut g, &mut players, 100.0, 0, 0).unwrap();
    g.on_action(&mut GameCtx { now: 2000.0, players: &mut players }, 0, &Action::Estimate { hundredths: 100 * 100 }).unwrap();
    let now = run_until(&mut g, &mut players, 2000.0, |g| g.stage != Stage::HotSeat);
    assert!(matches!(g.stage, Stage::Standings { .. }), "{:?}", g.stage);
    assert_eq!(players[0].score, 1000);
    assert_eq!(g.rows.iter().map(|r| (r.player, r.place, r.gained, r.total)).collect::<Vec<_>>(), vec![(0, None, 100, 1000), (2, None, 0, 600), (1, None, 0, 300)]);
    assert!(matches!(phone(&g, &players, 0), PhoneScreen::Wait { ref text, .. } if text.as_deref() == Some("+100 · 1000 Punkte")));
    run_until(&mut g, &mut players, now, |g| !matches!(g.stage, Stage::Standings { .. }));
    assert_eq!(SHOW[g.step].title, "Preisfrage");
}
