use std::collections::HashSet;
use std::sync::Arc;

use super::*;
use crate::factory::Night;
use crate::general::{INSIDER, general_pack};
use crate::protocol::{GameKind, KopfnussStage, LobbySettings, PowerLoad, PowerPlay, SeatPlays};
use crate::titles::TitlePool;

pub(crate) fn night() -> Night {
    Night::for_test(Arc::new(TitlePool::new(vec![], false)), Arc::new(general_pack()), Arc::default())
}

pub(crate) fn settings() -> LobbySettings {
    LobbySettings { game: GameKind::Kopfnuss, ..crate::room_settings::initial_settings(false) }
}

/// The show from step `step`, with bumpers of `bumper_ms`.
pub(crate) fn show_at(step: usize, players: &mut [Player], seed: u64, bumper_ms: f64) -> KopfnussGame {
    let cfg = KopfnussConfig { seed: Some(seed), intro_ms: 0.0, bumper_ms, practice_ms: 0.0, ..KopfnussConfig::default() };
    let supply = QuestionSupply::new(Arc::new(general_pack()), vec![], Arc::default(), 0).split_insider(INSIDER.clone());
    KopfnussGame::new(cfg, supply, night(), settings(), players, 0.0).starting_at(step, players, 0.0)
}

/// The show from its start, without bumpers: these tests time the votes and questions.
fn game(players: &mut [Player]) -> KopfnussGame {
    show_at(0, players, 9, 0.0)
}

pub(crate) fn trio() -> Vec<Player> {
    (0..3).map(|i| Player::for_test(i, ["Ana", "Ben", "Cem"][i as usize], true)).collect()
}

pub(crate) fn tap(g: &mut KopfnussGame, players: &mut [Player], now: f64, player: PlayerId, index: u8) -> Result<(), ActionError> {
    g.on_action(&mut GameCtx { now, players }, player, &Action::Choose { index, at: now })
}

pub(crate) fn tick(g: &mut KopfnussGame, players: &mut [Player], now: f64) {
    g.on_tick(&mut GameCtx { now, players });
}

/// Ticks in 100 ms steps from `now` until `done` holds; returns the time it did.
pub(crate) fn run_until(g: &mut KopfnussGame, players: &mut [Player], mut now: f64, done: impl Fn(&KopfnussGame) -> bool) -> f64 {
    for _ in 0..40_000 {
        if done(g) {
            return now;
        }
        now += 100.0;
        tick(g, players, now);
    }
    panic!("stage never reached, stuck in {:?}", g.stage);
}

pub(crate) fn phone(g: &KopfnussGame, players: &[Player], player: PlayerId) -> PhoneScreen {
    g.phone_screen(&ViewCtx { now: 0.0, players, leader: Some(0) }, player)
}

pub(crate) fn scene(g: &KopfnussGame, players: &[Player]) -> crate::protocol::KopfnussScene {
    let TvScene::Kopfnuss { scene } = g.tv_scene(&ViewCtx { now: 0.0, players, leader: None }) else { panic!() };
    scene
}

/// Player `p` votes the first door, throws the first power play in their bag at the first player offered, half
/// a second apart; with nothing to throw the vote is all. Returns the time of the last tap.
fn pick_all(g: &mut KopfnussGame, players: &mut [Player], now: f64, p: PlayerId) -> f64 {
    tap(g, players, now, p, 0).unwrap();
    for i in 1..3 {
        let _ = tap(g, players, now + 500.0 * f64::from(i), p, 0);
    }
    now + 1000.0
}

/// Gives `p` a bag of just `play`, on their sheet too, as if dealt before this vote opened.
fn holds(g: &mut KopfnussGame, p: PlayerId, play: PowerPlay) {
    g.bag.insert(p, vec![play]);
    g.sheets.get_mut(&p).unwrap().bag = vec![play];
}

/// Ana (0) and Cem (2) throw `ana` and `cem` at Ben (1).
fn both_at_ben(g: &mut KopfnussGame, players: &mut [Player], ana: PowerPlay, cem: PowerPlay) -> f64 {
    holds(g, 0, ana);
    holds(g, 2, cem);
    for (p, ben) in [(0, 0), (2, 1)] {
        tap(g, players, 100.0, p, 0).unwrap();
        tap(g, players, 600.0 + f64::from(p), p, 0).unwrap();
        tap(g, players, 1100.0 + f64::from(p), p, ben).unwrap();
    }
    run_until(g, players, 1200.0, |g| matches!(g.stage, Stage::Resolve { .. }))
}

