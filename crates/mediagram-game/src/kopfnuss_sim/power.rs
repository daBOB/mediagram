//! Power plays "like people": at a vote a bot throws nothing two times in three and otherwise throws at whoever
//! leads; on the hill the leader brakes its closest rival and everyone else slips the leader.

use rand::Rng;
use rand::rngs::StdRng;

use super::bot::Public;
use crate::protocol::ChoiceOption;

/// A key's player's standing in `of`, lowest when unknown.
fn standing<T: Copy + Ord + Default>(of: &[(String, T)], name: &str) -> T {
    of.iter().find(|(n, _)| n == name).map(|&(_, v)| v).unwrap_or_default()
}

/// The vote's throw step: at about one vote in three a bot throws the first power play it holds; otherwise it
/// taps the last key and keeps what it has for a later vote or for the hill.
pub(super) fn throw(options: &[ChoiceOption], rng: &mut StdRng) -> u8 {
    if rng.random_bool(1.0 / 3.0) { 0 } else { options.len().saturating_sub(1) as u8 }
}

/// The vote's last tap: the highest-scoring player among the keys (the bot itself is never among them).
pub(super) fn at_whom(options: &[ChoiceOption], public: &Public) -> u8 {
    options.iter().enumerate().max_by_key(|(i, o)| (standing(&public.scores, &o.label), std::cmp::Reverse(*i))).map_or(0, |(i, _)| i as u8)
}

/// The hill's first tap: Bremsklotz (1) for the bot standing highest, Ausrutscher (0) for everyone else.
pub(super) fn hill_play(me: &str, public: &Public) -> u8 {
    let mine = standing(&public.steps, me);
    let leads = public.steps.iter().all(|(n, s)| n == me || *s <= mine);
    u8::from(leads)
}

/// The hill's second tap: the player standing highest among the keys.
pub(super) fn at_whom_on_the_hill(options: &[ChoiceOption], public: &Public) -> u8 {
    options
        .iter()
        .enumerate()
        .max_by_key(|(i, o)| (standing(&public.steps, &o.label), std::cmp::Reverse(*i)))
        .map_or(0, |(i, _)| i as u8)
}
