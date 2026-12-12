//! A whole simulated show: the bots join, the leader starts Kopfnuss, everyone plays until the ceremony
//! while the watch records what happens. A panic is caught and kept with its seed.

use std::panic::{AssertUnwindSafe, catch_unwind};

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use super::board_bot::BoardBot;
use super::bot::{BotKind, Public};
use super::tv_read::{StepCounter, public};
use super::record::{Mix, ShowRecord, End};
use super::screens::screen_key;
use super::seats::{Pending, SimPlayer, seat_players};
use super::table::{Material, TICK_MS, Table};
use super::watch::Watch;
use crate::protocol::{Action, BoardAct, GameSpeed, PhoneScreen, ServerTime, TvScene};

#[derive(Clone)]
pub struct ShowSetup {
    pub seed: u64,
    pub players: usize,
    pub mix: Mix,
    pub material: Material,
    /// Whether the drawing board joins; `None` lets the seed decide, one show in two.
    pub board: Option<bool>,
    /// Keep every bot's taps in the record, for a replay.
    pub log: bool,
    pub speed: GameSpeed,
}

#[cfg(test)]
thread_local! {
    /// A test sets it to crash a show at this time, to see the crash kept with its seed.
    pub(super) static CRASH_AT: std::cell::Cell<Option<ServerTime>> = const { std::cell::Cell::new(None) };
}

/// How often the watch looks at the whole table.
const WATCH_MS: ServerTime = 1_000.0;
/// How long the leader waits for a phone that went away before going on without it.
const PLAY_ON_AFTER_MS: ServerTime = 30_000.0;

pub fn play_show(setup: &ShowSetup) -> ShowRecord {
    catch_unwind(AssertUnwindSafe(|| run(setup))).unwrap_or_else(|panic| {
        let why = panic.downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| panic.downcast_ref::<String>().cloned());
        ShowRecord { end: End::Crash(why.unwrap_or_else(|| "a panic".into())), ..ShowRecord::empty(setup.seed, setup.players, setup.mix) }
    })
}

fn run(setup: &ShowSetup) -> ShowRecord {
    let mut rng = StdRng::seed_from_u64(setup.seed);
    let board = setup.board.unwrap_or_else(|| rng.random_bool(0.5));
    let mut table = Table::new(&setup.material, setup.seed, board);
    let mut players = seat_players(setup.mix, setup.players, &mut rng);
    for p in players.iter_mut().filter(|p| p.joins_at_step.is_none()) {
        p.seat = Some(table.join(p.name));
    }
    let leader = players.iter().find_map(|p| p.seat).expect("two join at the start");
    table.start_kopfnuss(leader, setup.speed);
    let mut board_bot = board.then(|| BoardBot::new(rng.random()));
    let mut board_act: Option<(ServerTime, BoardAct)> = None;
    let (mut watch, mut record, mut kept, mut next_watch) = (Watch::default(), ShowRecord::empty(setup.seed, setup.players, setup.mix), 0, 0.0);
    let mut counter = StepCounter::default();
    // since when the show waits for a phone
    let mut waiting: Option<ServerTime> = None;
    let end = loop {
        table.step(TICK_MS);
        let now = table.now;
        #[cfg(test)]
        if CRASH_AT.with(|c| c.get()).is_some_and(|at| now >= at) {
            panic!("test crash at {now}");
        }
        if now >= next_watch {
            next_watch = now + WATCH_MS;
            if let Some(end) = watch.observe(&table, now) {
                break end;
            }
        }
        let Some(tv) = table.tv() else { continue };
        match &tv.pause {
            Some(pause) if pause.resumes_at.is_none() => {
                if now - *waiting.get_or_insert(now) >= PLAY_ON_AFTER_MS {
                    table.play_on();
                    waiting = None;
                }
            }
            _ => waiting = None,
        }
        let part = match &tv.scene {
            TvScene::Kopfnuss { scene } => scene.part.clone(),
            _ => String::new(),
        };
        let (before, step) = (counter.step, counter.at(&part));
        if setup.log && before != Some(step) && !part.is_empty() && part != "Übungsrunde" {
            record.log.push(format!("{:>8.1}s step {part}", now / 1000.0));
        }
        let public = public(&tv, &players, step);
        for p in &mut players {
            play(p, &mut table, &public, setup.log.then_some(&mut record.log), &mut kept);
        }
        if let (Some(bot), Some(screen)) = (board_bot.as_mut(), table.board_screen()) {
            board_act = bot.decide(&screen, now).or(board_act);
        }
        if let Some((_, act)) = board_act.take_if(|(at, _)| *at <= now) {
            if setup.log {
                record.log.push(format!("{:>8.1}s board {act:?}", now / 1000.0));
            }
            table.board_act(act);
        }
    };
    let tv = table.tv();
    let mut totals: Vec<i32> = tv.iter().flat_map(|v| v.players.iter().map(|p| p.score)).collect();
    totals.sort_unstable_by(|a, b| b.cmp(a));
    let mut before_hill: Vec<i32> = watch.before_hill.iter().map(|&(_, s)| s).collect();
    before_hill.sort_unstable_by(|a, b| b.cmp(a));
    let hill = watch.hill.take().map(|h| super::record::HillRecord { kept, ..h });
    ShowRecord { end, minutes: table.now / 60_000.0, steps: watch.steps, totals, before_hill, hill, broken: watch.broken, ..record }
}

