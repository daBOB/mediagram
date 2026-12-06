//! The cards: one per territory with one of three figures, and two wild cards (R4); what makes a set (R13)
//! and what a set pays (R15).

use super::numbers::Rules;
use super::world::World;
use super::Land;

/// The figure on a territory card: the tin soldier, the rider, the cannon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Design {
    /// One army on the board (R3).
    Soldier,
    /// Five armies on the board (R3).
    Rider,
    /// Ten armies on the board (R3).
    Cannon,
}

const DESIGNS: [Design; 3] = [Design::Soldier, Design::Rider, Design::Cannon];

/// A card of the deck (R4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Card {
    /// Shows one territory and one figure.
    Land {
        /// The territory shown; holding it pays extra when the card is traded (R16).
        land: Land,
        /// The figure shown, for making sets (R13).
        design: Design,
    },
    /// Shows all three figures and no territory.
    Wild,
}

/// The whole deck, unshuffled: one card per territory, the figures in turn by territory, so each figure is on
/// a third of the cards (14 each on a 42-territory map), then the two wild cards (R4).
pub fn deck(world: &World) -> Vec<Card> {
    (0..world.lands.len())
        .map(|i| Card::Land { land: i as Land, design: DESIGNS[i % 3] })
        .chain([Card::Wild, Card::Wild])
        .collect()
}

/// Three cards of one figure, one of each figure, or any two with a wild card (R13).
pub fn is_set(cards: [Card; 3]) -> bool {
    let designs: Vec<Design> = cards.iter().filter_map(|c| match c { Card::Land { design, .. } => Some(*design), Card::Wild => None }).collect();
    match designs.as_slice() {
        [a, b, c] => (a == b && b == c) || (a != b && b != c && a != c),
        _ => true,
    }
}

/// What the next set pays when `sets_traded` sets have been traded by anyone before it (R15).
pub fn set_value(rules: &Rules, sets_traded: u16) -> u16 {
    let printed = rules.set_values.len() as u16;
    match rules.set_values.get(usize::from(sets_traded)) {
        Some(&value) => value,
        None => rules.set_values[rules.set_values.len() - 1] + rules.set_step * (sets_traded + 1 - printed),
    }
}
