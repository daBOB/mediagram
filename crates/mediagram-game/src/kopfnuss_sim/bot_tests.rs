use std::collections::BTreeMap;

use super::*;
use crate::protocol::{Action, AnswerColor, ChoiceOption, PhoneScreen, PhoneView, PlayerInfo};
use crate::sim_answer::SimAnswer;

fn view(screen: PhoneScreen) -> PhoneView {
    let me = PlayerInfo { id: 1, name: "Ana".into(), color: "#fff".into(), avatar: None, score: 0, connected: true, leader: false };
    PhoneView { me, screen, buzz: None, bag: vec![], hide_points: false }
}

fn choice(prompt: &str, labels: &[&str], opens_at: f64) -> PhoneScreen {
    let options = labels.iter().map(|l| ChoiceOption { label: l.to_string(), color: AnswerColor::Yellow }).collect();
    PhoneScreen::Choice { question: None, prompt: Some(prompt.into()), options, opens_at, closes_at: None, picked: None, tricks: vec![], numbered: false, status: None }
}

fn public(scores: &[(&str, i32)], steps: &[(&str, u8)], show_step: usize) -> Public {
    Public {
        scores: scores.iter().map(|&(n, s)| (n.to_string(), s)).collect(),
        steps: steps.iter().map(|&(n, s)| (n.to_string(), s)).collect(),
        rates: BTreeMap::new(),
        show_step,
    }
}

fn index_of(actions: &[(f64, Action)]) -> Option<u8> {
    match actions.first() {
        Some((_, Action::Choose { index, .. })) => Some(*index),
        _ => None,
    }
}

/// The key a bot taps on fresh question `n` with right answer `right`, or `None` when it lets it pass.
fn pick(bot: &mut Bot, n: u32, right: u8) -> Option<u8> {
    let at = f64::from(n) * 100_000.0;
    index_of(&bot.decide(&view(choice("Frage?", &["A", "B", "C", "D"], at)), Some(SimAnswer::Key(right)), &public(&[], &[], 0), at))
}

#[test]
fn a_sharp_bot_is_right_three_times_in_four() {
    let mut bot = Bot::new(BotKind::Sharp, 1);
    let right = (0..2_000).filter(|&n| pick(&mut bot, n, 2) == Some(2)).count() as f64 / 2_000.0;
    // It knows three in four; a guess on the fourth is right one time in four of four keys: 0.75 + 0.0625.
    assert!((0.77..0.85).contains(&right), "{right}");
}

#[test]
fn a_weak_bot_is_slow_and_sometimes_silent() {
    let mut bot = Bot::new(BotKind::Weak, 2);
    let mut silent = 0;
    for n in 0..2_000u32 {
        let at = f64::from(n) * 100_000.0;
        match bot.decide(&view(choice("Frage?", &["A", "B"], at)), Some(SimAnswer::Key(0)), &public(&[], &[], 0), at).first() {
            Some(&(when, _)) => assert!((at + 4_000.0..=at + 12_000.0).contains(&when), "{}", when - at),
            None => silent += 1,
        }
    }
    let share = f64::from(silent) / 2_000.0;
    assert!((0.15..0.25).contains(&share), "{share}");
}

/// The share of vote screens on which the bot keeps its power play, at show step `step`.
fn keeps(step: usize) -> f64 {
    let mut bot = Bot::new(BotKind::Average, 3);
    let kept = (0..2_000)
        .filter(|&n| {
            let at = f64::from(n) * 100_000.0;
            let screen = choice("Eiszeit: Friert ein. Auf wen? (Beutel: 0 von 3)", &["Ben", "Cem", "Behalten"], at);
            index_of(&bot.decide(&view(screen), None, &public(&[("Ben", 10), ("Cem", 5)], &[], step), at)) == Some(2)
        })
        .count();
    kept as f64 / 2_000.0
}

#[test]
fn a_bot_keeps_a_third_then_two_thirds() {
    assert!((0.28..0.39).contains(&keeps(3)), "{}", keeps(3));
    assert!((0.61..0.72).contains(&keeps(5)), "Stammpublikum's votes are the show's last: {}", keeps(5));
}

#[test]
fn a_bot_throws_at_the_leader() {
    let screen = choice("Eiszeit: Friert ein. Auf wen? (Beutel voll)", &["Ben", "Cem"], 0.0);
    let throw = |scores: &[(&str, i32)]| index_of(&Bot::new(BotKind::Average, 4).decide(&view(screen.clone()), None, &public(scores, &[], 3), 0.0));
    assert_eq!(throw(&[("Ana", 100), ("Ben", 9_000), ("Cem", 3_000)]), Some(0), "Ben leads");
    assert_eq!(throw(&[("Ana", 100), ("Ben", 900), ("Cem", 3_000)]), Some(1), "Cem leads");
    assert_eq!(throw(&[("Ana", 9_900), ("Ben", 900), ("Cem", 3_000)]), Some(1), "Ana leads herself: the next highest");
}

