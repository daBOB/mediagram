//! How thrown power plays land on the phones: in the order they were thrown, where Lauffeuer cancels Eiszeit
//! and Verschnürt, and the same one again makes it stronger. Nothing bounces and nothing comes back.

use std::collections::BTreeMap;

use crate::kopfnuss::KopfnussGame;
use crate::protocol::{PlayerId, PowerHit, PowerLoad, PowerPlay, SeatPlays, ServerTime};
use crate::quiz_config::Stage as QuizStage;

/// A power play a player finished throwing, at the time of their last tap.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Sent {
    pub at: ServerTime,
    pub from: PlayerId,
    pub play: PowerPlay,
    pub to: PlayerId,
}

/// What works on each phone after the throws land.
#[derive(Debug, Clone, Default)]
pub(crate) struct Landed {
    /// How many of each power play work on a phone.
    pub counts: BTreeMap<PlayerId, BTreeMap<PowerPlay, u8>>,
    /// Pairs that cancelled on a phone: the one that was there first, then the one that cancelled it.
    pub cancelled: BTreeMap<PlayerId, Vec<(PowerPlay, PowerPlay)>>,
}

/// How much stronger the same power play is when it landed `count` times: ×1, ×1.5, ×2, and no more.
pub(crate) fn strength(count: u8) -> f64 {
    1.0 + 0.5 * f64::from(count.clamp(1, 3) - 1)
}

/// The power plays a newcomer cancels with, in no order: fire against ice and ropes, both ways.
fn cancels(new: PowerPlay) -> &'static [PowerPlay] {
    match new {
        PowerPlay::Lauffeuer => &[PowerPlay::Eiszeit, PowerPlay::Verschnuert],
        PowerPlay::Eiszeit | PowerPlay::Verschnuert => &[PowerPlay::Lauffeuer],
        PowerPlay::Glibber | PowerPlay::Lichtkegel => &[],
    }
}

/// Lands every throw in the order thrown. One that meets a power play it cancels removes one copy of the
/// first-landed of those and is gone itself; anything else adds one to its count.
pub(crate) fn land(mut sent: Vec<Sent>) -> (Landed, Vec<PowerHit>) {
    sent.sort_by(|a, b| a.at.total_cmp(&b.at).then(a.from.cmp(&b.from)));
    let mut landed = Landed::default();
    // Per phone, the copies that work, in landing order, so "first-landed" is the front.
    let mut order: BTreeMap<PlayerId, Vec<PowerPlay>> = BTreeMap::new();
    for s in &sent {
        let on = order.entry(s.to).or_default();
        match on.iter().position(|p| cancels(s.play).contains(p)) {
            Some(i) => {
                let gone = on.remove(i);
                landed.cancelled.entry(s.to).or_default().push((gone, s.play));
            }
            None => on.push(s.play),
        }
    }
    for (player, plays) in order {
        let counts = landed.counts.entry(player).or_default();
        for play in plays {
            *counts.entry(play).or_default() += 1;
        }
    }
    let hits = sent.iter().map(|s| PowerHit { from: s.from, to: s.to, play: s.play }).collect();
    (landed, hits)
}

/// Every power play thrown at each seat, in throwing order, for the TV.
pub(crate) fn thrown(hits: &[PowerHit]) -> Vec<SeatPlays> {
    let mut seats: BTreeMap<PlayerId, Vec<PowerPlay>> = BTreeMap::new();
    for h in hits {
        seats.entry(h.to).or_default().push(h.play);
    }
    seats.into_iter().map(|(player, plays)| SeatPlays { player, plays }).collect()
}

impl KopfnussGame {
    /// When the current question's answers open, while it is asked.
    fn question_opens(&self) -> Option<ServerTime> {
        match self.quiz.as_ref()?.stage {
            QuizStage::Intro { opens_at, .. } | QuizStage::Open { opens_at, .. } => Some(opens_at),
            _ => None,
        }
    }

    /// When Lauffeuer has burnt `player`'s buttons down, if it is on their phone.
    pub(crate) fn burns_at(&self, player: PlayerId) -> Option<ServerTime> {
        let count = *self.landed.counts.get(&player)?.get(&PowerPlay::Lauffeuer)?;
        if count == 0 {
            return None;
        }
        Some(self.question_opens()? + self.cfg.burn_ms / strength(count))
    }

    /// The power plays working on `player`'s phone, three or more of one counting as three.
    pub(crate) fn loads(&self, player: PlayerId) -> Vec<PowerLoad> {
        let counts = self.landed.counts.get(&player).into_iter().flatten().filter(|&(_, &n)| n > 0);
        let burns_at = self.burns_at(player);
        counts
            .map(|(&play, &n)| PowerLoad { play, count: n.min(3), burns_at: burns_at.filter(|_| play == PowerPlay::Lauffeuer) })
            .collect()
    }
}

#[cfg(test)]
#[path = "kopfnuss_power_tests.rs"]
mod tests;
