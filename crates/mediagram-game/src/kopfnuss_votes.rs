//! The votes of a quiz round: what is dealt when the round opens, the sheets of each vote, how a vote is
//! settled, and what a phone is shown of its player's bag.

use rand::seq::IndexedRandom;

use crate::kopfnuss::{KopfnussGame, Stage};
use crate::kopfnuss_picks::{Sheet, resolve_category};
use crate::kopfnuss_power::{Sent, land};
use crate::protocol::{PlayerId, PowerPlay, ServerTime};
use crate::room_seats::Player;

impl KopfnussGame {
    /// A quiz round opens: one power play by lot for everyone at the table whose bag has room. A phone that is
    /// away for the moment is dealt to as well: phones fall asleep just then, while everyone watches the TV.
    pub(crate) fn deal_round(&mut self, players: &[Player]) {
        for p in players {
            let held = self.bag.entry(p.id).or_default();
            if held.len() < usize::from(self.cfg.bag_max) {
                held.push(*PowerPlay::ALL.choose(&mut self.rng).expect("five power plays"));
            }
        }
    }

    /// The doors of the next vote, and the vote sheets for whoever is here now. A round's `first` vote deals its
    /// power plays, once it is clear that the round is played at all.
    pub(crate) fn open_pick(&mut self, players: &mut [Player], now: ServerTime, first: bool) {
        self.categories = if self.insider() {
            self.supply.offer_insider(self.cfg.insider_offered, &mut self.rng)
        } else {
            self.supply.offer(&mut self.rng, self.cfg.offered, 1)
        };
        if self.categories.is_empty() {
            return self.next_step(players, now);
        }
        if first {
            self.deal_round(players);
        }
        let targets: Vec<_> = players.iter().filter(|p| p.connected()).map(|p| p.id).collect();
        self.sheets = players
            .iter()
            .map(|p| {
                let targets = targets.iter().copied().filter(|&t| t != p.id).collect();
                let bag = self.bag.get(&p.id).cloned().unwrap_or_default();
                (p.id, Sheet { bag, targets, vote: None, thrown: None, passed: false, target: None, step_at: now })
            })
            .collect();
        self.stage = Stage::Pick { closes_at: now + self.cfg.pick_ms };
    }

    pub(crate) fn resolve(&mut self, players: &[Player], now: ServerTime) {
        let votes: Vec<_> = self.sheets.iter().filter_map(|(&p, s)| s.vote.map(|v| (p, v))).collect();
        // Last place among those still playing: one who left casts no vote to break a tie with.
        let here = || players.iter().filter(|p| p.connected());
        let lowest = here().map(|p| p.score).min().unwrap_or(0);
        let last: Vec<_> = here().filter(|p| p.score == lowest).map(|p| p.id).collect();
        self.chosen = resolve_category(&votes, &last, self.categories.len(), &mut self.rng);
        self.votes = (0..self.categories.len() as u8).map(|c| votes.iter().filter(|v| v.1 == c).count() as u8).collect();
        let sent: Vec<Sent> = self
            .sheets
            .iter()
            .filter_map(|(&from, s)| Some(Sent { at: s.step_at, from, play: s.play()?, to: s.target? }))
            .collect();
        // What is thrown leaves its thrower's bag.
        for s in &sent {
            let held = self.bag.entry(s.from).or_default();
            if let Some(i) = held.iter().position(|&p| p == s.play) {
                held.remove(i);
            }
        }
        (self.landed, self.hits) = land(sent);
        self.stage = Stage::Resolve { ends_at: now + self.cfg.resolve_ms };
    }

    /// The power plays `player` still holds. On the hill each throw spends one, whatever its kind, so the
    /// phone shows as many as are left up there.
    pub(crate) fn held(&self, player: PlayerId) -> Vec<PowerPlay> {
        let held = self.bag.get(&player).cloned().unwrap_or_default();
        match &self.hill {
            Some(hill) => held.into_iter().take(usize::from(hill.bag.get(&player).copied().unwrap_or(0))).collect(),
            None => held,
        }
    }
}
