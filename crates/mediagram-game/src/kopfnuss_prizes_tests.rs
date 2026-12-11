use std::collections::BTreeMap;

use super::*;
use crate::protocol::Placed;

fn ranking(places: &[(PlayerId, u8)]) -> Ranking {
    Ranking { places: places.iter().map(|&(player, place)| Placed { player, place }).collect(), side: false, hide_points: false }
}

#[test]
fn prizes_by_place() {
    assert_eq!([prize(1, 5), prize(2, 3), prize(3, 1), prize(4, 1), prize(1, 0)], [3000, 2000, 1000, 500, 500]);
}

#[test]
fn a_shared_first_place_skips_second() {
    let gained = BTreeMap::from([(1, 4), (2, 4), (3, 2)]);
    let before = BTreeMap::from([(1, 100), (2, 0), (3, 5000)]);
    let rows = settle(&ranking(&[(1, 1), (2, 1), (3, 3)]), Pays::Prize, &gained, &before);
    let by: BTreeMap<PlayerId, (Option<u8>, i32, i32)> = rows.iter().map(|r| (r.player, (r.place, r.gained, r.total))).collect();
    assert_eq!(by[&1], (Some(1), 3000, 3100));
    assert_eq!(by[&2], (Some(1), 3000, 3000));
    assert_eq!(by[&3], (Some(3), 1000, 6000));
    assert_eq!(rows.iter().map(|r| r.player).collect::<Vec<_>>(), [3, 1, 2], "highest total first");
}

#[test]
fn own_points_go_on_the_total_as_they_are() {
    let rows = settle(&ranking(&[(1, 1), (2, 2)]), Pays::Own, &BTreeMap::from([(1, 875), (2, 0)]), &BTreeMap::from([(1, 1000)]));
    let by: BTreeMap<PlayerId, (Option<u8>, i32, i32)> = rows.iter().map(|r| (r.player, (r.place, r.gained, r.total))).collect();
    assert_eq!((by[&1], by[&2]), ((None, 875, 1875), (None, 0, 0)));
}
