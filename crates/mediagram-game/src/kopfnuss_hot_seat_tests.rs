use std::sync::Arc;

use rand::SeedableRng;

use super::*;
use crate::game::ViewCtx;
use crate::protocol::{HotSeatMoment, PhoneScreen};

fn q(category: &str, n: usize) -> Question {
    Question { category: category.into(), text: format!("{category} {n}?"), correct: "ja".into(), wrong: ["a".into(), "b".into(), "c".into()], image: None }
}

fn supply(per: usize) -> QuestionSupply {
    let pack = ["Sport", "Musik", "Alltag"].iter().flat_map(|c| (0..per).map(move |n| q(c, n))).collect();
    QuestionSupply::new(Arc::new(pack), vec![], Arc::default(), 0)
}

/// Ana leads with 2000, Ben has 600, Cem 150.
fn table() -> Vec<Player> {
    let mut players = vec![Player::for_test(0, "Ana", true), Player::for_test(1, "Ben", true), Player::for_test(2, "Cem", true)];
    (players[0].score, players[1].score, players[2].score) = (2000, 600, 150);
    players
}

struct Round {
    hot: HotSeat,
    players: Vec<Player>,
    supply: QuestionSupply,
    rng: StdRng,
}

fn round(per: usize) -> Round {
    let players = table();
    let cats = vec!["Sport".to_string(), "Musik".to_string(), "Alltag".to_string()];
    Round { hot: HotSeat::new(HotSeatConfig::default(), &players, cats, 0.0), players, supply: supply(per), rng: StdRng::seed_from_u64(7) }
}

impl Round {
    fn tap(&mut self, now: f64, player: PlayerId, index: u8) -> Result<(), ActionError> {
        self.hot.tap(player, index, now, &mut self.supply, &mut self.rng)
    }
    fn tick(&mut self, now: f64) {
        self.hot.tick(&mut self.players, now, &mut self.supply, &mut self.rng);
    }
    /// `player` types `points` as their stake and sends it at `now`.
    fn stake(&mut self, now: f64, player: PlayerId, points: u32) -> Result<(), ActionError> {
        self.hot.stake(player, points * 100, now)
    }
    /// The seat answers its open question right or wrong at `now`.
    fn answer(&mut self, now: f64, right: bool) {
        let asked = self.hot.asked.last().unwrap();
        let index = asked.options.iter().position(|o| (o == "ja") == right).unwrap() as u8;
        let seat = self.hot.seat().unwrap();
        self.tap(now, seat, index).unwrap();
    }
    fn phone(&self, player: PlayerId) -> PhoneScreen {
        self.hot.phone(&ViewCtx { now: 0.0, players: &self.players, leader: None }, player)
    }
}

#[test]
fn the_last_place_sits_first_and_the_leader_last() {
    let r = round(12);
    assert_eq!(r.hot.order, vec![2, 1, 0]);
    assert_eq!((r.hot.seat(), r.hot.category()), (Some(2), "Sport"));
    assert_eq!(r.hot.moment, Moment::Bets { closes_at: 20_000.0 });
    // the seat does not bet on itself
    assert_eq!(r.hot.bets.keys().copied().collect::<Vec<_>>(), vec![0, 1]);
}

#[test]
fn a_stake_is_any_whole_amount_up_to_the_points_the_player_has() {
    let mut r = round(12);
    // Ben has 600
    r.tap(1000.0, 1, 0).unwrap();
    assert_eq!(r.stake(2600.0, 1, 0), Err(ActionError::Ignored), "nothing is no stake");
    assert_eq!(r.stake(2600.0, 1, 601), Err(ActionError::Ignored), "more than he has");
    // 37,50 on the number pad: parts of a point are dropped
    assert_eq!(r.hot.stake(1, 3750, 2600.0), Ok(()));
    assert_eq!(r.hot.bets[&1].stake, Some(37));
    // everything is an amount like any other
    r.tap(1000.0, 0, 3).unwrap();
    assert_eq!(r.stake(2600.0, 0, 2000), Ok(()));
    // without points there is nothing to stake, and the betting does not wait for that player
    assert!(Bet { max: 0, ..Bet::default() }.done());
}

