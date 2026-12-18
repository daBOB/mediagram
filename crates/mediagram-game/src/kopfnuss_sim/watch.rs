//! Watching a simulated show: the steps and their length, the hill's figures, a show that stops moving, and
//! the rules it must never break.

use std::collections::BTreeSet;

use super::record::{End, HillRecord, StepRecord};
use super::table::Table;
use crate::protocol::{HillMoment, KopfnussStage, PhoneScreen, PlayerId, ServerTime, TvScene, TvView};

/// Nothing on any screen changed this long: stuck. Every real clock of the show is shorter.
const STILL_MS: ServerTime = 10.0 * 60_000.0;
/// A show this long is stuck however much moves.
const LONGEST_MS: ServerTime = 6.0 * 3_600_000.0;
/// The practice round before the show's first step is no step of the show.
const PRACTICE: &str = "Übungsrunde";
/// The intro film and the walk-in: the show's opening, not one of its steps.
const OPENING: &str = "Kopfnuss";

#[derive(Default)]
pub(super) struct Watch {
    pub steps: Vec<StepRecord>,
    pub broken: Vec<String>,
    pub hill: Option<HillRecord>,
    pub before_hill: Vec<(PlayerId, i32)>,
    part: Option<String>,
    part_since: ServerTime,
    part_points: i32,
    /// Why the current step falls out, once the TV says so.
    fallen: Option<String>,
    last_change: ServerTime,
    last_tv: Option<TvScene>,
    last_phones: Vec<Option<PhoneScreen>>,
    seen_rounds: BTreeSet<(u8, &'static str)>,
    on_hill: Option<(u8, u8)>,
}

fn total(tv: &TvView) -> i32 {
    tv.players.iter().map(|p| p.score).sum()
}

impl Watch {
    fn breaks(&mut self, rule: String) {
        if !self.broken.contains(&rule) {
            self.broken.push(rule);
        }
    }

    /// Closes the step that ran until `now`.
    fn close_step(&mut self, tv: &TvView, now: ServerTime) {
        if let Some(title) = self.part.take().filter(|t| t != PRACTICE && t != OPENING) {
            let minutes = (now - self.part_since) / 60_000.0;
            self.steps.push(StepRecord { title, minutes, fell_out: self.fallen.take(), points: total(tv) - self.part_points });
        }
    }

    /// Looks at the table once; `Some` when the show is over, one way or another.
    pub(super) fn observe(&mut self, table: &Table, now: ServerTime) -> Option<End> {
        // Stuck is checked before anything else, so a show that never starts or drops out of Kopfnuss ends too.
        let still = now - self.last_change >= STILL_MS || now >= LONGEST_MS;
        let Some(tv) = table.tv() else {
            return still.then(|| End::Stuck { step: "no TV".into(), scene: String::new() });
        };
        let phones: Vec<Option<PhoneScreen>> = (0..table.phones.len()).map(|s| table.phone(s).map(|v| v.screen)).collect();
        for (seat, screen) in phones.iter().enumerate() {
            if table.phones[seat].here && screen.is_none() {
                self.breaks(format!("a connected phone ({seat}) has no screen"));
            }
        }
        if self.last_tv.as_ref() != Some(&tv.scene) || self.last_phones != phones {
            (self.last_tv, self.last_phones, self.last_change) = (Some(tv.scene.clone()), phones, now);
        }
        if let Some(ranking) = &tv.ranking {
            self.close_step(&tv, now);
            let ranked: Vec<PlayerId> = ranking.places.iter().map(|p| p.player).collect();
            if ranked.iter().collect::<BTreeSet<_>>().len() != ranked.len() {
                self.breaks("the ranking places a player twice".into());
            }
            if self.before_hill.iter().any(|(p, _)| !ranked.contains(p)) {
                self.breaks("the ranking misses a player who climbed the hill".into());
            }
            return Some(End::Ceremony);
        }
        let TvScene::Kopfnuss { scene } = &tv.scene else {
            let scene: String = format!("{:?}", tv.scene).chars().take(400).collect();
            return still.then(|| End::Stuck { step: self.part.clone().unwrap_or_else(|| "lobby".into()), scene });
        };
        if self.part.as_deref() != Some(scene.part.as_str()) {
            self.close_step(&tv, now);
            (self.part, self.part_since, self.part_points) = (Some(scene.part.clone()), now, total(&tv));
        }
        self.stage(&tv, &scene.stage);
        still.then(|| End::Stuck { step: scene.part.clone(), scene: format!("{:?}", scene.stage).chars().take(400).collect() })
    }

    fn stage(&mut self, tv: &TvView, stage: &KopfnussStage) {
        match stage {
            KopfnussStage::Skipped { title, reason, .. } if self.part.as_deref() == Some(title.as_str()) => {
                self.fallen = Some(reason.clone());
            }
            KopfnussStage::Hill { steps, climbers, round, moment, .. } => {
                if self.hill.is_none() {
                    self.hill = Some(HillRecord::default());
                    self.before_hill = tv.players.iter().map(|p| (p.id, p.score)).collect();
                }
                if tv.players.iter().any(|p| self.before_hill.iter().any(|&(id, s)| id == p.id && s != p.score)) {
                    self.breaks("points moved while the hill ran".into());
                }
                self.on_hill = Some((*steps, climbers.iter().map(|c| c.step).max().unwrap_or(0)));
                let hill = self.hill.as_mut().expect("set above");
                hill.rounds = hill.rounds.max(*round);
                match moment {
                    HillMoment::Guess { .. } if self.seen_rounds.insert((*round, "guess")) => hill.guesses += 1,
                    HillMoment::Thrown { throws, critical, .. } if self.seen_rounds.insert((*round, "thrown")) => {
                        hill.thrown += throws.len() as u32;
                        hill.critical_hits += critical.len() as u32;
                    }
                    _ => {}
                }
            }
            KopfnussStage::Fact { winner, .. } => {
                if let Some((steps, highest)) = self.on_hill.take() {
                    if highest < steps {
                        self.breaks(format!("the hill ended with nobody on its top step ({highest} of {steps})"));
                    }
                    let won = winner.and_then(|w| self.before_hill.iter().find(|&&(id, _)| id == w)).map(|&(_, s)| s);
                    if let (Some(hill), Some(won)) = (self.hill.as_mut(), won) {
                        hill.winner_start_rank = Some(1 + self.before_hill.iter().filter(|&&(_, s)| s > won).count() as u8);
                    }
                }
            }
            _ => {}
        }
    }
}
