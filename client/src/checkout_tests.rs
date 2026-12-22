// SPDX-License-Identifier: MIT
use super::*;

fn world(width: u32, height: u32, placed: &[(usize, u16, u16)]) -> World {
    let tile = Tile {
        component: None,
        foreground: 0,
        background: 0,
        parent: 0,
        flags: 0,
        extra: None,
        received_at: Default::default(),
        damage: Default::default(),
        effect_timer: Default::default(),
        popped_until: Default::default(),
    };
    let mut tiles = vec![tile; (width * height) as usize];
    for &(index, item, flags) in placed {
        (tiles[index].foreground, tiles[index].flags) = (item, flags);
    }
    World {
        respawn_timeout: false,
        adventure: Default::default(),
        battle_weather: None,
        version: 27,
        flags: 0,
        name: b"HUB".to_vec(),
        width,
        height,
        tiles,
        world_lock: None,
        objects: vec![],
        last_object_uid: 0,
        environment: None,
        serialization: None,
    }
}

fn sides(edges: &[Edge], index: usize) -> Vec<u8> {
    edges.iter().filter(|e| e.index == index).map(|e| e.side).collect()
}

#[test]
fn a_hidden_counter_has_no_area() {
    assert!(edges(&world(5, 4, &[(7, COUNTER, ROW)]), 3).is_empty());
    assert!(edges(&world(5, 4, &[(7, COUNTER, 0)]), 3).is_empty());
}

#[test]
fn counter_row_spans_the_world_and_has_open_ends() {
    // Two counters in the same row share one area.
    let e = edges(&world(5, 4, &[(6, COUNTER, SHOWN | ROW), (8, COUNTER, SHOWN | ROW)]), 3);
    assert_eq!(e.len(), 10);
    assert!((5..10).all(|i| sides(&e, i) == [1, 3]));
    assert!(e.iter().all(|e| e.counter));
}

#[test]
fn counter_column_spans_the_world() {
    let e = edges(&world(5, 4, &[(7, COUNTER, SHOWN)]), 3);
    assert_eq!(e.len(), 8);
    assert!([2, 7, 12, 17].iter().all(|&i| sides(&e, i) == [0, 2]));
}

#[test]
fn areas_at_the_border_have_no_outer_line() {
    let e = edges(&world(5, 4, &[(0, COUNTER, SHOWN | ROW)]), 3);
    assert!((0..5).all(|i| sides(&e, i) == [1]));
}

#[test]
fn extractor_area_follows_its_direction() {
    let e = edges(&world(10, 3, &[(13, EXTRACTOR, 0)]), 3);
    assert_eq!([14, 15, 16].map(|i| sides(&e, i)), [vec![1, 2, 3], vec![1, 3], vec![0, 1, 3]]);
    assert_eq!(e.len(), 8);
    assert!(e.iter().all(|e| !e.counter));
    let e = edges(&world(10, 3, &[(15, EXTRACTOR, FACES_LEFT)]), 3);
    assert_eq!([12, 13, 14].map(|i| sides(&e, i)), [vec![1, 2, 3], vec![1, 3], vec![0, 1, 3]]);
}

#[test]
fn extractor_area_is_cut_at_the_border_and_merges() {
    // Only columns 0 and 1 are left of column 2; the first end is outside.
    let e = edges(&world(10, 3, &[(12, EXTRACTOR, FACES_LEFT)]), 3);
    assert_eq!([10, 11].map(|i| sides(&e, i)), [vec![1, 3], vec![0, 1, 3]]);
    // 14..16 and 15..17 overlap: each tile appears once, with both sets of ends.
    let e = edges(&world(10, 3, &[(13, EXTRACTOR, 0), (18, EXTRACTOR, FACES_LEFT)]), 3);
    assert_eq!(
        [14, 15, 16, 17].map(|i| sides(&e, i)),
        [vec![1, 2, 3], vec![1, 2, 3], vec![0, 1, 3], vec![0, 1, 3]]
    );
}
