//! The question each phone shows and the options under it, for the edition pick and for every
//! pending decision.

use super::live::NachtwacheGame;
use super::live_phone::tile_label;
use super::rules::{PenaltyVariant, PendingDecision, TargetReason};
use crate::game::name;
use crate::protocol::{AnswerColor, ChoiceOption};
use crate::room_seats::Player;

impl NachtwacheGame {
    pub(super) fn build_options_for(&self, seat: usize, players: &[Player]) -> (Option<String>, Vec<ChoiceOption>, bool) {
        if self.choosing_edition {
            if self.player_of(seat) == self.leader {
                return (
                    Some("Welche Edition spielt ihr heute Nacht?".into()),
                    vec![
                        ChoiceOption { label: "Spuknacht (12+ · Gothic-Gruft)".into(), color: AnswerColor::Blue },
                        ChoiceOption { label: "Blutnacht (18+ · H.R. Giger Gore)".into(), color: AnswerColor::Orange },
                    ],
                    false,
                );
            }
            return (Some("Die Spielleitung wählt die Edition …".into()), Vec::new(), false);
        }

        let Some(pending) = &self.state.pending else {
            return (None, Vec::new(), false);
        };
        let ed = self.state.config.edition;

        match pending {
            PendingDecision::HostObedience { event, pending_seats, .. } => {
                if pending_seats.contains(&seat) {
                    (
                        Some(event.line.clone()),
                        vec![ChoiceOption {
                            label: "JA, MEIN WÄCHTER!".into(),
                            color: AnswerColor::Orange,
                        }],
                        true,
                    )
                } else {
                    (Some("Du hast geantwortet – warte auf die anderen …".into()), Vec::new(), false)
                }
            }
            PendingDecision::RollOrEscape {
                seat: s,
                in_black_hole,
                max_dice,
                can_use_escape_card,
            } if *s == seat => {
                if *in_black_hole {
                    let mut opts = vec![ChoiceOption {
                        label: format!("Ausbruch würfeln (du brauchst eine {})", self.state.seats[seat].number),
                        color: AnswerColor::Blue,
                    }];
                    if *can_use_escape_card {
                        opts.push(ChoiceOption {
                            label: "Flucht-Schicksalkarte einsetzen".into(),
                            color: AnswerColor::Yellow,
                        });
                    }
                    (Some("Du steckst im Schwarzen Loch!".into()), opts, false)
                } else {
                    let mut opts = vec![ChoiceOption { label: "1 Würfel".into(), color: AnswerColor::Blue }];
                    if *max_dice >= 2 {
                        opts.push(ChoiceOption { label: "2 Würfel".into(), color: AnswerColor::Orange });
                    }
                    let prompt = if self.state.seats[seat].can_enter_gate() {
                        "Alle 6 Schlüssel! Lauf zur Pforte!"
                    } else {
                        "Du bist dran – wie viele Würfel?"
                    };
                    (Some(prompt.into()), opts, false)
                }
            }
            PendingDecision::ChooseMove { seat: s, roll, options } if *s == seat => {
                let opts = options
                    .iter()
                    .enumerate()
                    .map(|(i, &tid)| ChoiceOption {
                        label: tile_label(&self.state, tid, ed),
                        color: AnswerColor::ALL[i % 4],
                    })
                    .collect();
                (Some(format!("Gewürfelt: {roll} – wohin ziehst du?")), opts, false)
            }
            PendingDecision::ChooseFlyTarget { seat: s, targets } if *s == seat => {
                let opts = targets
                    .iter()
                    .enumerate()
                    .map(|(i, &tid)| ChoiceOption {
                        label: tile_label(&self.state, tid, ed),
                        color: AnswerColor::ALL[i % 4],
                    })
                    .collect();
                (Some("Fliegen! Zu welchem Reich springst du?".into()), opts, false)
            }
            PendingDecision::ChooseDuelTarget { seat: s, targets } if *s == seat => {
                let opts = targets
                    .iter()
                    .enumerate()
                    .map(|(i, &t)| ChoiceOption {
                        label: format!("{} (#{})", name(players, self.player_of(t)), self.state.seats[t].number),
                        color: AnswerColor::ALL[i % 4],
                    })
                    .collect();
                (Some("Duell! Wen forderst du heraus?".into()), opts, false)
            }
            PendingDecision::ChooseTargetPlayer { seat: s, reason, targets } if *s == seat => {
                let prompt = match reason {
                    TargetReason::BanishToBlackHole | TargetReason::ChosenOneBanish => "Wen verbannst du ins Schwarze Loch?",
                    TargetReason::ReturnOneKey => "Wer muss einen Schlüssel zurücklegen?",
                    TargetReason::BountyMark => "Wen belegst du mit dem Kopfgeld?",
                    TargetReason::PassBlackKeyInner => "Wem schiebst du den Schwarzen Schlüssel zu?",
                };
                let opts = targets
                    .iter()
                    .enumerate()
                    .map(|(i, &t)| ChoiceOption {
                        label: format!("{} (#{})", name(players, self.player_of(t)), self.state.seats[t].number),
                        color: AnswerColor::ALL[i % 4],
                    })
                    .collect();
                (Some(prompt.into()), opts, false)
            }
            PendingDecision::ChoosePenalty { seat: s, variant, .. } if *s == seat => {
                let opts = match variant {
                    PenaltyVariant::GravestoneOrKey => vec![
                        ChoiceOption { label: "Zurück zum Grabstein & 1× aussetzen".into(), color: AnswerColor::Blue },
                        ChoiceOption { label: "1 Schlüssel zurücklegen".into(), color: AnswerColor::Orange },
                    ],
                    PenaltyVariant::RevealOrRollKeys => vec![
                        ChoiceOption { label: "Schlüsselhalter dauerhaft aufdecken".into(), color: AnswerColor::Blue },
                        ChoiceOption { label: "Würfeln & so viele Schlüssel abgeben".into(), color: AnswerColor::Orange },
                    ],
                };
                (Some("Qual der Wahl – wähle deine Strafe!".into()), opts, false)
            }
            PendingDecision::ChooseRouletteNumber { picker, variant } if *picker == seat => {
                let prompt = if *variant == 3 {
                    "Glücks-Roulette! Nenne eine Zahl (1–6) für 2 Bonuszüge:"
                } else {
                    "Schicksals-Roulette! Nenne eine Zahl (1–6) für die Strafe:"
                };
                let opts = (1..=6)
                    .map(|n| ChoiceOption {
                        label: format!("Nummer {n}"),
                        color: AnswerColor::ALL[(n - 1) % 4],
                    })
                    .collect();
                (Some(prompt.into()), opts, false)
            }
            _ => (None, Vec::new(), false),
        }
    }
}