fn question_text(g: &KopfnussGame) -> String {
    g.quiz.as_ref().unwrap().round().text.clone()
}

#[test]
fn a_vote_moves_on_as_soon_as_everyone_picked() {
    let mut players = trio();
    let mut g = game(&mut players);
    let mut last = 0.0;
    for p in 0..3 {
        last = pick_all(&mut g, &mut players, 100.0, p);
    }
    tick(&mut g, &mut players, last + 100.0);
    assert!(matches!(g.stage, Stage::Resolve { .. }), "{:?}", g.stage);
    run_until(&mut g, &mut players, last + 100.0, |g| g.stage == Stage::Question);
}

#[test]
fn every_question_gets_its_own_vote() {
    let mut players = trio();
    let mut g = show_at(0, &mut players, 9, 6200.0);
    let mut now = run_until(&mut g, &mut players, 0.0, |g| g.stage == Stage::Question);
    for _ in 0..2 {
        now = run_until(&mut g, &mut players, now, |g| g.stage != Stage::Question);
        assert!(matches!(g.stage, Stage::Pick { .. }), "{:?}", g.stage);
        now = run_until(&mut g, &mut players, now, |g| g.stage == Stage::Question);
    }
    run_until(&mut g, &mut players, now, |g| g.stage != Stage::Question);
    assert!(matches!(g.stage, Stage::Bumper { step: 1, .. }), "{:?}", g.stage);
}

#[test]
fn pick_screens_open_at_strictly_later_times() {
    let mut players = trio();
    let mut g = game(&mut players);
    let opens = |g: &KopfnussGame, players: &[Player]| match phone(g, players, 0) {
        PhoneScreen::Choice { opens_at, .. } => opens_at,
        other => panic!("{other:?}"),
    };
    let first = opens(&g, &players);
    tap(&mut g, &mut players, 50.0, 0, 0).unwrap();
    let target_step = opens(&g, &players);
    assert!(target_step > first, "{target_step} after {first}");
}

#[test]
fn power_plays_ride_on_the_hit_phone_for_its_question() {
    let mut players = trio();
    let mut g = game(&mut players);
    holds(&mut g, 0, PowerPlay::Glibber);
    let last = pick_all(&mut g, &mut players, 100.0, 0);
    let hit = g.sheets[&0].target.unwrap();
    let mut now = run_until(&mut g, &mut players, last, |g| g.stage == Stage::Question);
    let mut seen = HashSet::new();
    while g.stage == Stage::Question {
        if let PhoneScreen::Choice { tricks, opens_at, .. } = phone(&g, &players, hit) {
            assert_eq!(tricks, vec![PowerLoad { play: PowerPlay::Glibber, count: 1, burns_at: None }]);
            seen.insert(opens_at.to_bits());
            assert!(matches!(phone(&g, &players, 2), PhoneScreen::Choice { tricks, .. } if tricks.is_empty()));
        }
        now += 100.0;
        tick(&mut g, &mut players, now);
    }
    assert_eq!(seen.len(), 1, "one question");
    assert!(matches!(g.stage, Stage::Pick { .. }));
    assert!(g.landed.counts.is_empty(), "gone in the next vote");
}

#[test]
fn a_quiz_round_deals_one_power_play_to_everyone() {
    let mut seen = HashSet::new();
    for seed in 0..200 {
        let mut players = trio();
        let g = show_at(0, &mut players, seed, 0.0);
        assert!(g.bag.values().all(|held| held.len() == 1), "{:?}", g.bag);
        assert_eq!(g.bag.len(), 3);
        seen.extend(g.bag.values().flatten().copied());
    }
    assert_eq!(seen.len(), PowerPlay::ALL.len(), "by lot, every kind turns up");
}

#[test]
fn the_next_votes_of_a_round_deal_nothing() {
    let mut players = trio();
    let mut g = game(&mut players);
    let now = run_until(&mut g, &mut players, 0.0, |g| g.asked == 1 && matches!(g.stage, Stage::Pick { .. }));
    run_until(&mut g, &mut players, now, |g| g.asked == 2 && matches!(g.stage, Stage::Pick { .. }));
    assert!(g.bag.values().all(|held| held.len() == 1), "nobody threw, nobody was dealt again: {:?}", g.bag);
}

