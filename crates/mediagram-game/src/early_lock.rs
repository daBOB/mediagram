//! A buzzer pressed before it opens locks its player for a moment, and every refused press starts the moment
//! again: a finger drumming on the phone through the countdown stays locked, a single clean press never notices.
//! The user, after a game night: "in some quizzes with buzzer we must prevent button smashing".

use std::collections::BTreeMap;

use crate::protocol::{PlayerId, ServerTime};

/// How long a press before the opening locks that player's buzzer; the phone shows "Zu früh!" as long.
pub(crate) const EARLY_LOCK_MS: ServerTime = 1000.0;

/// Who pressed too early, and until when they are locked.
#[derive(Debug, Clone, Default)]
pub(crate) struct EarlyLock(BTreeMap<PlayerId, ServerTime>);

impl EarlyLock {
    /// Whether a press of `player` at `now` counts for a buzzer that opens at `opens_at`, `early` absorbing clock
    /// error. One that does not, before the opening or while locked, locks them until a second after it. The lock's
    /// end forgives `early` too: the phone times it from the press, the host from the press's arrival, and a press
    /// the phone lets through must count, or the phone shows it taken while the host refused it.
    pub(crate) fn lets(&mut self, player: PlayerId, now: ServerTime, opens_at: ServerTime, early: ServerTime) -> bool {
        let refused = now < opens_at - early || self.0.get(&player).is_some_and(|&until| now < until - early);
        if refused {
            self.0.insert(player, now + EARLY_LOCK_MS);
        }
        !refused
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drumming_finger_stays_locked_and_a_clean_press_counts() {
        let mut lock = EarlyLock::default();
        // the buzzer opens at 1000; Ana drums every 150 ms from 500, Ben presses once at 1100
        let drums: Vec<bool> = (0..6).map(|i| lock.lets(1, 500.0 + 150.0 * f64::from(i), 1000.0, 150.0)).collect();
        assert_eq!(drums, [false; 6], "every press re-arms the lock, the ones after the opening too");
        assert!(lock.lets(2, 1100.0, 1000.0, 150.0));
        assert!(!lock.lets(1, 2050.0, 1000.0, 150.0), "her last drum at 1250 locks her until 2250, less the allowance");
        assert!(lock.lets(1, 3300.0, 1000.0, 150.0), "a second's rest and her press counts");
        assert!(lock.lets(3, 900.0, 1000.0, 150.0), "within the clock-sync allowance is not early");
    }
}
