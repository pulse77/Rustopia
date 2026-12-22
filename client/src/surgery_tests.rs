// SPDX-License-Identifier: MIT
use super::*;

/// A tile with a CBOR map of small integers.
fn tile(foreground: u16, values: &[(&str, u8)]) -> Tile {
    let (mut world, ..) = crate::avatar::tests::scene();
    let mut body = vec![0xa0 | values.len() as u8];
    for (key, value) in values {
        body.push(0x60 | key.len() as u8);
        body.extend(key.as_bytes());
        body.extend([0x18, *value]);
    }
    let mut tile = world.tiles.swap_remove(0);
    tile.foreground = foreground;
    tile.component = Some(body);
    tile
}

#[test]
fn the_table_changes_shape_with_its_state() {
    let table = |state, busy| tile(OPERATING_TABLE, &[("currentState", state), ("isInSurgery", busy)]);
    assert_eq!([(0, 0), (0, 1), (1, 0), (1, 1)].map(|(s, b)| cells(&table(s, b))), [0, 0, 2, 3]);
    assert_eq!([0, 1, 2].map(|s| table_is_surge(&table(s, 0))), [false, true, false]);
    let mut bare = table(1, 1);
    bare.component = None;
    assert!(cells(&bare) == 0 && !table_is_surge(&bare));
    assert_eq!(cells(&tile(2, &[("currentState", 1)])), 0);
}

#[test]
fn a_true_flag_counts_like_one() {
    let mut table = tile(OPERATING_TABLE, &[]);
    let mut body = vec![0xa2, 0x6c];
    body.extend(b"currentState");
    body.extend([1, 0x6b]);
    body.extend(b"isInSurgery");
    body.push(0xf5);
    table.component = Some(body);
    assert_eq!(cells(&table), 3);
}

#[test]
fn the_station_shows_its_illness_lock_and_sign() {
    let plain = station(&tile(AUTO_SURGEON, &[("selectedIllness", 24)]), 0);
    assert_eq!(plain.len(), 2);
    assert_eq!((plain[1].sheet, plain[1].cell), ("game/tiles_page10.rttex", [12, 10]));
    // An unset illness keeps the first picture.
    assert_eq!(station(&tile(AUTO_SURGEON, &[]), 0)[1].cell, [8, 22]);
    let full = tile(AUTO_SURGEON, &[("wlCount", 3), ("outOfOrder", 1)]);
    assert_eq!(station(&full, 0).iter().map(|p| p.cell).collect::<Vec<_>>(), [[17, 28], [8, 22], [18, 28], [12, 9]]);
    let alpha = |ms| station(&full, ms)[3].alpha;
    assert!(alpha(0) == 0. && (alpha(750) - 1.).abs() < 1e-4 && (alpha(375) - 0.5).abs() < 1e-4);
}

#[test]
fn stations_ask_for_their_sheets() {
    let (mut world, ..) = crate::avatar::tests::scene();
    assert!(sheets(&world).is_empty());
    world.tiles[5].foreground = AUTO_SURGEON;
    assert_eq!(sheets(&world).len(), 5);
}
