use super::*;

fn asked_lines(path: &Path) -> Vec<String> {
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap()["asked"].as_str().unwrap().to_string())
        .collect()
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
