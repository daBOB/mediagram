use rand::SeedableRng;
use rand::rngs::StdRng;

use super::*;
use crate::game::Game;
use crate::kopfnuss::tests::{run_until, scene, show_at, trio};
use crate::kritzelei::{KritzeleiConfig, KritzeleiGame};
use crate::protocol::TvScene;

/// The show's last step.
const HILL: usize = 14;

fn at_the_hill(players: &mut [Player]) -> KopfnussGame {
    for (p, score) in players.iter_mut().zip([1000, 2000, 3000]) {
        p.score = score;
    }
    let g = show_at(HILL, players, 9, 0.0);
    assert_eq!(g.stage, Stage::Hill);
    g
}

/// Makes the round that is open draw `quiz`, and runs to the moment its game has started or fallen out.
fn draw(g: &mut KopfnussGame, players: &mut [Player], quiz: HillQuiz) -> f64 {
    let hill = g.hill.as_mut().unwrap();
    (hill.quiz, hill.puzzles) = (quiz, Vec::new());
    run_until(g, players, 0.0, |g| g.stage == Stage::Guest || matches!(g.hill.as_ref().unwrap().moment, HillMoment::Moved { .. }))
}

fn steps(g: &KopfnussGame) -> Vec<u8> {
    g.hill.as_ref().unwrap().steps.values().copied().collect()
}

#[test]
fn exactly_two_is_two_whatever_the_game_counts() {
    assert_eq!((GameLength::Exactly(2).scale(10), GameLength::Exactly(2).scale(1)), (2, 2));
}

#[test]
fn tonights_lot_holds_what_can_be_played_now() {
    let mut players = trio();
    let mut g = at_the_hill(&mut players);
    let lot = g.hill_lot(&players);
    for quiz in [HillQuiz::Folge, HillQuiz::Vokale, HillQuiz::Verbindung, HillQuiz::QualDerWahl, HillQuiz::Stammpublikum, HillQuiz::Grenzfall, HillQuiz::LetztesWort] {
        assert!(lot.contains(&quiz), "{quiz:?} can be played by three");
    }
    // no drawing board, no posters and no articles in this night
    for quiz in [HillQuiz::Kritzelei, HillQuiz::PosterRaten, HillQuiz::Preisfrage] {
        assert!(!lot.contains(&quiz), "{quiz:?} cannot be drawn");
    }
    g.board_presence(0.0, true);
    assert!(g.hill_lot(&players).contains(&HillQuiz::Kritzelei));
    // Letztes Wort needs three
    assert!(!g.hill_lot(&players[..2]).contains(&HillQuiz::LetztesWort));
}

#[test]
fn a_game_drawn_on_the_hill_plays_two_rounds_and_its_points_place_the_players() {
    let mut players = trio();
    let mut g = at_the_hill(&mut players);
    let before = steps(&g);
    let now = draw(&mut g, &mut players, HillQuiz::Spruchreif);
    assert!(g.on_hill() && g.hides_points());
    assert!(players.iter().all(|p| p.score == 0), "the game counts its own points from 0");
    let view = scene(&g, &players);
    assert_eq!((view.part.as_str(), view.drawn.as_deref()), ("Gipfelsturm", Some("Spruchreif")), "the TV plays it on Spruchreif's own stage");
    let KopfnussStage::Guest { scene: guest } = view.stage else { panic!("a guest's own screen") };
    assert!(matches!(*guest, TvScene::Quiz { ref scene } if scene.rounds == 2));
    // Ben scored most in the game, Cem something, Ana nothing
    (players[1].score, players[2].score) = (700, 300);
    let now = run_until(&mut g, &mut players, now, |g| g.stage == Stage::Hill);
    assert_eq!(players.iter().map(|p| p.score).collect::<Vec<_>>(), [1000, 2000, 3000], "the show's totals are back");
    // the pyramid stands as it was for a beat, so the TV can show the climb
    assert_eq!(steps(&g), before);
    run_until(&mut g, &mut players, now, |g| matches!(g.hill.as_ref().unwrap().moment, HillMoment::Moved { .. }));
    let hill = g.hill.as_ref().unwrap();
    assert_eq!((hill.first, hill.second.clone()), (Some(1), vec![2]));
    assert_eq!(steps(&g), [before[0], before[1] + 2, before[2] + 1]);
    assert_eq!(scene(&g, &players).drawn, None);
}

#[test]
fn the_shows_own_questions_on_the_hill_are_two_asked_on_the_studio_floor_without_a_vote() {
    for (quiz, name, insider) in [(HillQuiz::QualDerWahl, "Qual der Wahl", false), (HillQuiz::Stammpublikum, "Stammpublikum", true)] {
        let mut players = trio();
        let mut g = at_the_hill(&mut players);
        let now = draw(&mut g, &mut players, quiz);
        assert_eq!(g.stage, Stage::Guest, "{name} starts");
        let view = scene(&g, &players);
        assert_eq!((view.drawn.as_deref(), view.round, view.rounds), (Some(name), 1, 2));
        let KopfnussStage::Question { category, quiz: asked, thrown, from } = view.stage else { panic!("{name} is asked as a question") };
        assert!(!category.is_empty() && asked.rounds == 2 && thrown.is_empty());
        assert_eq!(from.is_some(), insider, "an insider question names its film or series");
        run_until(&mut g, &mut players, now, |g| g.stage == Stage::Hill && matches!(g.hill.as_ref().unwrap().moment, HillMoment::Moved { .. }));
        // nobody answered: nobody places
        assert_eq!(g.hill.as_ref().unwrap().first, None);
    }
}