#[test]
fn three_quiz_rounds_fill_a_bag_nobody_threw_from() {
    let mut players = trio();
    let g = show_at(0, &mut players, 9, 0.0).starting_at(3, &mut players, 0.0);
    assert_eq!(g.bag[&0].len(), 2);
    let mut g = g.starting_at(5, &mut players, 0.0);
    assert_eq!(g.bag[&0].len(), 3);
    g.deal_round(&players);
    assert_eq!(g.bag[&0].len(), 3, "a full bag takes no more");
}

#[test]
fn a_guest_round_deals_nothing() {
    let mut players = trio();
    let g = show_at(0, &mut players, 9, 0.0).starting_at(1, &mut players, 0.0);
    assert!(g.bag.values().all(|held| held.len() == 1), "{:?}", g.bag);
}

#[test]
fn every_vote_of_qual_der_wahl_offers_four_categories() {
    let mut players = trio();
    let mut g = game(&mut players);
    assert_eq!(g.categories.len(), 4, "one for each of the hall's four doors: {:?}", g.categories);
    let PhoneScreen::Choice { options, .. } = phone(&g, &players, 0) else { panic!() };
    assert_eq!(options.len(), 4);
    run_until(&mut g, &mut players, 0.0, |g| g.asked == 1 && matches!(g.stage, Stage::Pick { .. }));
    assert_eq!(g.categories.len(), 4, "the second vote too");
}

#[test]
fn a_quiz_round_that_falls_out_deals_no_power_play() {
    let mut players = trio();
    let cfg = KopfnussConfig { seed: Some(9), intro_ms: 0.0, bumper_ms: 0.0, practice_ms: 0.0, ..KopfnussConfig::default() };
    // nobody's own films are known, so Stammpublikum has nothing to ask
    let supply = QuestionSupply::new(Arc::new(general_pack()), vec![], Arc::default(), 0).split_insider(Arc::default());
    let g = KopfnussGame::new(cfg, supply, night(), settings(), &mut players, 0.0).starting_at(5, &mut players, 0.0);
    assert_ne!(g.step, 5, "Stammpublikum falls out");
    // one each from the show's first round, which was played; none on top for the round that was not
    assert!(g.bag.values().all(|held| held.len() == 1), "a round that is not played hands nothing out: {:?}", g.bag);
}

#[test]
fn a_phone_that_is_away_at_the_deal_still_gets_its_power_play() {
    let mut players = trio();
    players[2] = Player::for_test(2, "Cem", false);
    let g = game(&mut players);
    assert_eq!(g.bag[&2].len(), 1, "Cem sits at the table: a phone asleep for that moment loses nothing");
}

#[test]
fn a_latecomer_is_dealt_nothing_until_the_next_round() {
    let mut players: Vec<Player> = trio().into_iter().take(2).collect();
    let mut g = game(&mut players);
    players.push(Player::for_test(2, "Cem", true));
    assert_eq!(g.bag.get(&2), None, "not at the table at the deal");
    let now = run_until(&mut g, &mut players, 0.0, |g| g.asked == 1 && matches!(g.stage, Stage::Pick { .. }));
    assert!(g.sheets[&2].bag.is_empty(), "back for the second vote, still nothing to throw");
    tap(&mut g, &mut players, now + 100.0, 2, 0).unwrap();
    assert_eq!(g.sheets[&2].step(), Step::Done);
    let g = g.starting_at(3, &mut players, 0.0);
    assert_eq!(g.bag[&2].len(), 1, "the next quiz round deals to them too");
}

#[test]
fn a_cancel_shows_only_on_the_hit_phone() {
    let mut players = trio();
    let mut g = game(&mut players);
    both_at_ben(&mut g, &mut players, PowerPlay::Eiszeit, PowerPlay::Lauffeuer);
    let text = |p| match phone(&g, &players, p) {
        PhoneScreen::Wait { text, .. } => text.unwrap_or_default(),
        other => panic!("{other:?}"),
    };
    assert!(text(1).contains("Eiszeit und Lauffeuer heben sich auf."), "{}", text(1));
    assert!(!text(0).contains("heben sich auf"));
    let KopfnussStage::Resolve { hits, .. } = scene(&g, &players).stage else { panic!() };
    assert_eq!(hits.len(), 2, "the TV shows both throws");
}

