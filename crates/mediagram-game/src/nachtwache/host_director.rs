//! Adaptive Host Director for *Der Nachtwächter* (Spuknacht 12+ & Blutnacht 18+).
//!
//! Replaces the brittle hardcoded 49-minute linear DVD track with a state-aware,
//! clock-percentage-driven director that scales smoothly across `Kurz` (30m),
//! `Normal` (60m), and `Lang` (90m), accelerates through the 4 Host cape-shedding
//! stages (`100% -> 70% -> 40% -> 15% -> 0%`), and reacts to actual board state
//! (inner-ring trespassers, Black Hole prisoners, key leaders, Chosen One).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::board::Realm;
use super::cards::Edition;

/// Which visual/thematic Host stage is active based on remaining clock percentage.
pub fn host_phase_for_pct(rem_pct: u8) -> u8 {
    match rem_pct {
        70..=100 => 1, // Im Mantel
        40..=69 => 2,  // Der Mantel fällt
        15..=39 => 3,  // Der Zorn
        _ => 4,        // Ohne Mantel (Die letzte Stunde)
    }
}

/// Mechanical kind of a Host interruption.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export, rename = "NachtwacheHostEventKind")]
pub enum HostEventKind {
    /// Opening welcome & selection of *Der Auserwählte*.
    OpeningChosenOne,
    /// Everyone not in a Black Hole must tap "JA, MEIN WÄCHTER!" before the clock expires.
    ObedienceCheck,
    /// Punishes anyone currently on a Spoke or Inner Ring without all 6 distinct key colors.
    InnerRingReckoning,
    /// Frees all players currently trapped in a Black Hole.
    BlackHoleAmnesty,
    /// Banishes the player holding the highest player number (or active player) to a Black Hole.
    BanishNumber { number: u8 },
    /// Realm spotlight: opens a window for `realm_spotlight_roll` Time cards & grants a realm roll.
    RealmSpotlight { realm: Realm },
    /// *Der Auserwählte* must pick one player to banish to a Black Hole.
    ChosenOneBanish,
    /// The player with the most distinct keys must return 1 key to the board.
    LeaderKeyTax,
    /// Rubber-band boon: the player(s) with the fewest distinct keys receive a missing key!
    UnderdogGift,
    /// Everyone gives 1 Time card (if any) to their left neighbor; transfers *Der Auserwählte* left.
    PassTheCurse,
    /// Urgent late-game warning (Host sheds the last shreds of the cape).
    FinalWarning,
}

/// One scheduled beat on the adaptive percentage timeline (`pct` = remaining clock %).
#[derive(Debug, Clone, Copy)]
pub struct HostBeat {
    pub pct: u8,
    pub kind: HostEventKind,
    pub line_teen: &'static str,
    pub line_adult: &'static str,
}

/// An active Host interruption currently playing on the TV & phones.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "NachtwacheHostEvent")]
pub struct HostEvent {
    pub phase: u8,
    pub kind: HostEventKind,
    pub line: String,
    pub affected_seats: Vec<u8>,
    pub requires_obedience: bool,
}