/// One player's tick: arriving, leaving, napping, then reading its phone and sending what is due.
fn play(p: &mut SimPlayer, table: &mut Table, public: &Public, mut log: Option<&mut Vec<String>>, kept: &mut u32) {
    let now = table.now;
    let Some(seat) = p.seat else {
        if p.joins_at_step.is_some_and(|step| public.show_step >= step) {
            p.seat = Some(table.join(p.name));
        }
        return;
    };
    if p.leaves_at_step.is_some_and(|step| public.show_step >= step) {
        (p.leaves_at_step, p.naps_at) = (None, f64::INFINITY);
        table.leave(seat);
        p.pending.clear();
    }
    match p.wakes_at {
        Some(wakes) if now >= wakes => {
            table.rejoin(seat);
            (p.wakes_at, p.naps_at) = (None, now + p.bot.rng.random_range(15.0..=25.0) * 60_000.0);
        }
        Some(_) => return,
        None if now >= p.naps_at => {
            table.leave(seat);
            p.wakes_at = Some(now + p.bot.rng.random_range(60_000.0..=120_000.0));
            p.pending.clear();
            return;
        }
        None => {}
    }
    if !table.phones[seat].here {
        return;
    }
    if p.bot.kind == BotKind::Chaos && now >= p.next_chaos {
        p.next_chaos = now + p.bot.rng.random_range(500.0..=3_000.0);
        let action = p.bot.chaos();
        p.pending.push(Pending { at: now, action, sticky: true });
    }
    let Some(view) = table.phone(seat) else { return };
    let key = screen_key(&view.screen);
    if key != p.screen {
        if let (Some(log), Some(seen)) = (log.as_deref_mut(), &key) {
            log.push(format!("{:>8.1}s {} ({:?}) sees {seen}", now / 1000.0, p.name, p.bot.kind));
        }
        p.screen = key;
        p.screen_changed();
        // the bot thinks on the game's clock, which pauses have put behind the host's
        let shift = view.clock_shift;
        let taps = p.bot.decide(&view, table.answer(seat), public, now - shift);
        p.pending.extend(taps.into_iter().enumerate().map(|(i, (at, action))| Pending { at: at + shift, action, sticky: i > 0 }));
    }
    for action in p.due(now) {
        // A phone stamps a tap with when it was made.
        let action = match action {
            Action::Choose { index, .. } => Action::Choose { index, at: now - view.clock_shift },
            other => other,
        };
        if let (Action::Choose { index, .. }, PhoneScreen::Choice { options, .. }) = (&action, &view.screen) {
            *kept += u32::from(options.get(usize::from(*index)).is_some_and(|o| o.label == "Nicht werfen"));
        }
        if let Some(log) = log.as_deref_mut() {
            log.push(format!("{:>8.1}s {} ({:?}) {:?}", now / 1000.0, p.name, p.bot.kind, action));
        }
        table.act(seat, action);
    }
}

#[cfg(test)]
#[path = "show_tests.rs"]
mod tests;
