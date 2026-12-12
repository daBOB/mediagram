//! How a bot reads each kind of phone screen in the show, and what it taps there.

use rand::Rng;

use super::bot::{Bot, Public};
use super::power::{at_whom, at_whom_on_the_hill, hill_play, throw};
use crate::protocol::{Action, ChoiceOption, LetztesWortPhone, PhoneScreen, PhoneView, ServerTime, TapSetPhone};
use crate::sim_answer::SimAnswer;

/// What makes a screen a new one to act on; `None` for a screen that asks nothing of the phone.
pub(super) fn screen_key(screen: &PhoneScreen) -> Option<String> {
    match screen {
        PhoneScreen::Choice { picked: None, prompt, opens_at, options, .. } => {
            Some(format!("choice {prompt:?} {opens_at} {}", options.len()))
        }
        PhoneScreen::Price { keypad } if keypad.sent.is_none() => Some(format!("price {}", keypad.opens_at)),
        PhoneScreen::Estimate { keypad } if keypad.sent.is_none() => Some(format!("estimate {}", keypad.opens_at)),
        PhoneScreen::TapSet { phone: TapSetPhone::Topics { opens_at, step, .. } | TapSetPhone::Order { opens_at, step, .. } } => {
            Some(format!("set {opens_at} {step}"))
        }
        PhoneScreen::LetztesWort { phone: LetztesWortPhone::Buzzer { question, opens_at, live: true, .. } } => {
            Some(format!("buzzer {question} {opens_at}"))
        }
        PhoneScreen::LetztesWort { phone: LetztesWortPhone::Host { question, floor: Some(floor), answers, .. } } => {
            Some(format!("host {question} {floor} {}", answers.iter().filter(|a| a.given_by.is_some()).count()))
        }
        PhoneScreen::HowTo { title, understood: false, .. } => Some(format!("how {title}")),
        _ => None,
    }
}

fn choose(index: u8) -> Action {
    Action::Choose { index, at: 0.0 }
}

fn labels(options: &[ChoiceOption]) -> Vec<&str> {
    options.iter().map(|o| o.label.as_str()).collect()
}

/// When the screen opens, and the tap the bot makes on it; `None` when it lets it pass.
pub(super) fn read(bot: &mut Bot, view: &PhoneView, answer: Option<SimAnswer>, public: &Public) -> Option<(ServerTime, Action)> {
    let me = view.me.name.as_str();
    match &view.screen {
        PhoneScreen::Choice { prompt, options, opens_at, .. } => {
            let prompt = prompt.as_deref().unwrap_or("");
            let index = match labels(options).as_slice() {
                ["BUZZ!", rest @ ..] => {
                    bot.knew = bot.knows();
                    match (bot.knew, rest) {
                        (true, _) => 0,
                        (false, ["Passe"]) => 1,
                        (false, _) => return None,
                    }
                }
                ["Richtig", "Falsch"] => u8::from(!bot.knew),
                _ if prompt == "Power-Play werfen?" => throw(options, &mut bot.rng),
                _ if prompt.contains("Auf wen?") => at_whom(options, public),
                _ if prompt.starts_with("Dein Power-Play") => hill_play(me, public),
                _ if prompt.ends_with(": auf wen?") => at_whom_on_the_hill(options, public),
                _ => match answer {
                    Some(SimAnswer::Key(right)) if bot.knows() => right,
                    _ => bot.rng.random_range(0..options.len().max(1)) as u8,
                },
            };
            Some((*opens_at, bot.stray().unwrap_or(choose(index))))
        }
        PhoneScreen::Price { keypad } => {
            let right = match answer {
                Some(SimAnswer::Cents(c)) => f64::from(c),
                _ => 5_000.0,
            };
            let cents = guess(bot, right, f64::from(keypad.max_cents));
            Some((keypad.opens_at, Action::GuessPrice { cents }))
        }
        PhoneScreen::Estimate { keypad } => {
            let right = match answer {
                Some(SimAnswer::Hundredths(h)) => f64::from(h),
                _ => 100_000.0,
            };
            let hundredths = guess(bot, right, f64::from(keypad.max));
            Some((keypad.opens_at, Action::Estimate { hundredths }))
        }
        PhoneScreen::TapSet { phone } => {
            // A slot already tapped cannot be tapped again: the game refuses it.
            let (opens_at, step, free): (_, _, Vec<u8>) = match phone {
                TapSetPhone::Topics { opens_at, step, .. } => (*opens_at, *step, vec![0, 1]),
                TapSetPhone::Order { opens_at, step, taken, .. } => {
                    (*opens_at, *step, taken.iter().enumerate().filter(|(_, t)| t.is_none()).map(|(i, _)| i as u8).collect())
                }
                TapSetPhone::Wait { .. } => return None,
            };
            if free.is_empty() {
                return None;
            }
            let pick = match answer {
                Some(SimAnswer::Tap { step: s, pick }) if s == step && free.contains(&pick) && bot.knows() => pick,
                _ => free[bot.rng.random_range(0..free.len())],
            };
            Some((opens_at, Action::SetTap { step, pick }))
        }
        PhoneScreen::LetztesWort { phone: LetztesWortPhone::Buzzer { opens_at, .. } } => bot.knows().then(|| (*opens_at, choose(0))),
        PhoneScreen::LetztesWort { phone: LetztesWortPhone::Host { floor: Some(floor), answers, .. } } => {
            // The host weighs the spoken answer by how good its speaker is.
            let rate = public.rates.get(floor).copied().unwrap_or(0.5);
            let index = if bot.rng.random_bool(rate) {
                answers.iter().position(|a| a.given_by.is_none()).unwrap_or(answers.len() + 1)
            } else {
                answers.len()
            };
            Some((0.0, choose(index as u8)))
        }
        // read, and "Verstanden"
        PhoneScreen::HowTo { understood: false, .. } => Some((0.0, choose(0))),
        _ => None,
    }
}

/// A guess near `right` when the bot knows it (within a tenth), anywhere from a third to three times it when not.
fn guess(bot: &mut Bot, right: f64, max: f64) -> u32 {
    let factor = if bot.knows() { bot.rng.random_range(0.9..=1.1) } else { bot.rng.random_range(0.33..=3.0) };
    (right * factor).round().clamp(1.0, max) as u32
}
