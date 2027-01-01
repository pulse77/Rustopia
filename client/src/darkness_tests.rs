// SPDX-License-Identifier: MIT
//! Regression tests for dark caves (5.63 HandleLighting 14046c350 and its helpers).
use super::*;

const CAVE: u16 = 2;
const TORCH: u16 = 3;
const LAMP: u16 = 4;

/// An 8x8 world of dark background; the fifth row is solid and the player stands above it.
fn scene() -> (World, ItemDatabase, Player) {
    let (mut world, mut db, mut player) = crate::avatar::tests::scene();
    let mut plain = db.records[1].clone();
    plain.collision_type = 0;
    db.records.resize(8, plain);
    for (id, item) in db.records.iter_mut().enumerate() {
        item.id = id as u32;
    }
    db.records[CAVE as usize].visual_effect = 33;
    db.records[TORCH as usize].visual_effect = 34;
    db.records[LAMP as usize].visual_effect = 35;
    world.tiles.iter_mut().for_each(|t| t.background = CAVE);
    player.position = [32., 96.];
    player.size = [20., 30.];
    player.clothing = [0; 9];
    player.state = [0; 2];
    player.invisible = false;
    (world, db, player)
}

fn run(dark: &mut Darkness, world: &World, db: &ItemDatabase, player: Option<&Player>, frames: usize) {
    let inventory = Inventory::default();
    for _ in 0..frames {
        dark.advance(&Input {
            dt: 0.1,
            detail: 1.,
            ms: 0,
            world,
            db,
            player,
            inventory: &inventory,
            camera: Camera { origin: [0.; 2], zoom: 1. },
            size: [256.; 2],
        });
    }
}

#[test]
fn a_dark_world_starts_black_and_only_the_player_lights_it() {
    let (world, db, player) = scene();
    let mut dark = Darkness::default();
    run(&mut dark, &world, &db, None, 1);
    assert!(dark.hides(0) && dark.hides(63));
    assert_eq!(dark.alpha(0), Some(255));
    run(&mut dark, &world, &db, Some(&player), 40);
    assert!(dark.now[3 * 8 + 1] < 0.8, "own tile: {}", dark.now[3 * 8 + 1]);
    assert!(!dark.hides(3 * 8 + 1));
    assert!(dark.hides(63), "the far corner stays black");
}

#[test]
fn ordinary_backgrounds_are_never_dark() {
    let (mut world, db, player) = scene();
    world.tiles.iter_mut().for_each(|t| t.background = 0);
    let mut dark = Darkness::default();
    run(&mut dark, &world, &db, Some(&player), 5);
    assert!((0..64).all(|i| !dark.hides(i) && dark.alpha(i).is_none()));
}

#[test]
fn light_blocks_need_a_clear_view_and_a_switch() {
    let (mut world, db, mut player) = scene();
    player.position = [0., 224.];
    let torch = 8 + 5;
    world.tiles[torch].foreground = TORCH;
    let mut dark = Darkness::default();
    run(&mut dark, &world, &db, Some(&player), 40);
    assert_eq!(dark.next[torch], 0.);
    assert!(dark.next[torch + 1] < 0.6);
    // Row 4 is solid: the row under it is in range but gets no light through it.
    assert!(dark.hides(5 * 8 + 5));

    world.tiles[torch].foreground = LAMP;
    run(&mut dark, &world, &db, Some(&player), 60);
    assert!(dark.next[torch] > 0.9, "a lamp that is off is dark");
    world.tiles[torch].flags |= 0x40;
    run(&mut dark, &world, &db, Some(&player), 1);
    assert_eq!(dark.next[torch], 0.);
}

#[test]
fn rays_ignore_the_starting_tile_platforms_and_nothing_else() {
    let (mut world, mut db, _) = scene();
    let through = |world: &World, db: &ItemDatabase| ray(world, db, [48., 112.], [48., 208.]);
    assert!(!through(&world, &db), "solid row");
    db.records[1].collision_type = 2;
    assert!(through(&world, &db), "platforms let light through");
    db.records[1].collision_type = 1;
    assert!(ray(&world, &db, [48., 140.], [48., 180.]), "starts inside the solid row");
    assert!(!ray(&world, &db, [16., 16.], [16., -80.]), "leaves the world");
    world.tiles[33].foreground = 0;
    assert!(through(&world, &db));
}