/// 18 dramatic Host appearances distributed from 96% down to 4% remaining clock,
/// accelerating noticeably in Phase 3 & Phase 4 so the finale feels electric.
pub const HOST_SCHEDULE: &[HostBeat] = &[
    HostBeat {
        pct: 96,
        kind: HostEventKind::OpeningChosenOne,
        line_teen: "Willkommen in meiner Gruft! Die Uhr läuft – und einer von euch wird heute mein Auserwählter sein.",
        line_adult: "Willkommen im Schlachthaus der Zeit! Sechs Schlüssel, eine Pforte – und mein Auserwählter wird mir dienen.",
    },
    HostBeat {
        pct: 89,
        kind: HostEventKind::ObedienceCheck,
        line_teen: "HALT! Wer hat euch erlaubt zu atmen?! Antwortet mir – SOFORT!",
        line_adult: "STILLGESTANDEN, WÜRMER! Knie nieder und schwöre mir Gehorsam – JETZT!",
    },
    HostBeat {
        pct: 82,
        kind: HostEventKind::RealmSpotlight { realm: Realm::Purple },
        line_teen: "Die Spiegelkammer erwacht! Wer den Mut hat, sucht seinen Schlüssel im violetten Nebel.",
        line_adult: "Der Puppenkeller öffnet seine Lider! Schau genau hin – die Puppen sehen dich zuerst.",
    },
    HostBeat {
        pct: 75,
        kind: HostEventKind::UnderdogGift,
        line_teen: "Wie erbärmlich langsam ihr seid! Der Schwächste unter euch bekommt einen Schlüssel – strengt euch an!",
        line_adult: "Erbärmliche Beute! Der Ärmste bekommt einen Schlüssel geschenkt – damit die Jagd interessanter wird!",
    },
    // Phase 2 begins at 70% (Der Mantel fällt)
    HostBeat {
        pct: 68,
        kind: HostEventKind::InnerRingReckoning,
        line_teen: "Der Mantel fällt! Wer schleicht da ohne alle sechs Schlüssel im inneren Ring herum?! Zurück!",
        line_adult: "Weg mit dem Mantel! Wer wagt es, unvollständig meinen inneren Kreis zu entweihen?!",
    },
    HostBeat {
        pct: 61,
        kind: HostEventKind::RealmSpotlight { realm: Realm::Orange },
        line_teen: "Der Aschenhain glüht auf! Wer im Aschenhain steht, schnappt sich einen Schlüssel!",
        line_adult: "Der Scheiterhaufen brennt! Wer in der Asche steht, reißt einen Schlüssel aus der Glut!",
    },
    HostBeat {
        pct: 55,
        kind: HostEventKind::BlackHoleAmnesty,
        line_teen: "Genug gejammert in der Finsternis – ich lasse alle Gefangenen aus den Schwarzen Löchern frei!",
        line_adult: "Kriecht aus dem Abgrund hervor! Ich bin noch nicht fertig mit euch.",
    },
    HostBeat {
        pct: 49,
        kind: HostEventKind::ObedienceCheck,
        line_teen: "STOPP! Alle Augen auf die Pforte! Zeigt mir euren Respekt – SOFORT!",
        line_adult: "AUF DIE KNIE! Wer zu langsam zuckt, gehört heute Nacht mir!",
    },
    HostBeat {
        pct: 43,
        kind: HostEventKind::ChosenOneBanish,
        line_teen: "Mein Auserwählter! Wähle einen deiner Freunde – und schicke ihn ins Schwarze Loch!",
        line_adult: "Mein Auserwählter! Zeige auf ein Opfer und wirf es mir in den Schlund!",
    },
    // Phase 3 begins at 40% (Der Zorn)
    HostBeat {
        pct: 37,
        kind: HostEventKind::RealmSpotlight { realm: Realm::Blue },
        line_teen: "Der Nebelforst heult! Wer dort steht, reißt sich einen blauen Schlüssel unter den Nagel!",
        line_adult: "Der Schlachtgrund erwacht! Wer im blauen Nebel steht, nimmt sich seinen Blutzoll!",
    },
    HostBeat {
        pct: 32,
        kind: HostEventKind::UnderdogGift,
        line_teen: "Ein letztes Geschenk aus Mitleid! Wer am wenigsten Schlüssel hat, nimmt sich jetzt einen!",
        line_adult: "Blut für die Schwachen! Wer am wenigsten Schlüssel trägt, krallt sich einen neuen!",
    },
    HostBeat {
        pct: 27,
        kind: HostEventKind::PassTheCurse,
        line_teen: "Zeit für frischen Wind! Gebt eine Zeitkarte nach links weiter – und ein neuer Auserwählter tritt vor!",
        line_adult: "Tauscht euer Gift nach links! Mein alter Auserwählter langweilt mich – der Nächste!",
    },
    HostBeat {
        pct: 22,
        kind: HostEventKind::RealmSpotlight { realm: Realm::Yellow },
        line_teen: "Die Sandgruft knarrt auf! Wer dort steht, greift sich einen gelben Schlüssel!",
        line_adult: "Das Beinhaus bricht auf! Wer zwischen den Knochen steht, nimmt den gelben Schlüssel!",
    },
    HostBeat {
        pct: 17,
        kind: HostEventKind::ObedienceCheck,
        line_teen: "MEIN ZORN ERWACHT! Ihr habt kaum noch Zeit – ANTWORTET MIR!",
        line_adult: "MEIN ZORN FRISST DIE UHR! Schwört mir Gehorsam – oder verrottet im Loch!",
    },
    // Phase 4 begins at 15% (Ohne Mantel · Die letzte Stunde)
    HostBeat {
        pct: 14,
        kind: HostEventKind::InnerRingReckoning,
        line_teen: "Die letzte Stunde schlägt! Niemand betritt meine Pforte ohne alle sechs Schlüssel!",
        line_adult: "OHNE MANTEL, OHNE GNADE! Wer unbewaffnet im inneren Ring steht, fliegt in den Abgrund!",
    },
    HostBeat {
        pct: 10,
        kind: HostEventKind::RealmSpotlight { realm: Realm::Green },
        line_teen: "Der Moorfriedhof brodelt! Alle Gefangenen frei – und wer im Moor steht, greift sich Grün!",
        line_adult: "Die Leichengrube bricht auf! Raus aus den Löchern – wer im grünen Schlamm steht, nimmt Grün!",
    },
    HostBeat {
        pct: 6,
        kind: HostEventKind::RealmSpotlight { realm: Realm::Red },
        line_teen: "Der Blutsaal flackert ein letztes Mal! Wer schafft es noch vor die Pforte?!",
        line_adult: "Das Adergewölbe pulsiert! Nur noch Atemzüge bis Mitternacht!",
    },
    HostBeat {
        pct: 3,
        kind: HostEventKind::FinalWarning,
        line_teen: "DIE LETZTEN SEKUNDEN! Meine Pforte schließt sich – ihr gehört gleich ALLE mir!",
        line_adult: "DIE PFORTE SCHLIESST SICH! Eure Ängste gehören mir – FÜR IMMER!",
    },
];