#[test]
fn the_tv_seats_show_what_was_thrown() {
    let mut players = trio();
    let mut g = game(&mut players);
    let now = both_at_ben(&mut g, &mut players, PowerPlay::Eiszeit, PowerPlay::Lauffeuer);
    run_until(&mut g, &mut players, now, |g| g.stage == Stage::Question);
    let KopfnussStage::Question { thrown, .. } = scene(&g, &players).stage else { panic!() };
    assert_eq!(thrown, vec![SeatPlays { player: 1, plays: vec![PowerPlay::Eiszeit, PowerPlay::Lauffeuer] }]);
    assert!(matches!(phone(&g, &players, 1), PhoneScreen::Choice { tricks, .. } if tricks.is_empty()), "cancelled");
}

#[test]
fn stammpublikum_has_four_insider_doors_and_pays_double() {
    let mut players = trio();
    let mut g = show_at(5, &mut players, 4, 0.0);
    let pack = general_pack();
    assert_eq!(g.categories.len(), 4);
    for c in &g.categories {
        assert!(pack.iter().any(|q| &q.category == c && INSIDER.contains_key(&q.text)), "{c} has no insider question");
    }
    let s = scene(&g, &players);
    assert_eq!((s.part.as_str(), s.double), ("Stammpublikum", true));
    let now = run_until(&mut g, &mut players, 0.0, |g| {
        g.quiz.as_ref().is_some_and(|q| matches!(q.stage, crate::quiz_config::Stage::Open { .. }))
    });
    let correct = g.quiz.as_ref().unwrap().round().correct;
    tap(&mut g, &mut players, now + 50.0, 1, correct).unwrap();
    run_until(&mut g, &mut players, now + 50.0, |g| g.stage != Stage::Question);
    assert!(players[1].score >= 1500, "{}", players[1].score);
}

#[test]
fn an_insider_question_names_its_film() {
    let mut players = trio();
    let mut g = show_at(5, &mut players, 5, 0.0);
    run_until(&mut g, &mut players, 0.0, |g| g.stage == Stage::Question);
    let KopfnussStage::Question { from, .. } = scene(&g, &players).stage else { panic!() };
    assert_eq!(from.as_ref(), INSIDER.get(&question_text(&g)));
    assert!(from.is_some());
}

#[test]
fn no_insider_question_outside_stammpublikum() {
    let mut players = trio();
    let mut g = game(&mut players);
    let mut now = 0.0;
    while g.step < 5 {
        now = run_until(&mut g, &mut players, now, |g| g.stage == Stage::Question || g.step >= 5);
        if g.stage == Stage::Question {
            assert!(!INSIDER.contains_key(&question_text(&g)), "step {}: {}", g.step, question_text(&g));
            now = run_until(&mut g, &mut players, now, |g| g.stage != Stage::Question);
        }
    }
}

#[test]
fn questions_count_one_to_ten_on_the_tv() {
    let mut players = trio();
    let mut g = game(&mut players);
    let mut numbers: Vec<u8> = Vec::new();
    let mut now = 0.0;
    while g.stage != Stage::Hill {
        now = run_until(&mut g, &mut players, now, |g| g.stage == Stage::Question || g.stage == Stage::Hill);
        if g.stage == Stage::Question {
            numbers.push(scene(&g, &players).round);
            now = run_until(&mut g, &mut players, now, |g| g.stage != Stage::Question);
        }
    }
    assert_eq!(numbers, [1, 2, 3, 5, 6, 7, 9, 10]);
}

#[test]
fn a_disconnected_player_neither_blocks_nor_is_thrown_at() {
    let mut players = trio();
    players[2] = Player::for_test(2, "Cem", false);
    let mut g = game(&mut players);
    assert!(g.sheets.values().all(|s| !s.targets.contains(&2)));
    pick_all(&mut g, &mut players, 100.0, 0);
    let last = pick_all(&mut g, &mut players, 100.0, 1);
    tick(&mut g, &mut players, last + 100.0);
    assert!(matches!(g.stage, Stage::Resolve { .. }));
}

