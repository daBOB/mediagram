//! Power plays "like people": at a vote a bot throws at whoever leads and keeps about one in three, more
//! often towards the end; on the hill the leader brakes its closest rival and everyone else slips the leader.

use rand::Rng;
use rand::rngs::StdRng;

use super::bot::Public;
use crate::protocol::ChoiceOption;

/// From this show step on, a bot keeps two in three: the votes come at steps 0, 3 and 5, and Stammpublikum's
/// (step 5) are the show's last before Gipfelsturm.
const LATE_STEP: usize = 5;

/// A key's player's standing in `of`, lowest when unknown.
fn standing<T: Copy + Ord + Default>(of: &[(String, T)], name: &str) -> T {
    of.iter().find(|(n, _)| n == name).map(|&(_, v)| v).unwrap_or_default()
}

/// The vote's second tap: "Behalten" at the keeping rate when it is offered, else the highest-scoring player
/// among the keys (the bot itself is never among them).
pub(super) fn vote(options: &[ChoiceOption], public: &Public, rng: &mut StdRng) -> u8 {
    let keep = options.iter().position(|o| o.label == "Behalten");
    let rate = if public.show_step >= LATE_STEP { 2.0 / 3.0 } else { 1.0 / 3.0 };
    if let Some(keep) = keep.filter(|_| rng.random_bool(rate)) {
        return keep as u8;
    }
    let players = options.iter().enumerate().filter(|(_, o)| o.label != "Behalten");
    players.max_by_key(|(i, o)| (standing(&public.scores, &o.label), std::cmp::Reverse(*i))).map_or(0, |(i, _)| i as u8)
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
