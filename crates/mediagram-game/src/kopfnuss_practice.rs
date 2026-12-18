//! The practice round before question 1: every phone tries each power play in turn on an easy question that
//! scores nothing, while the TV names it and says how to get through it. Once a night.

use crate::game::ActionError;
use crate::kopfnuss::{KopfnussGame, Stage};
use crate::protocol::{AnswerColor, ChoiceOption, KopfnussStage, PhoneScreen, PlayerId, PowerLoad, PowerPlay, ServerTime};
use crate::room_seats::Player;

/// Each power play with its practice question; the answer does not matter.
pub(crate) const PRACTICE: [(PowerPlay, &str, [&str; 4]); 5] = [
    (PowerPlay::Eiszeit, "Welche Farbe hat eine Banane?", ["Gelb", "Blau", "Rot", "Lila"]),
    (PowerPlay::Glibber, "Wie viele Beine hat ein Hund?", ["Vier", "Zwei", "Sechs", "Acht"]),
    (PowerPlay::Verschnuert, "Was ist kalt?", ["Eis", "Feuer", "Sonne", "Tee"]),
    (PowerPlay::Lauffeuer, "Wo wohnt ein Fisch?", ["Im Wasser", "Im Baum", "Im Ofen", "Im Schrank"]),
    (PowerPlay::Lichtkegel, "Wie viele Tage hat eine Woche?", ["Sieben", "Fünf", "Zehn", "Drei"]),
];

/// The night's mark that the practice round has been played.
const MARK: &str = "kopfnuss:practice";

impl KopfnussGame {
    /// After the intro: the practice round the first time tonight, else straight to step 0.
    pub(crate) fn open_rounds(&mut self, players: &mut [Player], now: ServerTime) {
        let first_tonight = self.cfg.practice_ms > 0.0 && self.night.shown.lock().expect("night lock").insert(MARK.into());
        if first_tonight && self.cfg.announce_ms > 0.0 {
            // what a power play is, read and "Verstanden", before every phone tries each one
            self.announce(true, now);
        } else if first_tonight {
            self.start_practice(0, now);
        } else {
            self.begin_step(players, now);
        }
    }

    pub(crate) fn start_practice(&mut self, index: u8, now: ServerTime) {
        self.practiced.clear();
        self.stage = Stage::Practice { index, ends_at: now + self.cfg.practice_ms };
    }

    pub(crate) fn practice_tap(&mut self, player: PlayerId, now: ServerTime, ends_at: ServerTime) -> Result<(), ActionError> {
        let burnt = self.practice_load(ends_at).burns_at.is_some_and(|b| now > b + self.cfg.quiz.early_tolerance_ms);
        if burnt || !self.practiced.insert(player) {
            return Err(ActionError::Ignored);
        }
        Ok(())
    }

    /// The item ends on its clock or once everyone here is done; after the last comes step 0.
    pub(crate) fn practice_tick(&mut self, players: &mut [Player], now: ServerTime, index: u8, ends_at: ServerTime) {
        let everyone = players.iter().filter(|p| p.connected()).all(|p| self.practiced.contains(&p.id));
        if now < ends_at && !everyone {
            return;
        }
        if usize::from(index) + 1 < PRACTICE.len() {
            self.start_practice(index + 1, now);
        } else {
            self.begin_step(players, now);
        }
    }

    /// The item's power play on every phone, once, from the moment the item opens.
    fn practice_load(&self, ends_at: ServerTime) -> PowerLoad {
        let Stage::Practice { index, .. } = self.stage else { unreachable!("asked only while practising") };
        let play = PRACTICE[usize::from(index)].0;
        let burns_at = (play == PowerPlay::Lauffeuer).then_some(ends_at - self.cfg.practice_ms + self.cfg.burn_ms);
        PowerLoad { play, count: 1, burns_at }
    }

    pub(crate) fn practice_phone(&self, player: PlayerId, index: u8, ends_at: ServerTime) -> PhoneScreen {
        if self.practiced.contains(&player) {
            let next = if usize::from(index) + 1 < PRACTICE.len() { "Gleich kommt das nächste Power-Play." } else { "Gleich geht's los." };
            return PhoneScreen::Wait { title: "Geschafft!".into(), text: Some(next.into()) };
        }
        let (_, question, options) = PRACTICE[usize::from(index)];
        PhoneScreen::Choice {
            question: None,
            prompt: Some(format!("Übung: {question}")),
            options: options.iter().zip(AnswerColor::ALL).map(|(label, color)| ChoiceOption { label: (*label).into(), color }).collect(),
            opens_at: ends_at - self.cfg.practice_ms,
            closes_at: Some(ends_at),
            picked: None,
            tricks: vec![self.practice_load(ends_at)],
            numbered: false,
            status: None,
        }
    }

    pub(crate) fn practice_stage(&self, index: u8, ends_at: ServerTime) -> KopfnussStage {
        let play = PRACTICE[usize::from(index)].0;
        KopfnussStage::Practice {
            play,
            how: play.how().into(),
            index,
            of: PRACTICE.len() as u8,
            done: self.practiced.iter().copied().collect(),
            ends_at,
        }
    }
}

// The opening before the practice round: the intro film and the walk-in.
#[path = "kopfnuss_intro.rs"]
mod intro;

#[cfg(test)]
#[path = "kopfnuss_practice_tests.rs"]
mod tests;