/// Stateful director tracking which beats have already fired and any active spotlight realm.
#[derive(Debug, Clone)]
pub struct HostDirector {
    pub next_beat: usize,
    pub current_phase: u8,
    pub active_spotlight: Option<(Realm, u32)>, // (realm, until_rem_secs)
    pub events_fired: u32,
}

impl HostDirector {
    pub fn new() -> Self {
        Self {
            next_beat: 0,
            current_phase: 1,
            active_spotlight: None,
            events_fired: 0,
        }
    }

    /// Advances the director to `remaining_secs / total_secs` and pops the next due `HostBeat`, if any.
    pub fn poll(&mut self, remaining_secs: u32, total_secs: u32) -> Option<&'static HostBeat> {
        let pct = remaining_pct(remaining_secs, total_secs);
        self.current_phase = host_phase_for_pct(pct);

        if let Some((_, until)) = self.active_spotlight {
            if remaining_secs < until {
                self.active_spotlight = None;
            }
        }

        let beat = HOST_SCHEDULE.get(self.next_beat)?;
        if pct <= beat.pct {
            self.next_beat += 1;
            self.events_fired += 1;
            if let HostEventKind::RealmSpotlight { realm } = beat.kind {
                // Spotlight stays active for 2% of total duration (36s on Kurz, 72s on Normal)
                let window = (total_secs / 50).max(20);
                self.active_spotlight = Some((realm, remaining_secs.saturating_sub(window)));
            }
            Some(beat)
        } else {
            None
        }
    }

    pub fn line_for(beat: &HostBeat, edition: Edition) -> &'static str {
        match edition {
            Edition::Teen => beat.line_teen,
            Edition::Adult => beat.line_adult,
        }
    }
}

impl Default for HostDirector {
    fn default() -> Self {
        Self::new()
    }
}

/// Remaining percentage `0..=100` (rounded up so `remaining_secs > 0` is at least 1%).
pub fn remaining_pct(remaining_secs: u32, total_secs: u32) -> u8 {
    if total_secs == 0 || remaining_secs == 0 {
        return 0;
    }
    let pct = ((u64::from(remaining_secs) * 100) / u64::from(total_secs)) as u8;
    pct.clamp(1, 100)
}
