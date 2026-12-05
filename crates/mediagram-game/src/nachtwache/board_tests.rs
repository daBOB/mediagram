use super::*;

#[test]
fn board_counts_match_transcribed_photo() {
    let b = Board::build();
    assert_eq!(b.tiles.len(), TOTAL_TILES);
    assert_eq!(b.tiles.len(), 86);

    let count = |kind: TileKind| b.tiles.iter().filter(|t| t.kind == kind).count();
    assert_eq!(count(TileKind::Gravestone), 6);
    assert_eq!(count(TileKind::Key), 6);
    assert_eq!(count(TileKind::Time), 6);
    assert_eq!(count(TileKind::Duel), 6);
    assert_eq!(count(TileKind::Fly), 6);
    assert_eq!(count(TileKind::Fate), 3);
    assert_eq!(count(TileKind::BlackHole), 2);
    assert_eq!(count(TileKind::BlackKey), 1);
    assert_eq!(count(TileKind::GateThreshold), 1);

    // Every realm owns exactly 8 outer-ring stones, including 1 gravestone, 1 key, 1 time, 1 duel, 1 fly.
    for realm in Realm::ALL {
        let mine: Vec<&Tile> = b.tiles.iter().filter(|t| t.realm == Some(realm)).collect();
        assert_eq!(mine.len(), 8, "realm {realm:?} should own 8 stones");
        assert_eq!(mine.iter().filter(|t| t.kind == TileKind::Gravestone).count(), 1);
        assert_eq!(mine.iter().filter(|t| t.kind == TileKind::Key).count(), 1);
        assert_eq!(mine.iter().filter(|t| t.kind == TileKind::Time).count(), 1);
        assert_eq!(mine.iter().filter(|t| t.kind == TileKind::Duel).count(), 1);
        assert_eq!(mine.iter().filter(|t| t.kind == TileKind::Fly).count(), 1);
    }

    // Black Key stone sits on tile 40 with spoke 5 branching inward.
    let bk = b.tile(BLACK_KEY_TILE);
    assert_eq!(bk.kind, TileKind::BlackKey);
    assert_eq!(bk.realm, None);
    assert_eq!(bk.inward, Some(TileId((SPOKE_START + 5 * SPOKE_STEPS) as u8)));
}

#[test]
fn outer_ring_loops_and_spokes_enter_inner_ring() {
    let b = Board::build();

    // Full clockwise lap returns to tile 0.
    let mut cur = TileId(0);
    for _ in 0..OUTER_LEN {
        cur = b.tile(cur).next_cw.expect("outer ring has clockwise next");
    }
    assert_eq!(cur, TileId(0));

    // Walking 4 steps from any spoke entry lands directly on its Inner Ring junction.
    for (spoke, &entry) in SPOKE_ENTRIES.iter().enumerate() {
        let reached = b.reachable(TileId(entry), 4, false);
        let expected_junction = TileId((INNER_START + spoke * 3) as u8);
        assert!(
            reached.contains(&expected_junction),
            "spoke {spoke} from outer {entry} must reach inner junction {expected_junction:?}; got {reached:?}"
        );
    }
}

#[test]
fn inner_ring_is_bidirectional_and_gate_needs_no_exact_roll() {
    let b = Board::build();
    let junction = TileId(INNER_START as u8); // 67 (11:00)

    // Without all 6 keys, moving 2 steps on inner ring reaches +2 (69) and -2 (83), never the Gate.
    let locked = b.reachable(junction, 2, false);
    assert_eq!(locked, vec![TileId(69), TileId(83)]);

    // With all 6 keys, rolling a huge 6 from junction 67 can stop early on the Gate Threshold!
    let unlocked = b.reachable(junction, 6, true);
    assert!(unlocked.contains(&GATE_THRESHOLD_ID));
}

#[test]
fn nearest_black_hole_picks_closer_side() {
    let b = Board::build();
    // Orange gravestone (right side) is closer to Blue's Black Hole (tile 16).
    let orange_bh = b.nearest_black_hole(b.gravestone(Realm::Orange));
    assert_eq!(orange_bh, TileId(16));

    // Red gravestone (left side) is closer to Red's Black Hole (tile 39).
    let red_bh = b.nearest_black_hole(b.gravestone(Realm::Red));
    assert_eq!(red_bh, TileId(39));
}

#[test]
fn backwards_seven_wraps_cleanly() {
    let b = Board::build();
    assert_eq!(b.step_backwards_outer(TileId(2), 7), TileId((OUTER_LEN - 5) as u8));
    assert_eq!(b.step_backwards_outer(TileId(10), 7), TileId(3));
}