#[test]
fn a_player_who_left_does_not_decide_a_tie() {
    for seed in 0..12 {
        // Ana left with the lowest score; of those still here, Ben is last.
        let mut players = trio();
        players[0] = Player::for_test(0, "Ana", false);
        players[1].score = 100;
        players[2].score = 200;
        let mut g = show_at(0, &mut players, seed, 0.0);
        tap(&mut g, &mut players, 100.0, 1, 0).unwrap();
        tap(&mut g, &mut players, 100.0, 2, 1).unwrap();
        run_until(&mut g, &mut players, 100.0, |g| matches!(g.stage, Stage::Resolve { .. }));
        assert_eq!(g.chosen, 0, "seed {seed}: Ben's vote breaks the tie");
    }
}

/// The question after Ana and Cem threw `ana` and `cem` at Ben; returns the time its answers open.
fn question_after(g: &mut KopfnussGame, players: &mut [Player], ana: PowerPlay, cem: PowerPlay) -> f64 {
    let now = both_at_ben(g, players, ana, cem);
    run_until(g, players, now, |g| g.stage == Stage::Question);
    let PhoneScreen::Choice { opens_at, .. } = phone(g, players, 1) else { panic!("no question") };
    opens_at
}

#[test]
fn the_phone_gets_its_loads_with_the_burn_time() {
    let mut players = trio();
    let mut g = game(&mut players);
    let opens = question_after(&mut g, &mut players, PowerPlay::Lauffeuer, PowerPlay::Lauffeuer);
    let PhoneScreen::Choice { tricks, .. } = phone(&g, &players, 1) else { panic!() };
    assert_eq!(tricks, vec![PowerLoad { play: PowerPlay::Lauffeuer, count: 2, burns_at: Some(opens + 4000.0) }]);
}

#[test]
fn a_burnt_player_cannot_answer() {
    let mut players = trio();
    let mut g = game(&mut players);
    let opens = question_after(&mut g, &mut players, PowerPlay::Lauffeuer, PowerPlay::Glibber);
    assert_eq!(tap(&mut g, &mut players, opens + 7000.0, 1, 0), Err(ActionError::Ignored));
}

#[test]
fn an_answer_inside_the_tolerance_after_the_burn_counts_and_a_later_one_not() {
    let early = KopfnussConfig::default().quiz.early_tolerance_ms;
    let mut players = trio();
    let mut g = game(&mut players);
    let opens = question_after(&mut g, &mut players, PowerPlay::Lauffeuer, PowerPlay::Glibber);
    tick(&mut g, &mut players, opens);
    assert_eq!(tap(&mut g, &mut players, opens + 6000.0 + early / 2.0, 1, 0), Ok(()));
    let mut players = trio();
    let mut g = game(&mut players);
    let opens = question_after(&mut g, &mut players, PowerPlay::Lauffeuer, PowerPlay::Glibber);
    tick(&mut g, &mut players, opens);
    assert_eq!(tap(&mut g, &mut players, opens + 6000.0 + early * 2.0, 1, 0), Err(ActionError::Ignored));
}

#[test]
fn a_burnt_player_counts_as_done() {
    let mut players = trio();
    let mut g = game(&mut players);
    let opens = question_after(&mut g, &mut players, PowerPlay::Lauffeuer, PowerPlay::Glibber);
    tick(&mut g, &mut players, opens);
    for p in [0, 2] {
        tap(&mut g, &mut players, opens + 500.0, p, 0).unwrap();
    }
    tick(&mut g, &mut players, opens + 6200.0);
    let quiz = g.quiz.as_ref().expect("the question is still on");
    assert!(matches!(quiz.stage, crate::quiz_config::Stage::Reveal { .. }), "revealed before its 12 s clock");
}

#[test]
fn a_slower_tempo_stretches_the_burn() {
    let relaxed = KopfnussConfig::default().at(crate::protocol::GameSpeed::Relaxed);
    assert!(relaxed.burn_ms > KopfnussConfig::default().burn_ms);
}

#[test]
fn a_late_tap_inside_the_tolerance_counts_though_the_others_have_answered() {
    let early = KopfnussConfig::default().quiz.early_tolerance_ms;
    let mut players = trio();
    let mut g = game(&mut players);
    let opens = question_after(&mut g, &mut players, PowerPlay::Lauffeuer, PowerPlay::Glibber);
    tick(&mut g, &mut players, opens);
    for p in [0, 2] {
        tap(&mut g, &mut players, opens + 500.0, p, 0).unwrap();
    }
    tick(&mut g, &mut players, opens + 6000.0 + early / 4.0);
    assert_eq!(tap(&mut g, &mut players, opens + 6000.0 + early / 2.0, 1, 0), Ok(()), "the box waited out the tolerance");
}

