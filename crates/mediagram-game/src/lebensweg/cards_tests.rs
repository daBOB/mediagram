use super::cards::{effect, Effect, Part, Who, CARDS};

fn action(n: usize) -> Effect {
    CARDS.actions[n - 1].effect
}

#[test]
fn the_card_list_has_the_2021_decks() {
    assert_eq!((CARDS.actions.len(), CARDS.careers.len(), CARDS.houses.len()), (55, 20, 11));
    assert_eq!(CARDS.careers.iter().filter(|c| c.degree).count(), 10, "ten careers only with a degree");
    let arzt = &CARDS.careers[0];
    assert_eq!((arzt.title.as_str(), arzt.salary, arzt.bonus, arzt.degree), ("Arzt", 80_000, 160_000, true));
    let first = &CARDS.houses[0];
    assert_eq!((first.price, first.red, first.black), (100_000, 80_000, 140_000));
    assert!(CARDS.actions.iter().enumerate().all(|(i, a)| a.id.starts_with(&format!("aktion-{:02}", i + 1))), "in deck order");
}

#[test]
fn every_kind_of_aktion_card_is_read() {
    assert_eq!(action(1), Effect::Do(Part::Money(30_000, Who::One)));
    assert_eq!(action(5), Effect::Do(Part::Money(20_000, Who::Each)));
    assert_eq!(action(9), Effect::Do(Part::Money(50_000, Who::Bank)));
    assert_eq!(action(14), Effect::Do(Part::PerPeg(10_000)));
    assert_eq!(action(16), Effect::Choice(Part::Money(-50_000, Who::Bank), Part::Money(-30_000, Who::Each)));
    assert_eq!(action(17), Effect::Do(Part::Money(-30_000, Who::One)));
    assert_eq!(action(23), Effect::Do(Part::PerPeg(-10_000)));
    assert_eq!(action(33), Effect::Spin { per: 10_000, who: Who::Bank });
    assert_eq!(action(35), Effect::Spin { per: 10_000, who: Who::One });
    assert_eq!(action(37), Effect::Colour { red: 30_000, black: -30_000 });
    assert_eq!(action(39), Effect::Colour { red: 10_000, black: 50_000 });
    assert_eq!(action(41), Effect::AllSpin { prize: 20_000, who: Who::Each });
    assert_eq!(action(43), Effect::AllSpin { prize: 50_000, who: Who::Bank });
    assert_eq!(action(44), Effect::Duel(50_000));
    assert_eq!(action(45), Effect::Choice(Part::Peg, Part::Money(40_000, Who::One)));
    assert_eq!(action(55), Effect::Choice(Part::Money(-40_000, Who::One), Part::Money(-20_000, Who::Each)));
    assert_eq!(effect("Glück gehabt"), None, "an unknown line is not guessed");
}