#[test]
fn on_the_hill_the_leader_brakes_and_the_rest_slip() {
    let window = choice("Dein Power-Play (1 im Beutel)", &["Ausrutscher", "Bremsklotz"], 0.0);
    let play = |steps: &[(&str, u8)]| index_of(&Bot::new(BotKind::Average, 5).decide(&view(window.clone()), None, &public(&[], steps, 13), 0.0));
    assert_eq!(play(&[("Ana", 15), ("Ben", 12)]), Some(1), "Ana leads: Bremsklotz");
    assert_eq!(play(&[("Ana", 9), ("Ben", 12)]), Some(0), "Ben leads: Ausrutscher");
    let at_whom = choice("Ausrutscher: auf wen?", &["Ben", "Cem"], 0.0);
    let steps = public(&[], &[("Ana", 9), ("Ben", 6), ("Cem", 14)], 13);
    assert_eq!(index_of(&Bot::new(BotKind::Average, 5).decide(&view(at_whom), None, &steps, 0.0)), Some(1), "at Cem, the highest");
}

#[test]
fn a_silent_bot_never_acts() {
    let mut bot = Bot::new(BotKind::Silent, 6);
    assert!(bot.decide(&view(choice("Frage?", &["A", "B"], 0.0)), Some(SimAnswer::Key(0)), &public(&[], &[], 0), 0.0).is_empty());
}

#[test]
fn a_fumbler_taps_twice() {
    let mut bot = Bot::new(BotKind::Fumbler, 7);
    let taps = (0..50)
        .map(|n| {
            let at = f64::from(n) * 100_000.0;
            bot.decide(&view(choice("Frage?", &["A", "B"], at)), Some(SimAnswer::Key(0)), &public(&[], &[], 0), at)
        })
        .find(|t| !t.is_empty())
        .expect("the fumbler answers sometimes");
    assert_eq!(taps.len(), 2);
    assert!((100.0..=200.0).contains(&(taps[1].0 - taps[0].0)), "{}", taps[1].0 - taps[0].0);
}

#[test]
fn a_buzzer_bot_judges_itself_as_it_knew() {
    let mut bot = Bot::new(BotKind::Sharp, 8);
    let mut buzzes = 0;
    for n in 0..200u32 {
        let at = f64::from(n) * 100_000.0;
        let buzzed = !bot.decide(&view(choice("Was kommt als Nächstes?", &["BUZZ!"], at)), None, &public(&[], &[], 13), at).is_empty();
        if buzzed {
            buzzes += 1;
            let verdict = bot.decide(&view(choice("Lösung: Mars", &["Richtig", "Falsch"], at + 3_000.0)), None, &public(&[], &[], 13), at + 3_000.0);
            assert_eq!(index_of(&verdict), Some(0), "a bot that knew says Richtig");
        }
    }
    assert!((120..180).contains(&buzzes), "a sharp bot knows three in four: {buzzes}");
}

#[test]
fn an_order_bot_taps_only_free_slots() {
    use crate::protocol::TapSetPhone;
    let mut bot = Bot::new(BotKind::Sharp, 9);
    for n in 0..200u32 {
        let at = f64::from(n) * 100_000.0;
        let taken = vec![Some(0), None, Some(1), None, None];
        let phone = TapSetPhone::Order { title: "Der Reihe nach".into(), task: "Was war zuerst?".into(), opens_at: at, closes_at: at + 45_000.0, step: 2, of: 5, items: vec![String::new(); 5], taken };
        let taps = bot.decide(&view(PhoneScreen::TapSet { phone }), Some(SimAnswer::Tap { step: 2, pick: 0 }), &public(&[], &[], 4), at);
        if let Some((_, Action::SetTap { pick, .. })) = taps.first() {
            assert!(![0, 2].contains(pick), "slot {pick} is taken");
        }
    }
}

#[test]
fn chaos_also_sends_what_no_phone_would() {
    let mut bot = Bot::new(BotKind::Chaos, 10);
    let actions: Vec<Action> = (0..2_000).map(|_| bot.chaos()).collect();
    assert!(actions.iter().any(|a| matches!(a, Action::GuessPrice { cents: 0 })), "a price of nothing");
    assert!(actions.iter().any(|a| matches!(a, Action::GuessPrice { cents } if *cents > crate::MAX_CENTS)), "a price past the keypad");
    assert!(actions.iter().any(|a| matches!(a, Action::Estimate { hundredths } if *hundredths > 10_000_000)), "an estimate past the keypad");
    assert!(actions.iter().any(|a| matches!(a, Action::Choose { index, .. } if *index > 10)), "a key that is not there");
}