#[test]
fn the_final_ranking_hides_points() {
    let mut players = trio();
    let mut g = game(&mut players);
    g.order = vec![players[1].id, players[0].id, players[2].id];
    g.stage = Stage::Final;
    let ranking = g.ranking(&players).expect("the show is over");
    assert!(ranking.hide_points, "the hill decides, so the ending shows no points");
    assert_eq!(ranking.places.iter().map(|p| p.player).collect::<Vec<_>>(), g.order);
}

/// Ana (0) votes and throws nothing; Ben and Cem vote and throw. Returns when the vote resolved.
fn ana_passes(g: &mut KopfnussGame, players: &mut [Player], now: f64) -> f64 {
    tap(g, players, now, 0, 0).unwrap();
    tap(g, players, now + 500.0, 0, 1).unwrap();
    pick_all(g, players, now, 1);
    pick_all(g, players, now, 2);
    run_until(g, players, now + 1100.0, |g| matches!(g.stage, Stage::Resolve { .. }))
}

#[test]
fn a_power_play_not_thrown_stays_in_the_bag() {
    let mut players = trio();
    let mut g = game(&mut players);
    let held = g.bag[&0].clone();
    ana_passes(&mut g, &mut players, 100.0);
    assert_eq!(g.bag[&0], held);
    assert!(g.hits.iter().all(|h| h.from != 0), "{:?}", g.hits);
}

#[test]
fn a_throw_leaves_the_bag_and_lands_on_its_target() {
    let mut players = trio();
    let mut g = game(&mut players);
    holds(&mut g, 0, PowerPlay::Glibber);
    let last = pick_all(&mut g, &mut players, 100.0, 0);
    let hit = g.sheets[&0].target.unwrap();
    run_until(&mut g, &mut players, last, |g| matches!(g.stage, Stage::Resolve { .. }));
    assert!(g.bag[&0].is_empty(), "thrown is gone: {:?}", g.bag);
    assert_eq!(g.landed.counts[&hit][&PowerPlay::Glibber], 1);
}

#[test]
fn the_throw_step_offers_the_bag_and_a_pass() {
    let mut players = trio();
    let mut g = game(&mut players);
    holds(&mut g, 0, PowerPlay::Eiszeit);
    tap(&mut g, &mut players, 100.0, 0, 0).unwrap();
    let PhoneScreen::Choice { prompt, options, .. } = phone(&g, &players, 0) else { panic!() };
    assert_eq!(prompt.as_deref(), Some("Power-Play werfen?"));
    assert_eq!(options.iter().map(|o| o.label.as_str()).collect::<Vec<_>>(), ["Eiszeit", "Nicht werfen"]);
    tap(&mut g, &mut players, 600.0, 0, 0).unwrap();
    let PhoneScreen::Choice { prompt, options, .. } = phone(&g, &players, 0) else { panic!() };
    assert!(prompt.unwrap_or_default().starts_with("Eiszeit: "));
    assert_eq!(options.iter().map(|o| o.label.as_str()).collect::<Vec<_>>(), ["Ben", "Cem"]);
}

#[test]
fn a_kopfnuss_question_names_its_round() {
    let mut players = trio();
    let mut g = game(&mut players);
    let mut now = run_until(&mut g, &mut players, 0.0, |g| g.asked == 1 && g.stage == Stage::Question);
    loop {
        if let PhoneScreen::Choice { prompt, question, .. } = phone(&g, &players, 0) {
            assert_eq!(prompt.as_deref(), Some("Qual der Wahl · Frage 2"));
            assert_eq!(question, Some(question_text(&g)));
            break;
        }
        now += 100.0;
        tick(&mut g, &mut players, now);
        assert_eq!(g.stage, Stage::Question, "the question ended before its answer screen came");
    }
}

#[test]
fn on_the_hill_the_bag_shrinks_with_every_throw() {
    let mut players = trio();
    let mut g = show_at(0, &mut players, 9, 0.0);
    g.bag.insert(0, vec![PowerPlay::Eiszeit, PowerPlay::Lauffeuer]);
    let mut g = g.starting_at(14, &mut players, 0.0);
    assert_eq!(g.phone_bag(0).len(), 2);
    g.hill.as_mut().unwrap().bag.insert(0, 1);
    assert_eq!(g.phone_bag(0), vec![PowerPlay::Eiszeit], "one thrown up there, one left to show");
}