#[test]
fn the_hills_own_two_questions_come_from_two_categories() {
    for insider in [false, true] {
        let mut players = trio();
        let mut g = at_the_hill(&mut players);
        let (_, asks) = g.hill_questions(insider, 0.0).expect("the pack has questions");
        assert_eq!(asks.len(), 2);
        assert_ne!(asks[0].0, asks[1].0, "insider {insider}: {asks:?}");
    }
}

#[test]
fn a_drawn_game_that_cannot_start_places_nobody_and_the_hill_goes_on() {
    let mut players = trio();
    let mut g = at_the_hill(&mut players);
    let before = steps(&g);
    // no drawing board at the table
    draw(&mut g, &mut players, HillQuiz::Kritzelei);
    assert_eq!(g.stage, Stage::Hill);
    assert!(g.guest.is_none() && steps(&g) == before);
    assert_eq!(players.iter().map(|p| p.score).collect::<Vec<_>>(), [1000, 2000, 3000]);
    let round = g.hill.as_ref().unwrap().round;
    run_until(&mut g, &mut players, 0.0, |g| g.hill.as_ref().unwrap().round > round);
}

#[test]
fn kritzelei_on_the_hill_has_two_drawers_drawn_by_lot() {
    let players: Vec<Player> = (0..5).map(|i| Player::for_test(i, "p", i != 4)).collect();
    let game = KritzeleiGame::new(KritzeleiConfig::default(), vec!["Haus", "Baum", "Hund"], &players, 0.0);
    assert!(game.turns.len() >= 4, "in the lobby's game everyone at the table draws");
    let game = game.with_drawers(2, &players, &mut StdRng::seed_from_u64(3));
    assert_eq!(game.turns.len(), 2);
    assert!(game.turns[0] != game.turns[1] && !game.turns.contains(&4), "two different players who are here");
}

#[test]
fn letztes_wort_on_the_hill_asks_two_questions() {
    let mut players = trio();
    let mut night = crate::kopfnuss::tests::night();
    let settings = LobbySettings { game: GameKind::LetztesWort, length: GameLength::Exactly(2), ..crate::kopfnuss::tests::settings() };
    let game = (entry(GameKind::LetztesWort).start)(&mut night, &mut GameCtx { now: 0.0, players: &mut players }, &settings);
    let TvScene::LetztesWort { scene } = game.tv_scene(&crate::game::ViewCtx { now: 0.0, players: &players, leader: None }) else { panic!() };
    assert_eq!(scene.rounds, 2);
}

#[test]
fn three_level_at_the_top_of_a_game_all_climb_and_two_of_them_guess() {
    let mut players = trio();
    let mut g = at_the_hill(&mut players);
    let before = steps(&g);
    let now = draw(&mut g, &mut players, HillQuiz::Spruchreif);
    // all three end the game on the same points, as happens when everyone sorts a whole set right
    for p in players.iter_mut() {
        p.score = 1500;
    }
    let now = run_until(&mut g, &mut players, now, |g| matches!(g.hill.as_ref().unwrap().moment, HillMoment::Guess { .. } | HillMoment::Moved { .. }));
    let hill = g.hill.as_ref().unwrap();
    assert!(matches!(hill.moment, HillMoment::Guess { .. }), "two of the three guess");
    assert_eq!(hill.level.len(), 1, "the third is level with them");
    run_until(&mut g, &mut players, now, |g| matches!(g.hill.as_ref().unwrap().moment, HillMoment::Moved { .. }));
    let mut gains: Vec<u8> = steps(&g).iter().zip(&before).map(|(after, before)| after - before).collect();
    gains.sort_unstable();
    assert_eq!(gains, [1, 1, 2], "the closer guess climbs two, the other two one each");
}

#[test]
fn who_joined_during_the_round_does_not_place_in_its_game() {
    let mut players = trio();
    let mut g = at_the_hill(&mut players);
    let now = draw(&mut g, &mut players, HillQuiz::Spruchreif);
    g.hill.as_mut().unwrap().steps.remove(&2);
    (players[1].score, players[2].score) = (300, 700);
    run_until(&mut g, &mut players, now, |g| matches!(g.hill.as_ref().unwrap().moment, HillMoment::Moved { .. }));
    let hill = g.hill.as_ref().unwrap();
    assert_eq!((hill.first, hill.second.clone()), (Some(1), vec![]), "Cem, without a step yet, scored most and does not place");
}
