//! Schicksalkarten (Fate cards): the mechanical effect each one has, and the card itself.

use serde::Deserialize;

use super::cards::{CardSkin, Edition};

/// Mechanical effect of a Schicksalkarte (Fate Card).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum FateEffect {
    EscapeBlackHole {
        pass_after: String,
    },
    Immunity {
        pass_after: String,
    },
    CounterSteal {
        target_realm: u8,
    },
    SocialStartleStealKey,
    GravestoneStealTime {
        target_realm: u8,
    },
    NumberBonusTurns {
        player_number: u8,
        turns: u8,
    },
    AllReturnRealmKey {
        target_realm: u8,
        skip_if_missing: u8,
    },
    NumberRoulette {
        picker: String,
        variant: u8,
    },
    BurnKeysEachPlayer,
    BurnKeysEachRealm,
    ReturnOnePlayerKey,
    CursePlague,
    CurseNoFlyRight,
    BountyMark,
    PassBlackKeyInner,
    AllToDuel,
    LeftNeighborsDuel,
    RightAndLeft,
    BanishAny,
    BanishSelf,
    AllBackSteps {
        steps: u8,
    },
    ChoiceAllPenalty {
        variant: String,
    },
    DiceTrial {
        variant: String,
    },
}

#[derive(Debug, Clone, Deserialize)]
pub struct FateCard {
    pub id: String,
    #[serde(flatten)]
    pub effect: FateEffect,
    #[serde(default)]
    pub keep: bool,
    #[serde(default)]
    pub secret: bool,
    #[serde(default)]
    pub social: bool,
    pub teen: CardSkin,
    pub adult: CardSkin,
}

impl FateCard {
    pub fn skin(&self, edition: Edition) -> &CardSkin {
        match edition {
            Edition::Teen => &self.teen,
            Edition::Adult => &self.adult,
        }
    }
}
