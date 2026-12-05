//! The adaptive Host timeline: when Der Nachtwächter appears, by remaining-clock percentage,
//! and what he says in each edition.

use super::board::Realm;
use super::host_director::{HostBeat, HostEventKind};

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
