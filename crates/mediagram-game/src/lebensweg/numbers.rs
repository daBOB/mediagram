//! The original's money and counts (2021 edition, Hasbro F0800), and how the
//! stretched board scales them.

use super::board::MORE;

/// The original's numbers, before `more` scales the one-off ones (`Rules::once`).
/// What a field, a card or a spin pays is not scaled: the stretched board has
/// `more` times as many of those.
#[derive(Debug, Clone)]
pub struct Rules {
    /// Board stretch; one-off amounts scale with it.
    pub more: f64,
    pub start_cash: i64,
    /// Hochschule, paid at once on choosing it.
    pub tuition: i64,
    /// The exam passes from this number up; below it, spin again next turn.
    pub pass_mark: u8,
    /// Ja at Hochzeit? and at Nachwuchs?, each.
    pub family: i64,
    pub invest_price: i64,
    /// What an investment pays each time its number comes up, level by level, as printed on the
    /// original's card; the last level repeats. The board's own ladder is `Rules::invest_ladder`.
    pub invest_levels: [i64; 5],
    /// Borrowed in whole loans when the cash runs out.
    pub loan: i64,
    /// What each loan costs at the end.
    pub loan_back: i64,
    /// Every peg in the car (not the driver) at the end.
    pub peg_value: i64,
    /// At Ruhestand by order of arrival; the original seats 4, the 5th and 6th get the 4th's (user, 2026-11-22).
    /// Not scaled: the long way at Vorruhestand? cannot get `more` × its two Zahltage, and with a scaled
    /// bonus the short cut won 6 points more than on the original.
    pub bonus: [i64; 6],
}

impl Default for Rules {
    fn default() -> Self {
        Self {
            more: MORE,
            start_cash: 250_000,
            tuition: 100_000,
            pass_mark: 3,
            family: 50_000,
            invest_price: 50_000,
            invest_levels: [10_000, 20_000, 30_000, 40_000, 50_000],
            loan: 50_000,
            loan_back: 60_000,
            peg_value: 50_000,
            bonus: [200_000, 100_000, 50_000, 10_000, 10_000, 10_000],
        }
    }
}

impl Rules {
    /// A one-off amount on the stretched board: the longer path pays and
    /// charges `more` times as often, so what happens once grows with it.
    pub fn once(&self, amount: i64) -> i64 {
        (amount as f64 * self.more / 1_000.0).round() as i64 * 1_000
    }

    /// The Geldanlage card's pay-outs on this board. A stretched board has more spins, so an
    /// investment sat on its top level for longer and Geldanlage won 3 to 4 points more than on
    /// the original; with the second level twice it wins the same (measured with bots).
    /// shortcut: one extra step fits `more` 1.3, another stretch needs its own measurement.
    pub fn invest_ladder(&self) -> Vec<i64> {
        let mut ladder = self.invest_levels.to_vec();
        if self.more > 1.0 {
            ladder.insert(2, ladder[1]);
        }
        ladder
    }
}