#[test]
fn the_hill_hides_points_on_the_phone() {
    let mut players = trio();
    assert!(!game(&mut players).hides_points(), "points show through the rounds");
    assert!(show_at(14, &mut players, 9, 0.0).hides_points());
}

fn hill_moment(g: &KopfnussGame) -> crate::kopfnuss_hill::Moment {
    g.hill.as_ref().expect("on the hill").moment
}

#[test]
fn the_show_ends_on_the_hill() {
    let mut players = trio();
    players[2].score = 5_000;
    let mut g = show_at(14, &mut players, 9, 0.0);
    assert_eq!(g.stage, Stage::Hill);
    assert!(matches!(scene(&g, &players).stage, KopfnussStage::Hill { steps: 20, round: 1, .. }));
    g.hill.as_mut().unwrap().steps.insert(2, 19);
    let now = run_until(&mut g, &mut players, 0.0, |g| matches!(hill_moment(g), crate::kopfnuss_hill::Moment::Puzzle { .. }));
    tap(&mut g, &mut players, now + 500.0, 2, 0).unwrap();
    tap(&mut g, &mut players, now + 3_500.0, 2, 0).unwrap();
    let now = run_until(&mut g, &mut players, now + 3_500.0, |g| matches!(g.stage, Stage::Summit { .. }));
    assert_eq!(g.order[0], 2, "Cem stands on top");
    assert_eq!(players.iter().map(|p| p.score).collect::<Vec<_>>(), [0, 0, 5_000], "the hill changes no points");
    run_until(&mut g, &mut players, now, |g| g.stage == Stage::Final);
    let ranking = g.ranking(&players).expect("the show is over");
    assert_eq!((ranking.place_of(2), ranking.hide_points), (Some(1), true));
}

#[test]
fn the_hill_gets_the_bag_as_a_count() {
    let mut players = trio();
    let mut g = show_at(0, &mut players, 9, 0.0);
    g.bag.insert(0, vec![PowerPlay::Eiszeit, PowerPlay::Lauffeuer]);
    let g = g.starting_at(14, &mut players, 0.0);
    assert_eq!(g.hill.as_ref().unwrap().bag.get(&0), Some(&2));
    assert_eq!(g.bag[&0].len(), 2, "the kinds stay with the show, for the phone to show");
}

#[test]
fn an_estimate_reaches_the_hill() {
    let mut players = trio();
    let mut g = show_at(14, &mut players, 9, 0.0);
    g.hill.as_mut().unwrap().moment = crate::kopfnuss_hill::Moment::Guess { a: 0, b: 1, opens_at: 0.0, closes_at: 20_000.0 };
    g.on_action(&mut GameCtx { now: 100.0, players: &mut players }, 0, &Action::Estimate { hundredths: 197_100 }).unwrap();
    assert_eq!(g.hill.as_ref().unwrap().guesses[&0].0, 197_100);
}

#[test]
fn kopfnuss_passes_the_answer_of_what_runs() {
    use crate::sim_answer::SimAnswer;
    let mut players = trio();
    let mut g = game(&mut players);
    let view = ViewCtx { now: 0.0, players: &players, leader: None };
    assert_eq!(g.sim_answer(&view, 0), None, "a vote has no right answer");
    run_until(&mut g, &mut players, 0.0, |g| g.stage == Stage::Question);
    let view = ViewCtx { now: 0.0, players: &players, leader: None };
    assert_eq!(g.sim_answer(&view, 0), Some(SimAnswer::Key(g.quiz.as_ref().unwrap().round().correct)));
    let mut g = show_at(14, &mut players, 9, 0.0);
    let hill = g.hill.as_mut().unwrap();
    hill.estimate = crate::kopfnuss_hill_material::ESTIMATES.first().cloned();
    hill.moment = crate::kopfnuss_hill::Moment::Guess { a: 0, b: 1, opens_at: 0.0, closes_at: 20_000.0 };
    let answer = hill.estimate.as_ref().unwrap().hundredths;
    let view = ViewCtx { now: 0.0, players: &players, leader: None };
    assert_eq!(g.sim_answer(&view, 1), Some(SimAnswer::Hundredths(answer)));
    assert_eq!(g.sim_answer(&view, 2), None, "only the two guessers estimate");
}
