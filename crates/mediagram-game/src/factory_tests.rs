use std::sync::Arc;

use super::*;
use crate::general::general_pack;

#[test]
fn a_cloned_night_shares_what_was_shown_and_asked() {
    let night = Night::for_test(Arc::new(TitlePool::new(vec![], false)), Arc::new(general_pack()), Arc::default());
    let copy = night.clone();
    copy.shown.lock().unwrap().insert("B0TEST".into());
    copy.history().insert("eine Frage".into());
    assert!(night.shown.lock().unwrap().contains("B0TEST"));
    assert!(night.history().contains("eine Frage"));
}
