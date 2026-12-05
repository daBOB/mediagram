//! Trading a set of cards for armies (R13–R16, R22) and drawing a card.

use rand::rngs::StdRng;
use rand::seq::SliceRandom;

use super::cards::{is_set, set_value, Card};
use super::table::Table;
use super::{Illegal, Land, Seat};

/// What a traded set paid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Traded {
    /// Armies into the reserve, by the number of sets traded before (R15).
    pub armies: u16,
    /// The territory that got the extra armies of a card showing it (R16), already placed there.
    pub bonus_land: Option<Land>,
}

impl Table {
    /// A set must be traded before anything else: 5 or more cards at the beginning of the turn (R14), or more
    /// than 4 after taking a beaten player's cards (R22).
    pub fn must_trade(&self, seat: Seat) -> bool {
        let hand = self.hands[usize::from(seat)].len();
        (!self.placed && hand >= self.rules.must_trade_at) || (self.trading_down && hand > self.rules.trade_down_to)
    }

    /// Trades the cards at `picks` in the seat's hand: before its first army of the turn is placed (R14), or
    /// while it must trade down (R22). The armies go into the reserve; if a card shows a territory the seat holds,
    /// 2 more go onto it at once, for the first such card picked and once a turn (R16).
    pub fn trade(&mut self, seat: Seat, picks: [usize; 3]) -> Result<Traded, Illegal> {
        let s = usize::from(seat);
        let hand = &self.hands[s];
        let distinct = picks[0] != picks[1] && picks[1] != picks[2] && picks[0] != picks[2];
        if !distinct || picks.iter().any(|&p| p >= hand.len()) {
            return Err(Illegal::NotASet);
        }
        let down = self.trading_down && hand.len() > self.rules.trade_down_to;
        if self.placed && !down {
            return Err(Illegal::NotNow);
        }
        let cards = picks.map(|p| hand[p]);
        if !is_set(cards) {
            return Err(Illegal::NotASet);
        }
        let armies = set_value(&self.rules, self.sets_traded);
        self.sets_traded += 1;
        self.reserve[s] += armies;
        let bonus_land = if self.land_bonus_used { None } else { self.own_card_land(seat, &cards) };
        if let Some(land) = bonus_land {
            self.armies[usize::from(land)] += self.rules.land_card_armies;
            self.land_bonus_used = true;
        }
        let mut sorted = picks;
        sorted.sort_unstable_by(|a, b| b.cmp(a));
        for p in sorted {
            self.hands[s].remove(p);
        }
        self.traded.extend(cards);
        if self.hands[s].len() <= self.rules.trade_down_to {
            self.trading_down = false;
        }
        Ok(Traded { armies, bonus_land })
    }

    /// The first of `cards` that shows a territory the seat holds.
    fn own_card_land(&self, seat: Seat, cards: &[Card; 3]) -> Option<Land> {
        cards.iter().find_map(|c| match *c {
            Card::Land { land, .. } if self.owner[usize::from(land)] == Some(seat) => Some(land),
            _ => None,
        })
    }

    /// The top card; when the pile is empty, the traded sets are shuffled into a new one first. The rulebook says
    /// nothing on an empty pile (my call).
    pub(crate) fn draw(&mut self, rng: &mut StdRng) -> Option<Card> {
        if self.deck.is_empty() {
            self.deck = std::mem::take(&mut self.traded);
            self.deck.shuffle(rng);
        }
        self.deck.pop()
    }
}
