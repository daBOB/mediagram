use super::*;

/// The keys of the file's lines that carry `field` (`asked` or `cleared`), in order.
fn lines_with(path: &Path, field: &str) -> Vec<String> {
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap()[field].as_str().map(String::from))
        .collect()
}

fn asked_lines(path: &Path) -> Vec<String> {
    lines_with(path, "asked")
}

#[test]
fn each_newly_asked_key_is_appended_once_with_the_time() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(FILE_NAME);
    let asked = Asked::new(Some(path.clone()));
    asked.lock().extend(["a".to_string(), "b".to_string()]);
    asked.lock().insert("a".into());
    assert!(asked.lock().contains("b"), "a read appends nothing");
    let mut lines = asked_lines(&path);
    lines.sort();
    assert_eq!(lines, ["a", "b"]);
    let first: serde_json::Value = serde_json::from_str(std::fs::read_to_string(&path).unwrap().lines().next().unwrap()).unwrap();
    assert!(first["unix_ms"].as_u64().unwrap() > 0);
}

#[test]
fn a_key_added_again_under_a_later_lock_after_the_set_was_emptied_is_recorded_again() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(FILE_NAME);
    let asked = Asked::new(Some(path.clone()));
    asked.lock().insert("a".into());
    asked.lock().clear();
    asked.lock().insert("a".into());
    assert_eq!(asked_lines(&path), ["a", "a"]);
    assert_eq!(lines_with(&path, "cleared"), ["a"]);
}

#[test]
fn a_new_night_picks_up_where_the_file_left_off() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(FILE_NAME);
    let last_night = Asked::new(Some(path.clone()));
    last_night.lock().extend(["a".to_string(), "b".to_string(), "c".to_string()]);
    // A pack starting over forgets its keys; the next night must not bring them back.
    last_night.lock().retain(|k| k != "a");
    let tonight = Asked::new(Some(path.clone()));
    let mut set: Vec<String> = tonight.lock().iter().cloned().collect();
    set.sort();
    assert_eq!(set, ["b", "c"]);
    assert_eq!(asked_lines(&path).len(), 3, "replaying writes nothing");
}

#[test]
fn a_line_cut_short_is_skipped_when_the_night_starts() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(FILE_NAME);
    std::fs::write(&path, "{\"asked\":\"a\",\"unix_ms\":1}\n{\"asked\":\"b\",\"unix\n").unwrap();
    assert_eq!(Asked::new(Some(path)).lock().iter().collect::<Vec<_>>(), ["a"]);
}

#[test]
fn without_a_file_only_tonight_is_kept() {
    let asked = Asked::default();
    asked.lock().insert("a".into());
    assert!(asked.lock().contains("a"));
}

#[test]
fn the_history_lives_beside_the_game_log() {
    assert_eq!(beside(Path::new("/data/files/grand-allee-log.jsonl")), Path::new("/data/files/question-history.jsonl"));
}

#[test]
fn a_game_on_the_next_night_asks_nothing_the_last_night_asked() {
    use crate::letztes_wort_config::{PROMPTS, letztes_wort_prompts};
    use rand::SeedableRng;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(FILE_NAME);
    let mut rng = rand::rngs::StdRng::seed_from_u64(7);
    // All but four, so a fresh start would almost surely repeat one.
    let last_night: Vec<&str> = letztes_wort_prompts(PROMPTS.len() - 4, &mut rng, &mut Asked::new(Some(path.clone())).lock())
        .iter()
        .map(|p| p.q.as_str())
        .collect();
    let tonight = letztes_wort_prompts(4, &mut rng, &mut Asked::new(Some(path)).lock());
    assert!(tonight.iter().all(|p| !last_night.contains(&p.q.as_str())), "{last_night:?} came back");
}
