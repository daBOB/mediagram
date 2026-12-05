//! Simulation players and the house. Three styles differ only in how good the odds must be before they attack
//! and when they trade, so a balance problem shows across styles rather than hiding behind one strategy. The
//! same bots play the original's graph and ours; they need to be fair, not strong.

use rand::rngs::StdRng;
use rand::Rng;

use super::cards::is_set;
use super::table::Table;
use super::{Land, Seat};

/// How a bot plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    /// Attacks only at 3 armies to 1.
    Cautious,
    /// Attacks at 2 to 1.
    Balanced,
    /// Attacks at 3 to 2 and trades as soon as it has a set.
    Bold,
}

/// Every style, for drawing one per seat.
pub const STYLES: [Style; 3] = [Style::Cautious, Style::Balanced, Style::Bold];

/// A simulation player, or the house that plays for an absent one.
#[derive(Debug, Clone, Copy)]
pub struct Bot {
    /// How it plays.
    pub style: Style,
    /// The house: plays cautiously and never attacks.
    pub house: bool,
}

impl Bot {
    /// Spare armies over defending ones before an attack is worth it; or a lead of this many armies, which breaks
    /// a stand-off between two big stacks (each set pays more than the last, R15, so stacks only grow).
    fn odds(&self) -> (f64, u16) {
        match self.style {
            Style::Cautious => (3.0, 30),
            Style::Balanced => (2.0, 15),
            Style::Bold => (1.5, 5),
        }
    }

    /// A territory nobody holds yet, in the region where the seat holds the largest share; the smallest region
    /// when it holds none (R7).
    pub fn claim(&self, t: &Table, seat: Seat, rng: &mut StdRng) -> Land {
        let w = &t.world;
        let free = |r: u8| w.lands_in(r).filter(|&l| t.owner[usize::from(l)].is_none()).collect::<Vec<_>>();
        let share = |r: u8| {
            let size = w.lands_in(r).count();
            let mine = w.lands_in(r).filter(|&l| t.owner[usize::from(l)] == Some(seat)).count();
            (mine * 1000 / size, usize::MAX - size)
        };
        let region = (0..w.regions.len() as u8).filter(|&r| !free(r).is_empty()).max_by_key(|&r| share(r)).expect("a land is free");
        let lands = free(region);
        lands[rng.random_range(0..lands.len())]
    }

    /// Where the next army goes: the own territory with the best odds against its weakest enemy neighbour, so the
    /// armies gather where the next attack starts (R12). Adding an army only raises those odds, so one turn's
    /// armies all go to one territory.
    pub fn place(&self, t: &Table, seat: Seat) -> Land {
        let odds = |l: Land| {
            let weakest = t.world.neighbours(l).iter().filter(|&&n| t.owner[usize::from(n)] != Some(seat)).map(|&n| t.armies[usize::from(n)]).min();
            weakest.map_or(-1, |w| i64::from(t.armies[usize::from(l)]) * 1000 / i64::from(w.max(1)))
        };
        self.own(t, seat).max_by_key(|&l| odds(l)).expect("a seat that places holds a territory")
    }

    /// Three cards to trade: when the seat must (R14, R22); a bold bot also whenever it holds a set.
    pub fn trade(&self, t: &Table, seat: Seat) -> Option<[usize; 3]> {
        if !t.must_trade(seat) && (self.style != Style::Bold || t.placed) {
            return None;
        }
        let hand = &t.hands[usize::from(seat)];
        let n = hand.len();
        (0..n).flat_map(|a| (a + 1..n).flat_map(move |b| (b + 1..n).map(move |c| [a, b, c]))).find(|&p| is_set(p.map(|i| hand[i])))
    }

    /// The next roll: first an attack that takes the last territory of a region or of a player, then the best
    /// odds, if they are good enough for the style; always with every die allowed (R17–R18). The house never attacks.
    pub fn attack(&self, t: &Table, seat: Seat) -> Option<(Land, Land, u8)> {
        if self.house {
            return None;
        }
        let mut best: Option<((bool, i64), Land, Land)> = None;
        for from in self.own(t, seat) {
            for &to in t.world.neighbours(from) {
                if t.can_attack(seat, from, to).is_err() {
                    continue;
                }
                let (spare, defending) = (t.armies[usize::from(from)] - 1, t.armies[usize::from(to)]);
                let ratio = f64::from(spare) / f64::from(defending);
                let (odds, lead) = self.odds();
                if ratio < odds && spare < defending.saturating_add(lead) {
                    continue;
                }
                let key = (self.decisive(t, seat, to), (ratio * 1000.0) as i64);
                if best.is_none_or(|(k, ..)| key > k) {
                    best = Some((key, from, to));
                }
            }
        }
        best.map(|(_, from, to)| (from, to, t.attack_dice(from)))
    }

    /// Taking `to` completes a region for the seat or takes its owner's last territory.
    fn decisive(&self, t: &Table, seat: Seat, to: Land) -> bool {
        let region = t.world.lands[usize::from(to)].region;
        let rest_mine = t.world.lands_in(region).filter(|&l| l != to).all(|l| t.owner[usize::from(l)] == Some(seat));
        let owner = t.owner[usize::from(to)];
        rest_mine || owner.is_some_and(|o| t.lands_of(o) == 1)
    }

    /// Armies to move into a captured territory: all but one when the territory left behind faces no enemy,
    /// else the least allowed (R20).
    pub fn occupy(&self, t: &Table) -> u16 {
        let o = t.occupying.expect("a territory waits for its armies");
        let seat = t.owner[usize::from(o.to)];
        let exposed = t.world.neighbours(o.from).iter().any(|&n| t.owner[usize::from(n)] != seat);
        if exposed { o.min } else { t.armies[usize::from(o.from)] - 1 }
    }

    /// The one move at the end of the turn: everything but one from the strongest territory that faces no enemy
    /// to a neighbour of its own that does (R23).
    pub fn fortify(&self, t: &Table, seat: Seat) -> Option<(Land, Land, u16)> {
        let faces = |l: Land| t.world.neighbours(l).iter().any(|&n| t.owner[usize::from(n)] != Some(seat));
        let from = self.own(t, seat).filter(|&l| !faces(l) && t.armies[usize::from(l)] > 1).max_by_key(|&l| t.armies[usize::from(l)])?;
        let to = t.world.neighbours(from).iter().copied().find(|&n| faces(n))?;
        Some((from, to, t.armies[usize::from(from)] - 1))
    }

    /// For the two-player setup: the neutral territory next to the most enemy armies, to block them (R27).
    pub fn neutral(&self, t: &Table, seat: Seat) -> Option<Land> {
        let neutral = t.neutral?;
        let near = |l: Land| -> u32 {
            t.world.neighbours(l).iter().filter(|&&n| !matches!(t.owner[usize::from(n)], Some(o) if o == seat || o == neutral)).map(|&n| u32::from(t.armies[usize::from(n)])).sum()
        };
        self.own(t, neutral).max_by_key(|&l| near(l))
    }

    fn own<'a>(&self, t: &'a Table, seat: Seat) -> impl Iterator<Item = Land> + 'a {
        (0..t.owner.len() as Land).filter(move |&l| t.owner[usize::from(l)] == Some(seat))
    }
}
