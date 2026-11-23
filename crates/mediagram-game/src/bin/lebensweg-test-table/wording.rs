//! What the test table says: the question, the option labels, a card's effect
//! and money, in German as the game will say them.

use mediagram_game::lebensweg::board::{Kind, Stop};
use mediagram_game::lebensweg::cards::{Effect, Part, Who, CARDS};
use mediagram_game::lebensweg::turn::{Game, Opt, Question};

use crate::NAMES;

/// What a card does, in the card list's words.
pub(crate) fn effect(e: Effect) -> String {
    match e {
        Effect::Do(p) => part(p),
        Effect::Spin { per, who } => format!("Dreh × {} {}", money(per), if who == Who::One { "von einem" } else { "von der Bank" }),
        Effect::Colour { red, black } => format!("Rot {} · Schwarz {}", money(red), money(black)),
        Effect::AllSpin { prize, who } => format!("alle drehen, die höchste Zahl bekommt {} {}", money(prize), if who == Who::Each { "von jedem" } else { "von der Bank" }),
        Effect::Duel(prize) => format!("du und ein Mitspieler drehen, die höhere Zahl bekommt {} von der Bank", money(prize)),
        Effect::Choice(a, b) => format!("A {} · B {}", part(a), part(b)),
    }
}

pub(crate) fn money(a: i64) -> String {
    let digits = a.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(c);
    }
    format!("{}{out}", if a < 0 { "−" } else { "" })
}

fn part(p: Part) -> String {
    match p {
        Part::Money(a, Who::Bank) => format!("{}{} von der Bank", if a < 0 { "" } else { "+" }, money(a)),
        Part::Money(a, Who::One) if a < 0 => format!("{} an einen", money(a)),
        Part::Money(a, Who::One) => format!("+{} von einem", money(a)),
        Part::Money(a, Who::Each) if a < 0 => format!("{} an jeden", money(a)),
        Part::Money(a, Who::Each) => format!("+{} von jedem", money(a)),
        Part::PerPeg(a) => format!("{} je Mitfahrer", money(a)),
        Part::Peg => "ein Mitfahrer".into(),
    }
}

pub(crate) fn question(g: &Game, q: Question, p: usize) -> String {
    let r = &g.table.rules;
    let stop = g.table.board.fields[g.table.seats[p].field].stop;
    match q {
        Question::Turn if stop == Some(Stop::Exam) && !g.table.seats[p].degree => "Prüfung: drehen, ab 3 bestanden".into(),
        Question::Turn if stop == Some(Stop::Midlife) => "Lebensmitte: drehen, Rot = Krise, Schwarz = freie Fahrt".into(),
        Question::Turn => "Drehen".into(),
        Question::Path => "Hochschule oder Beruf?".into(),
        Question::Fork => "Welcher Weg?".into(),
        Question::Wedding => format!("Hochzeit? Ja kostet {} und bringt einen Mitfahrer", money(r.once(r.family))),
        Question::Family => format!("Nachwuchs? Ja kostet {} und bringt ein Kind", money(r.once(r.family))),
        Question::RetireEarly => "Vorruhestand? Ja: die Abkürzung zum Ruhestand, Nein: die große Runde".into(),
        Question::Career => match g.table.board.fields[g.table.seats[p].field].kind {
            Kind::Career => "Beruf-Feld: die neue Berufskarte nehmen oder deinen Beruf behalten?".into(),
            _ if g.table.seats[p].degree => "Prüfung bestanden: welcher Beruf?".into(),
            _ => "Welcher Beruf? Ohne Studium nur Karten ohne „nur mit Studium“".into(),
        },
        Question::House => "Haus: kaufen, verkaufen oder nichts?".into(),
        Question::HouseCard => "Welches Haus kaufen?".into(),
        Question::Sell => "Welches Haus verkaufen? Eine Drehung entscheidet: Rot oder Schwarz".into(),
        Question::Invest => format!("Geldanlage: eine freie Zahl für {}?", money(r.once(r.invest_price))),
        Question::InvestAgain => "Geldanlage: eine Stufe hoch (zahlt sofort) oder auf eine freie Zahl umsetzen?".into(),
        Question::Player => match g.card() {
            Some(Effect::Do(Part::Money(a, Who::One))) if a < 0 => format!("Wem zahlst du {}?", money(-a)),
            Some(Effect::Do(Part::Money(a, _))) => format!("Wer zahlt dir {}?", money(a)),
            Some(Effect::Spin { per, .. }) => format!("Wer zahlt dir die gedrehte Zahl × {}?", money(per)),
            Some(Effect::Duel(prize)) => format!("Gegen wen drehst du? Die höhere Zahl bekommt {}", money(prize)),
            _ => "Wer?".into(),
        },
        Question::Choice => "A oder B?".into(),
    }
}

pub(crate) fn label(g: &Game, q: Question, o: Opt, p: usize) -> String {
    let r = &g.table.rules;
    match o {
        Opt::Spin => "Drehen".into(),
        Opt::Branch(b) if q == Question::Path => [format!("Hochschule ({})", money(r.once(r.tuition))), "Beruf (zwei Berufskarten)".into()][usize::from(b.min(1))].clone(),
        Opt::Branch(b) => format!("Weg {}", b + 1),
        Opt::Yes => "Ja".into(),
        Opt::No => "Nein".into(),
        Opt::Card(c) if q == Question::Career => {
            let k = &CARDS.careers[c];
            format!("{} · Gehalt {} · Bonus {}{}", k.title, money(k.salary), money(k.bonus), if k.degree { " · nur mit Studium" } else { "" })
        }
        Opt::Card(h) => {
            let k = &CARDS.houses[h];
            format!("{} · {} · Verkauf Rot {} / Schwarz {}", k.title, money(r.once(k.price)), money(r.once(k.red)), money(r.once(k.black)))
        }
        Opt::Keep => format!("Behalten: {}", g.table.seats[p].career.map_or("–", |c| CARDS.careers[c].title.as_str())),
        Opt::Player(q) => NAMES[q].into(),
        Opt::Number(n) => format!("Zahl {n}"),
        Opt::Buy => "Kaufen".into(),
        Opt::Sell => "Verkaufen".into(),
        Opt::A | Opt::B => match g.card() {
            Some(Effect::Choice(a, b)) => format!("{}: {}", if o == Opt::A { "A" } else { "B" }, part(if o == Opt::A { a } else { b })),
            _ => format!("{o:?}"),
        },
    }
}
