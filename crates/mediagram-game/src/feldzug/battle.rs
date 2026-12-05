//! Attacking: who may attack where (R9, R17), the dice (R18), who loses (R19), moving into a captured
//! territory (R20), and the cards of a beaten player (R22).

use rand::rngs::StdRng;
use rand::Rng;

use super::table::{Occupy, Table};
use super::{Illegal, Land, Seat};

/// One roll of an attack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Battle {
    /// The attacker's dice as rolled.
    pub attack: Vec<u8>,
    /// The defender's dice as rolled.
    pub defend: Vec<u8>,
    /// Armies lost: (the attacker, the defender).
    pub lost: (u8, u8),
    /// The defender's last army fell; the territory is the attacker's and waits for its armies.
    pub captured: bool,
    /// The seat that lost its last territory with this roll.
    pub eliminated: Option<Seat>,
}

/// Armies lost by (the attacker, the defender): the highest dice are compared, then the next highest; the
/// higher die wins and a tie goes to the defender (R19).
pub fn losses(attack: &[u8], defend: &[u8]) -> (u8, u8) {
    let sorted = |dice: &[u8]| {
        let mut d = dice.to_vec();
        d.sort_unstable_by(|a, b| b.cmp(a));
        d
    };
    let (a, d) = (sorted(attack), sorted(defend));
    a.iter().zip(&d).fold((0, 0), |(lost_a, lost_d), (x, y)| if x > y { (lost_a, lost_d + 1) } else { (lost_a + 1, lost_d) })
}

impl Table {
    /// Dice an attack from `from` may roll: one fewer than its armies, at most 3 (R18).
    pub fn attack_dice(&self, from: Land) -> u8 {
        self.armies[usize::from(from)].saturating_sub(1).min(3) as u8
    }

    /// Dice the defence of `to` rolls at most: 2 with 2 or more armies, else 1 (R18).
    pub fn defend_dice(&self, to: Land) -> u8 {
        self.armies[usize::from(to)].clamp(1, 2) as u8
    }

    /// Whether the seat may attack `to` from `from` now: armies placed and sets traded first (R9, R14), not
    /// after fortifying (R9), a captured territory occupied first (R20), from its own territory with at least
    /// 2 armies into a linked one of someone else's (R17).
    pub fn can_attack(&self, seat: Seat, from: Land, to: Land) -> Result<(), Illegal> {
        let (f, t) = (self.check_land(from)?, self.check_land(to)?);
        if self.occupying.is_some() {
            return Err(Illegal::MustOccupy);
        }
        if self.reserve[usize::from(seat)] > 0 || self.fortified {
            return Err(Illegal::NotNow);
        }
        if self.must_trade(seat) {
            return Err(Illegal::MustTrade);
        }
        if self.owner[f] != Some(seat) {
            return Err(Illegal::NotYours);
        }
        if self.owner[t] == Some(seat) {
            return Err(Illegal::OwnLand);
        }
        if !self.world.linked(from, to) {
            return Err(Illegal::NotLinked);
        }
        if self.armies[f] < 2 {
            return Err(Illegal::TooFew);
        }
        Ok(())
    }

    /// One roll with `dice` attacking dice; the defence always rolls as many as it may (my call: the rulebook
    /// lets the defender choose 1 or 2, which would mean waiting on a second phone every roll).
    pub fn attack(&mut self, seat: Seat, from: Land, to: Land, dice: u8, rng: &mut StdRng) -> Result<Battle, Illegal> {
        self.can_attack(seat, from, to)?;
        if dice == 0 {
            return Err(Illegal::TooFew);
        }
        if dice > self.attack_dice(from) {
            return Err(Illegal::TooMany);
        }
        let mut roll = |n: u8| (0..n).map(|_| rng.random_range(1..=6)).collect::<Vec<u8>>();
        let (attack, defend) = (roll(dice), roll(self.defend_dice(to)));
        self.attack_with(seat, from, to, &attack, &defend)
    }

    /// One roll with the dice given, for tests and for dice the host rolled before.
    pub fn attack_with(&mut self, seat: Seat, from: Land, to: Land, attack: &[u8], defend: &[u8]) -> Result<Battle, Illegal> {
        self.can_attack(seat, from, to)?;
        if attack.is_empty() || defend.is_empty() {
            return Err(Illegal::TooFew);
        }
        if attack.len() > usize::from(self.attack_dice(from)) || defend.len() > usize::from(self.defend_dice(to)) {
            return Err(Illegal::TooMany);
        }
        let lost = losses(attack, defend);
        let (f, t) = (usize::from(from), usize::from(to));
        self.armies[f] -= u16::from(lost.0);
        self.armies[t] -= u16::from(lost.1);
        let captured = self.armies[t] == 0;
        let mut eliminated = None;
        if captured {
            let beaten = self.owner[t].replace(seat).expect("an attacked territory is held");
            self.occupying = Some(Occupy { from, to, min: attack.len() as u16 });
            self.captured = true;
            if self.lands_of(beaten) == 0 {
                eliminated = Some(beaten);
                self.take_cards(seat, beaten);
            }
        }
        Ok(Battle { attack: attack.to_vec(), defend: defend.to_vec(), lost, captured, eliminated })
    }

    /// The beaten seat's cards go to the winner; 6 or more must be traded down at once (R22).
    fn take_cards(&mut self, winner: Seat, beaten: Seat) {
        let cards = std::mem::take(&mut self.hands[usize::from(beaten)]);
        let hand = &mut self.hands[usize::from(winner)];
        hand.extend(cards);
        if hand.len() >= self.rules.trade_down_from {
            self.trading_down = true;
        }
    }

    /// Moves `armies` into the captured territory: at least as many as the last roll's dice, and one stays
    /// behind (R20).
    pub fn occupy(&mut self, armies: u16) -> Result<(), Illegal> {
        let Some(o) = self.occupying else { return Err(Illegal::NotNow) };
        let from = usize::from(o.from);
        if armies < o.min {
            return Err(Illegal::TooFew);
        }
        if armies >= self.armies[from] {
            return Err(Illegal::TooMany);
        }
        self.armies[from] -= armies;
        self.armies[usize::from(o.to)] += armies;
        self.occupying = None;
        Ok(())
    }
}
