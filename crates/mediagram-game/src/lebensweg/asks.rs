//! What a player is asked: the question and the options their phone shows.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Question {
    /// Spin: to move, at the exam, or at Lebensmitte.
    Turn,
    /// Before the first spin, each player in turn: Hochschule (branch 0) or Beruf.
    Path,
    /// A fork reached with no way picked (not on the 2021 board, where a STOP picks every way).
    Fork,
    Wedding,
    Family,
    RetireEarly,
    /// Which career card to keep (with Keep: the old one may stay).
    Career,
    /// Haus field: buy, sell or neither.
    House,
    /// Which of the two drawn houses to buy.
    HouseCard,
    /// Which house to sell.
    Sell,
    /// Geldanlage: a free number, or not now.
    Invest,
    /// Geldanlage again: one level up (Yes) or move to a free number.
    InvestAgain,
    /// An Aktion card asks who pays or is paid, or who spins against the player.
    Player,
    /// An Aktion card with A or B.
    Choice,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Opt {
    Spin,
    Branch(u8),
    Card(usize),
    Keep,
    Player(usize),
    Number(u8),
    Buy,
    Sell,
    A,
    B,
    Yes,
    No,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ask {
    pub player: usize,
    pub question: Question,
    pub options: Vec<Opt>,
}