#[test]
fn sight_range_follows_563() {
    let tiles = |set: &[(usize, u16)], extra, koi, vision| {
        let mut worn = [0; 9];
        set.iter().for_each(|&(slot, id)| worn[slot] = id);
        sight_range(&worn, extra, koi, vision) / 32.
    };
    assert_eq!(tiles(&[], 0, false, false), 1.);
    assert_eq!(tiles(&[(5, 3578)], 0, false, false), 5.);
    assert_eq!(tiles(&[(5, 214)], 0, false, false), 3.);
    assert_eq!(tiles(&[(5, 214)], 1, false, false), 4.);
    assert_eq!(tiles(&[(5, 3792), (0, 3574)], 0, false, false), 6., "capped");
    assert_eq!(tiles(&[(0, 3792)], 0, false, false), 1., "wrong slot");
    assert_eq!(tiles(&[(5, 13834)], 0, true, false), 4.);
    assert_eq!(tiles(&[(5, 13834)], 0, false, false), 1.);
    assert_eq!(tiles(&[], 0, false, true), 6.);
    assert_eq!(tiles(&[(5, 8962)], 0, false, true), 10.);
}

#[test]
fn night_vision_halves_the_darkness_and_tints_it() {
    let (world, db, mut player) = scene();
    player.clothing[8] = 11558;
    let mut dark = Darkness::default();
    run(&mut dark, &world, &db, Some(&player), 3);
    assert_eq!(dark.night_vision, Some(NIGHT_VISION));
    assert!(dark.now.iter().all(|&v| v <= 0.5));
    assert!((0..64).all(|i| !dark.hides(i)));
    assert_eq!(colour("201,15,71"), Some([201, 15, 71]));
    assert_eq!(colour("201,15"), None);
}

#[test]
fn night_goggles_need_the_key_or_the_world_lock() {
    let (world, _, mut player) = scene();
    player.clothing[4] = 3576;
    let mut inventory = Inventory::default();
    assert!(!night_vision(&player, &world, &inventory));
    inventory.stacks.insert(3306, crate::inventory::Stack { amount: 1, flags: 0 });
    assert!(night_vision(&player, &world, &inventory));
}

#[test]
fn placing_a_block_resets_the_tile() {
    let (mut world, db, player) = scene();
    let mut dark = Darkness::default();
    run(&mut dark, &world, &db, Some(&player), 3);
    assert!(dark.now[63] > 0.99);
    world.tiles[63].foreground = 5;
    dark.track(&world, &db, 63);
    assert_eq!([dark.now[63], dark.next[63]], [0.; 2]);
}

#[test]
fn faint_squares_are_skipped() {
    let (world, db, _) = scene();
    let mut dark = Darkness::default();
    run(&mut dark, &world, &db, None, 1);
    dark.hidden[0] = false;
    dark.now[0] = 10.9 / 255.;
    assert_eq!(dark.alpha(0), None);
    dark.now[0] = 11.5 / 255.;
    assert_eq!(dark.alpha(0), Some(11));
}

#[test]
fn a_flying_fire_lights_the_tiles_around_it() {
    let (world, db, _) = scene();
    let mut dark = Darkness::default();
    run(&mut dark, &world, &db, None, 1);
    dark.flash(&world, [80., 80.]);
    let at = |x: usize, y: usize| dark.now[y * 8 + x];
    assert_eq!([at(2, 2), at(1, 2), at(2, 3), at(1, 1), at(4, 2)], [0.4, 0.65, 0.65, 0.8, 1.]);
    assert!(!dark.hides(2 * 8 + 2) && dark.hides(2 * 8 + 4));
    // Outside the world and on a lit tile it does nothing.
    dark.flash(&world, [-5., 80.]);
}