#[test]
fn a_bet_is_a_range_tapped_and_then_a_stake_typed_once() {
    let mut r = round(12);
    assert!(matches!(r.phone(0), PhoneScreen::Choice { ref options, .. } if options.len() == 4 && options[3].label == "7 oder mehr"));
    // a stake before the range is nothing
    assert_eq!(r.stake(900.0, 0, 500), Err(ActionError::Ignored));
    r.tap(1000.0, 0, 1).unwrap();
    // the range stands: a second tap picks no other, and the number pad has not opened yet
    assert_eq!(r.tap(1100.0, 0, 2), Err(ActionError::Ignored));
    assert_eq!(r.stake(1100.0, 0, 500), Err(ActionError::Ignored));
    // the pad takes up to Ana's 2000 points
    assert!(matches!(r.phone(0), PhoneScreen::Estimate { ref keypad } if keypad.max == 200_000 && keypad.opens_at == 2500.0 && keypad.send == "Einsatz setzen"));
    r.stake(2600.0, 0, 500).unwrap();
    assert_eq!(r.hot.bets[&0], Bet { range: Some(1), stake: Some(500), max: 2000, step_at: 2500.0 });
    assert!(matches!(r.phone(0), PhoneScreen::Wait { ref title, text: Some(ref text) } if title == "Wette steht" && text == "3 bis 4 · 500 Punkte"));
    assert_eq!(r.stake(3000.0, 0, 100), Err(ActionError::Ignored), "a bet is placed once");
    // the seat itself has nothing to tap while the others bet
    assert_eq!(r.tap(3000.0, 2, 0), Err(ActionError::Ignored));
    assert!(matches!(r.phone(2), PhoneScreen::Wait { .. }));
}

#[test]
fn the_run_starts_when_every_bet_is_placed_or_the_time_is_up() {
    let mut r = round(12);
    r.tick(19_999.0);
    assert!(matches!(r.hot.moment, Moment::Bets { .. }));
    r.tick(20_000.0);
    assert_eq!(r.hot.moment, Moment::Run { opens_at: 21_500.0, closes_at: 51_500.0 });

    let mut early = round(12);
    for (player, at) in [(0, 1000.0), (1, 1200.0)] {
        early.tap(at, player, 0).unwrap();
        early.stake(at + 1600.0, player, 100).unwrap();
    }
    // the betting stands four seconds at least, so the TV's card can be read
    early.tick(3000.0);
    assert!(matches!(early.hot.moment, Moment::Bets { .. }));
    early.tick(4000.0);
    assert_eq!(early.hot.moment, Moment::Run { opens_at: 5500.0, closes_at: 35_500.0 });
}

#[test]
fn the_seat_answers_one_question_after_another_and_the_wait_does_not_tell_right_from_wrong() {
    let mut r = round(12);
    r.tick(20_000.0);
    let seat = r.hot.seat().unwrap();
    // before its first question opens, a tap is nothing
    assert_eq!(r.tap(21_000.0, seat, 0), Err(ActionError::Ignored));
    r.answer(22_000.0, true);
    assert_eq!(r.hot.moment, Moment::Run { opens_at: 22_500.0, closes_at: 51_500.0 });
    r.answer(23_000.0, false);
    assert_eq!(r.hot.moment, Moment::Run { opens_at: 23_500.0, closes_at: 51_500.0 });
    assert_eq!((r.hot.asked.len(), r.hot.right()), (3, 1));
    // another player's tap is not the seat's
    assert_eq!(r.tap(25_000.0, 0, 0), Err(ActionError::Ignored));
    // the seat's phone shows the question; nobody is told yet what was right
    assert!(matches!(r.phone(seat), PhoneScreen::Choice { question: Some(_), .. }));
    let Some(HotSeatMoment::Run { answered, question: Some(_), .. }) = r.hot.scene().map(|s| s.moment) else { panic!() };
    assert_eq!(answered, 2);
}

