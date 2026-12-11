use super::*;

fn setup(seed: u64, players: usize, mix: Mix) -> ShowSetup {
    ShowSetup { seed, players, mix, material: Material::bundled(), board: None, log: false, speed: Default::default() }
}

fn finishes(record: &ShowRecord) {
    assert_eq!(record.end, End::Ceremony, "seed {} {:?}", record.seed, record.broken);
    assert!(record.broken.is_empty(), "seed {}: {:?}", record.seed, record.broken);
}

#[test]
fn a_normal_table_reaches_the_ceremony() {
    for seed in 1..=3 {
        let record = play_show(&setup(seed, 4, Mix::Normal));
        finishes(&record);
        assert_eq!(record.steps.len(), 14, "{:?}", record.steps.iter().map(|s| &s.title).collect::<Vec<_>>());
        assert!(record.hill.is_some(), "Gipfelsturm was played");
    }
}

#[test]
fn a_messy_table_reaches_the_ceremony() {
    (1..=3).for_each(|seed| finishes(&play_show(&setup(seed, 6, Mix::Messy))));
}

#[test]
fn a_chaos_table_reaches_the_ceremony() {
    (1..=3).for_each(|seed| finishes(&play_show(&setup(seed, 5, Mix::Chaos))));
}

#[test]
fn the_same_seed_plays_the_same_show() {
    let replay = ShowSetup { log: true, ..setup(9, 3, Mix::Messy) };
    let (a, b) = (play_show(&replay), play_show(&replay));
    assert!(!a.log.is_empty());
    assert_eq!(a, b);
}

#[test]
fn missing_material_falls_out_and_the_show_goes_on() {
    let record = play_show(&ShowSetup { board: Some(false), ..setup(4, 3, Mix::Normal) });
    finishes(&record);
    let fell_out: Vec<&str> = record.steps.iter().filter(|s| s.fell_out.is_some()).map(|s| s.title.as_str()).collect();
    for title in ["Kritzelei", "Poster-Raten", "Preisfrage"] {
        assert!(fell_out.contains(&title), "{title} fell out: {fell_out:?}");
    }
}

#[test]
fn a_panic_is_caught_with_its_seed() {
    CRASH_AT.with(|c| c.set(Some(60_000.0)));
    let record = play_show(&setup(5, 3, Mix::Normal));
    CRASH_AT.with(|c| c.set(None));
    assert!(matches!(record.end, End::Crash(ref why) if why.contains("test crash")), "{:?}", record.end);
    assert_eq!(record.seed, 5);
}

#[test]
fn with_posters_articles_and_the_board_every_step_plays() {
    let record = play_show(&ShowSetup { material: Material::sample(), board: Some(true), ..setup(6, 4, Mix::Normal) });
    finishes(&record);
    let fell_out: Vec<(&str, &str)> = record.steps.iter().filter_map(|s| Some((s.title.as_str(), s.fell_out.as_deref()?))).collect();
    assert!(fell_out.is_empty(), "{fell_out:?}");
}

#[test]
fn the_show_counts_its_steps_in_order() {
    let mut steps = crate::kopfnuss_sim::tv_read::StepCounter::default();
    let seen: Vec<usize> = ["Übungsrunde", "Qual der Wahl", "Qual der Wahl", "Kritzelei", "Gleich und Gleich", "Qual der Wahl"].iter().map(|p| steps.at(p)).collect();
    assert_eq!(seen, [0, 0, 0, 1, 2, 3], "the second Qual der Wahl is step 3");
}

#[test]
fn the_replay_log_says_what_each_bot_saw() {
    let record = play_show(&ShowSetup { log: true, ..setup(9, 3, Mix::Normal) });
    assert!(record.log.iter().any(|l| l.contains(" sees ")), "screens in the log");
    assert!(record.log.iter().any(|l| l.contains("step Gipfelsturm")), "step boundaries in the log");
}

/// The first seed whose first seated player is of `kind`, in a messy table of four without the board.
fn seed_with_leader(kind: BotKind) -> u64 {
    use rand::SeedableRng;
    (1..500u64)
        .find(|&seed| {
            let players = crate::kopfnuss_sim::seats::seat_players(Mix::Messy, 4, &mut rand::rngs::StdRng::seed_from_u64(seed));
            players.iter().find(|p| p.joins_at_step.is_none()).is_some_and(|p| p.bot.kind == kind)
        })
        .expect("such a seed")
}

#[test]
fn a_leader_who_leaves_or_sleeps_does_not_stop_the_show() {
    for kind in [BotKind::Leaver, BotKind::Sleepy] {
        let seed = seed_with_leader(kind);
        finishes(&play_show(&ShowSetup { board: Some(false), ..setup(seed, 4, Mix::Messy) }));
    }
}

#[test]
fn bots_keep_some_power_plays_for_the_hill() {
    let kept: u32 = (1..=3).map(|seed| play_show(&setup(seed, 4, Mix::Normal)).hill.map_or(0, |h| h.kept)).sum();
    assert!(kept > 0, "a bot throws nothing at two votes in three");
}
