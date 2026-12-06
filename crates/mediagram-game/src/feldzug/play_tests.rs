use super::numbers::Rules;
use super::play::play;
use super::world::small_world;

#[test]
fn a_game_ends_and_names_a_winner() {
    let r = play(1, 3, small_world(), Rules::default());
    assert!(r.winner.is_some(), "{r:?}");
    assert!(r.minutes > r.setup_minutes && r.setup_minutes > 0.0);
    assert_eq!(r.out_at_minute.iter().filter(|m| m.is_none()).count(), 1, "everyone but the winner is out");
}

#[test]
fn the_same_seed_plays_the_same_game() {
    let a = play(9, 4, small_world(), Rules::default());
    let b = play(9, 4, small_world(), Rules::default());
    assert_eq!(format!("{a:?}"), format!("{b:?}"));
}

#[test]
fn two_players_play_round_a_neutral_army() {
    let r = play(4, 2, small_world(), Rules::default());
    assert_eq!(r.styles.len(), 2);
    assert!(r.winner.is_some(), "{r:?}");
}