#[test]
fn when_the_time_is_up_the_seat_is_paid_then_the_bets() {
    let mut r = round(12);
    // Ana bets 500 on 3 to 4, Ben everything (600) on 7 or more; Cem sits
    for (player, range, stake) in [(0, 1, 500), (1, 3, 600)] {
        r.tap(1000.0, player, range).unwrap();
        r.stake(3000.0, player, stake).unwrap();
    }
    r.tick(4000.0);
    // through the run a bettor's phone keeps their own bet in sight
    assert!(matches!(r.phone(0), PhoneScreen::Wait { text: Some(ref text), .. } if text == "Dein Tipp: 3 bis 4 · 500 Punkte"));
    for (i, right) in [true, true, false, true].into_iter().enumerate() {
        r.answer(6000.0 + 3000.0 * i as f64, right);
    }
    r.tick(35_500.0);
    assert!(matches!(r.hot.moment, Moment::Resolve { .. }));
    // three right at 200 each
    assert_eq!(r.players[2].score, 150 + 600);
    let Some(HotSeatMoment::Resolve { answers, right, earned, .. }) = r.hot.scene().map(|s| s.moment) else { panic!() };
    assert_eq!((answers.len(), right, earned), (4, 3, 600));
    assert_eq!(answers.iter().map(|a| a.right).collect::<Vec<_>>(), vec![true, true, false, true]);
    // the bets are still closed
    assert_eq!((r.players[0].score, r.players[1].score), (2000, 600));
    r.tick(43_500.0);
    assert_eq!((r.players[0].score, r.players[1].score), (2500, 0));
    let Some(HotSeatMoment::Payout { bets, .. }) = r.hot.scene().map(|s| s.moment) else { panic!() };
    assert_eq!(bets.iter().map(|b| (b.player, b.range.as_str(), b.stake, b.won)).collect::<Vec<_>>(), vec![(0, "3 bis 4", 500, true), (1, "7 oder mehr", 600, false)]);
    assert!(matches!(r.phone(1), PhoneScreen::Wait { ref title, .. } if title == "Verloren"));
    // then the next seat, in the next category, with the points as they stand now
    r.tick(50_500.0);
    assert_eq!((r.hot.seat(), r.hot.category()), (Some(1), "Musik"));
    assert_eq!(r.hot.bets.keys().copied().collect::<Vec<_>>(), vec![0, 2]);
    assert_eq!(r.hot.gained, [(0, 500), (1, -600), (2, 600)].into_iter().collect());
}

#[test]
fn a_bet_without_a_stake_when_the_time_is_up_is_no_bet() {
    let mut r = round(12);
    r.tap(1000.0, 0, 0).unwrap();
    r.tick(20_000.0);
    r.tick(51_500.0);
    r.tick(59_500.0);
    assert_eq!(r.players[0].score, 2000);
    let Some(HotSeatMoment::Payout { bets, .. }) = r.hot.scene().map(|s| s.moment) else { panic!() };
    assert!(bets.is_empty());
}

#[test]
fn a_category_that_runs_out_ends_the_seat_early() {
    let mut r = round(2);
    r.tick(20_000.0);
    r.answer(22_000.0, true);
    r.answer(23_000.0, true);
    assert_eq!(r.hot.asked.len(), 2);
    r.tick(23_100.0);
    assert!(matches!(r.hot.moment, Moment::Resolve { .. }));
    assert_eq!(r.players[2].score, 150 + 400);
}

#[test]
fn a_seat_that_is_away_when_its_turn_comes_sits_after_those_who_are_here() {
    let mut r = round(12);
    let here = |r: &mut Round, here: bool| {
        let score = r.players[1].score;
        r.players[1] = Player::for_test(1, "Ben", here);
        r.players[1].score = score;
    };
    let (mut now, mut seats) = (0.0, vec![]);
    while r.hot.moment != Moment::Done && now < 400_000.0 {
        if let Some(seat) = r.hot.seat().filter(|s| seats.last() != Some(s)) {
            seats.push(seat);
        }
        now += 500.0;
        // Ben's phone sleeps through Cem's turn and the start of the next, his own: Ana sits in his place
        if now == 1000.0 || now == 80_000.0 {
            here(&mut r, now == 80_000.0);
        }
        r.tick(now);
    }
    assert_eq!(seats, vec![2, 0, 1]);
}

#[test]
fn a_seat_whose_category_has_run_dry_is_passed_over_and_no_bet_on_it_counts() {
    let mut r = round(0);
    for player in [0, 1] {
        r.tap(1000.0, player, 0).unwrap();
        r.stake(2600.0, player, 100).unwrap();
    }
    let mut now = 0.0;
    while r.hot.moment != Moment::Done && now < 100_000.0 {
        now += 500.0;
        r.tick(now);
        assert!(!matches!(r.hot.moment, Moment::Run { .. } | Moment::Resolve { .. } | Moment::Payout { .. }));
    }
    assert_eq!(r.hot.moment, Moment::Done);
    assert_eq!(r.players.iter().map(|p| p.score).collect::<Vec<_>>(), vec![2000, 600, 150]);
}

#[test]
fn the_round_is_over_after_the_last_seat_and_a_seat_whose_player_left_is_passed_over() {
    let mut r = round(12);
    r.players[1] = Player::for_test(1, "Ben", false);
    let mut now = 0.0;
    let mut seats = vec![];
    while r.hot.moment != Moment::Done && now < 400_000.0 {
        if let Some(seat) = r.hot.seat().filter(|s| seats.last() != Some(s)) {
            seats.push(seat);
        }
        now += 500.0;
        r.tick(now);
    }
    assert_eq!(seats, vec![2, 0]);
    assert_eq!(r.hot.scene(), None);
}
