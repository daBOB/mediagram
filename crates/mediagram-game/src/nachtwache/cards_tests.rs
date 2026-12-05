use std::collections::HashSet;

use super::*;

#[test]
fn deck_loads_all_realms_host_phases_and_cards() {
    let d = &*DECK;
    assert_eq!(d.realms.len(), 6);
    assert_eq!(d.host_phases.len(), 4);
    assert_eq!(d.fate_cards.len(), 50);
    assert_eq!(d.time_cards.len(), 48);

    // Every realm id 0..6 is unique and valid, with non-empty Teen & Adult skins.
    for (idx, r) in d.realms.iter().enumerate() {
        assert_eq!(r.id as usize, idx);
        assert_eq!(r.realm().index(), idx);
        for ed in [Edition::Teen, Edition::Adult] {
            let s = r.skin(ed);
            assert!(!s.realm_name.is_empty());
            assert!(!s.character_name.is_empty());
            assert!(!s.art_prompt.is_empty());
        }
        assert_ne!(
            r.teen.character_name, r.adult.character_name,
            "Teen and Adult editions should have distinct creatures"
        );
    }

    // All Fate and Time card IDs are unique and carry both Teen & Adult copy + art prompts.
    let mut ids = HashSet::new();
    for f in &d.fate_cards {
        assert!(ids.insert(f.id.as_str()), "duplicate id {}", f.id);
        for ed in [Edition::Teen, Edition::Adult] {
            let s = f.skin(ed);
            assert!(!s.title.is_empty(), "{} missing title", f.id);
            assert!(!s.text.is_empty(), "{} missing text", f.id);
            assert!(!s.scene.is_empty(), "{} missing scene", f.id);
        }
    }
    for t in &d.time_cards {
        assert!(ids.insert(t.id.as_str()), "duplicate id {}", t.id);
        for ed in [Edition::Teen, Edition::Adult] {
            let s = t.skin(ed);
            assert!(!s.title.is_empty(), "{} missing title", t.id);
            assert!(!s.text.is_empty(), "{} missing text", t.id);
            assert!(!s.scene.is_empty(), "{} missing scene", t.id);
        }
        if let TimeTrigger::WindowPct { high, low } = t.trigger {
            assert!(high >= low && high <= 100, "{} invalid window {high}..{low}", t.id);
        }
    }
}

#[test]
fn adaptive_time_triggers_scale_across_durations() {
    // 50% remaining on Kurz (30m = 1800s) -> 900s; Normal (60m = 3600s) -> 1800s; Lang (90m = 5400s) -> 2700s.
    let trig = TimeTrigger::AtPct { pct: 50 };
    assert_eq!(trig.window_secs(DURATION_KURZ_SECS), Some((910, 890)));
    assert_eq!(trig.window_secs(DURATION_NORMAL_SECS), Some((1810, 1790)));
    assert_eq!(trig.window_secs(DURATION_LANG_SECS), Some((2710, 2690)));

    assert!(!trig.is_expired(950, DURATION_KURZ_SECS));
    assert!(trig.is_active_now(900, DURATION_KURZ_SECS));
    assert!(trig.is_expired(880, DURATION_KURZ_SECS));

    // Anytime cards never expire and are always active.
    assert!(!TimeTrigger::Anytime.is_expired(1, DURATION_KURZ_SECS));
    assert!(TimeTrigger::Anytime.is_active_now(1, DURATION_KURZ_SECS));
}

#[test]
fn zero_trademarked_names_in_player_copy() {
    let raw = include_str!("../../tools/nachtwache-cards/nachtwache-cards.json").to_lowercase();
    for forbidden in [
        "atmosfear",
        "gatekeeper",
        "torwächter",
        "bathory",
        "chantraine",
        "samedi",
        "gevaudan",
        "khufu",
        "helin",
    ] {
        assert!(
            !raw.contains(forbidden),
            "nachtwache-cards.json must not contain trademarked term '{forbidden}'"
        );
    }
}
