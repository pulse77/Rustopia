use super::*;

/// Row 4 is solid ground; the avatar stands on it in tile (1, 3).
fn scene(actions: [u8; 2]) -> (World, ItemDatabase, Player) {
    let (world, mut db, mut player) = crate::avatar::tests::scene();
    player.position = [38., 98.];
    let blank = db.records[0].clone();
    for action in actions {
        let id = db.records.len() as u32;
        db.records.push(ItemInfo { id, action, ..blank.clone() });
    }
    (world, db, player)
}

fn held(actions: [u8; 2], index: usize, planter: usize, change: impl Fn(&mut World, &mut Player)) -> Vec<([u32; 2], u32)> {
    let (mut world, db, mut player) = scene(actions);
    change(&mut world, &mut player);
    let first = db.records.len() - 2;
    cells(&world, &db, &player, (first + index) as u16, (first + planter) as u32)
}

#[test]
fn a_block_goes_on_empty_tiles_outside_the_body() {
    let shown = held([17, 17], 0, 0, |_, _| ());
    assert!(shown.iter().all(|(_, cell)| *cell == 1));
    assert!(shown.contains(&([0, 3], 1)) && shown.contains(&([3, 2], 1)));
    // Not where the avatar stands, and not in the ground.
    assert!(!shown.iter().any(|([x, y], _)| [*x, *y] == [1, 3] || *y == 4));
    // One more block of reach brings in one more column.
    let far = held([17, 17], 0, 0, |_, p| p.extra.build_bonus = 1.);
    assert!(!shown.iter().any(|(t, _)| t[0] == 4) && far.iter().any(|(t, _)| t[0] == 4));
}

#[test]
fn a_background_goes_everywhere_and_a_seed_only_on_the_ground() {
    let shown = held([18, 17], 0, 0, |_, _| ());
    assert!(shown.contains(&([1, 3], 3)) && shown.contains(&([1, 4], 3)));
    let seeds = held([SEED, 17], 0, 0, |_, _| ());
    assert!(seeds.contains(&([1, 3], 1)) && seeds.iter().all(|(t, _)| t[1] == 3));
    // A planter counts as what it holds.
    assert_eq!(held([SEED, PLANTER], 1, 0, |_, _| ()), seeds);
}

#[test]
fn fists_clothes_and_food_light_no_tiles() {
    for action in [FIST, WRENCH, CONSUMABLE, CLOTHES, ARTIFACT] {
        assert_eq!(held([action, 17], 0, 0, |_, _| ()), []);
    }
}

#[test]
fn rows_are_named_after_their_notes() {
    let names: String = (0..10).map(note).collect();
    assert_eq!(names, "BAGFEDCBAG");
}

#[test]
fn numbers_thin_out_when_the_camera_is_far() {
    assert_eq!([8.8, 2., 1.].map(|zoom| step(zoomed_out(zoom, 1024.))), [1, 2, 4]);
}
