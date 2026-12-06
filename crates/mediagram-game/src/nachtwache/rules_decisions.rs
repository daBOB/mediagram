//! What the engine waits on (`PendingDecision`), what a player answers (`Decision`), and what
//! each state transition reports (`GameEvent`).

use super::board::{Realm, TileId};
use super::host_director::HostEvent;
use super::rules::GameOutcome;

/// What player input the engine is waiting on right now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PendingDecision {
    /// Active player chooses 1 or 2 dice to roll (or Black Hole escape action).
    RollOrEscape {
        seat: usize,
        in_black_hole: bool,
        max_dice: u8,
        can_use_escape_card: bool,
    },
    /// Active player chooses a destination tile from the legal moves for `roll`.
    ChooseMove {
        seat: usize,
        roll: u8,
        options: Vec<TileId>,
    },
    /// Active player landed on a Fly stone and chooses which other Fly stone to jump to.
    ChooseFlyTarget {
        seat: usize,
        targets: Vec<TileId>,
    },
    /// Active player landed on a Duel stone and chooses an opponent to challenge.
    ChooseDuelTarget {
        seat: usize,
        targets: Vec<usize>,
    },
    /// Fate card or Host Decree asks `seat` to choose a target player.
    ChooseTargetPlayer {
        seat: usize,
        reason: TargetReason,
        targets: Vec<usize>,
    },
    /// Fate card "Qual der Wahl" asks `seat` to choose option A (0) or option B (1).
    ChoosePenalty {
        seat: usize,
        variant: PenaltyVariant,
        remaining_seats: Vec<usize>,
    },
    /// Fate card "Nummer wählen" asks `picker` to call a number `1..=6`.
    ChooseRouletteNumber {
        picker: usize,
        variant: u8,
    },
    /// Host Obedience Check: all listed seats must respond (slowest / missed gets punished).
    HostObedience {
        event: HostEvent,
        pending_seats: Vec<usize>,
        responded_order: Vec<usize>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetReason {
    BanishToBlackHole,
    ReturnOneKey,
    BountyMark,
    PassBlackKeyInner,
    ChosenOneBanish,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PenaltyVariant {
    /// 0: return to own gravestone & skip 1 turn · 1: return 1 key to board
    GravestoneOrKey,
    /// 0: expose key rack permanently · 1: roll 1 die & return up to that many keys
    RevealOrRollKeys,
}

/// Player decision sent to `GameState::apply_decision`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    /// Roll `1` or `2` dice (ignored when in Black Hole — always 1 die).
    RollDice(u8),
    /// Spend a kept Escape Fate card to leave the Black Hole immediately.
    UseEscapeCard,
    /// Move to one of the legal `TileId`s.
    MoveTo(TileId),
    /// Jump to one of the other Fly stones.
    FlyTo(TileId),
    /// Pick a target seat (for Duel, Banish, ReturnKey, Bounty, PassBlackKey, ChosenOne).
    PickSeat(usize),
    /// Pick option `0` or `1` on a ChoiceAllPenalty Fate card.
    PickPenalty(u8),
    /// Call a number `1..=6` on a NumberRoulette Fate card.
    PickNumber(u8),
    /// Tap "JA, MEIN WÄCHTER!" during a Host Obedience Check.
    ObeyHost(usize),
    /// Timeout/resolve a Host Obedience Check (punishes non-responders, or slowest if everyone answered).
    FinishHostObedience,
}

/// Concise event emitted by state transitions (drives TV banners, animations, sound cues, & sim telemetry).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameEvent {
    DiceRolled { seat: usize, dice: Vec<u8>, total: u8 },
    Moved { seat: usize, from: TileId, to: TileId },
    KeyGained { seat: usize, realm: Realm },
    KeyReturned { seat: usize, realm: Realm },
    KeyStolen { winner: usize, loser: usize, realm: Option<Realm>, was_black_key: bool },
    CounterStealTriggered { defender: usize, attacker: usize },
    BlackKeyTaken { seat: usize },
    BlackKeyPassed { from: usize, to: usize },
    PlaguePassed { from: usize, to: usize },
    DuelResolved { attacker: usize, defender: usize, roll_a: u8, roll_d: u8, winner: usize },
    Banished { seat: usize, to: TileId },
    EscapedBlackHole { seat: usize, reason: &'static str },
    FateDrawn { seat: usize, card_id: String },
    TimeDrawn { seat: usize, card_id: String, expired: bool },
    TimePlayed { seat: usize, card_id: String },
    HostAppeared(HostEvent),
    FearDrawn { seat: usize, drew_own: bool, owner_seat: usize },
    GameEnded(GameOutcome),
}
