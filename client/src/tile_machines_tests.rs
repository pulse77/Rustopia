// SPDX-License-Identifier: MIT
//! Regression tests for running blocks (5.63 `140477fe0`, `140478220`, `140478710`,
//! `1404741d0` and `1404611b9`).
use super::*;

/// The 8x8 test world without tiles; item 1 is a bubble machine.
fn scene() -> (World, ItemDatabase) {
    let (mut world, mut db, _) = crate::avatar::tests::scene();
    let mut plain = db.records[1].clone();
    (plain.visual_effect, plain.flags) = (0, 1);
    db.records.resize(LASER_LIGHT as usize + 1, plain);
    db.records[1].visual_effect = BUBBLE_EFFECT;
    for tile in &mut world.tiles {
        (tile.foreground, tile.background, tile.flags, tile.extra) = (0, 0, 0, None);
    }
    (world, db)
}

fn place(world: &mut World, index: usize, item: u16, flags: u16) {
    (world.tiles[index].foreground, world.tiles[index].flags) = (item, flags);
}

fn step(m: &mut Machines, world: &World, db: &ItemDatabase, dt: f32, ms: u32) -> Vec<Spawn> {
    m.advance(&Input {
        dt,
        ms,
        world,
        db,
        darkness: &Darkness::default(),
        camera: Camera { origin: [0.; 2], zoom: 1. },
        size: [128.; 2],
    })
}

fn cloud(off: i32, fade: i32) -> Option<TileExtra> {
    let bytes = [off, 1, fade].iter().flat_map(|v| v.to_le_bytes()).collect();
    Some(TileExtra::Known { kind: CLOUD_EXTRA, bytes })
}

#[test]
fn machines_puff_every_300_ms_only_while_on() {
    let (mut world, db) = scene();
    place(&mut world, 9, 1, 0);
    place(&mut world, 10, SMOKE_MACHINE, 0);
    let mut m = Machines::default();
    step(&mut m, &world, &db, 0.31, 0);
    assert!(m.puffs.is_empty());
    place(&mut world, 9, 1, ON);
    place(&mut world, 10, SMOKE_MACHINE, ON);
    let mut m = Machines::default();
    step(&mut m, &world, &db, 0.2, 0);
    assert!(m.puffs.is_empty());
    step(&mut m, &world, &db, 0.11, 0);
    assert_eq!(m.puffs.iter().map(|p| p.smoke).collect::<Vec<_>>(), [None, Some(0)]);
    assert_eq!(m.puffs[0].pos, [64., 48.]);
    assert_eq!(m.puffs[1].pos, [96., 48. + 3.2]);
    assert_eq!([m.puffs[0].scale, m.puffs[1].scale], [0.25, 1.]);
}

#[test]
fn a_flipped_machine_blows_left() {
    let (mut world, db) = scene();
    place(&mut world, 9, SMOKE_MACHINE, ON | FLIPPED);
    let mut m = Machines::default();
    step(&mut m, &world, &db, 0.3, 0);
    assert_eq!(m.puffs[0].pos[0], 32.);
    assert!(m.puffs[0].vel[0] < -78.);
}

#[test]
fn smoke_cycles_three_pictures() {
    let (mut world, db) = scene();
    place(&mut world, 9, SMOKE_MACHINE, ON);
    let mut m = Machines::default();
    for _ in 0..4 {
        step(&mut m, &world, &db, 0.3001, 0);
    }
    assert_eq!(m.puffs.iter().map(|p| p.smoke).collect::<Vec<_>>(), [Some(0), Some(1), Some(2), Some(0)]);
}

#[test]
fn machines_off_screen_rest() {
    let (mut world, db) = scene();
    // The view covers four columns and one more of padding.
    place(&mut world, 7, 1, ON);
    let mut m = Machines::default();
    step(&mut m, &world, &db, 0.3, 0);
    assert!(m.puffs.is_empty());
}

#[test]
fn a_puff_grows_then_drifts_and_ends() {
    let mut p =
        Puff { smoke: None, pos: [0.; 2], vel: [80., 0.], rises: true, scale: 0.25, life: 2. };
    assert!(p.update(0.1, 0));
    assert_eq!((p.pos, p.vel), ([8., 0.], [80., 0.]));
    assert!(p.scale > 0.25);
    p.life = 1.5;
    let scale = p.scale;
    assert!(p.update(0.1, 75));
    assert!(p.scale < scale && (p.vel[0] - 8.).abs() < 1e-3 && p.vel[1] == -8.);
    p.life = 0.05;
    assert!(!p.update(0.1, 0));
}

#[test]
fn incense_rises_from_one_of_three_spots_now_and_then() {
    let (mut world, db) = scene();
    place(&mut world, 9, INCENSE_URN, ON);
    let mut m = Machines::default();
    let mut seen = Vec::new();
    for _ in 0..1000 {
        seen.extend(step(&mut m, &world, &db, 0.5, 0));
    }
    assert!((50..200).contains(&seen.len()), "{}", seen.len());
    assert!(seen.iter().all(|(kind, p, _)| *kind == INCENSE_PARTICLE && [42., 48., 54.].contains(&p[0]) && p[1] == 39.));
    place(&mut world, 9, INCENSE_URN, 0);
    assert!((0..200).all(|_| step(&mut m, &world, &db, 0.5, 0).is_empty()));
}

#[test]
fn a_laser_light_always_turns() {
    let (mut world, _) = scene();
    place(&mut world, 9, LASER_LIGHT, 0);
    let m = Machines::default();
    let cells: Vec<u32> = (0..5).map(|i| m.look(9, &world.tiles[9], i * 100).0).collect();
    assert_eq!(cells, [0, 1, 2, 3, 0]);
}

#[test]
fn a_storm_cloud_warns_before_it_strikes() {
    let (mut world, db) = scene();
    place(&mut world, 9, STORM_CLOUD, ON);
    world.tiles[9].extra = cloud(2000, 0);
    let mut m = Machines::default();
    step(&mut m, &world, &db, 0.01, 1000);
    assert_eq!(m.look(9, &world.tiles[9], 1000), (3, 1.));
    assert_eq!(m.look(9, &world.tiles[9], 1200), (2, 1.));
    world.tiles[9].flags = 0;
    step(&mut m, &world, &db, 0.01, 5000);
    assert_eq!(m.look(9, &world.tiles[9], 6400).0, 0);
    assert_eq!(m.look(9, &world.tiles[9], 6401).0, 1);
    // Without its timing the cloud stays plain.
    world.tiles[9].extra = None;
    assert_eq!(m.look(9, &world.tiles[9], 9000), (0, 1.));
}

#[test]
fn a_storm_cloud_fades_out() {
    let (mut world, db) = scene();
    place(&mut world, 9, STORM_CLOUD, 0);
    world.tiles[9].extra = cloud(2000, 1000);
    let mut m = Machines::default();
    step(&mut m, &world, &db, 0.01, 4000);
    step(&mut m, &world, &db, 0.01, 4400);
    assert_eq!(m.look(9, &world.tiles[9], 4500).1, 0.5);
    assert_eq!(m.look(9, &world.tiles[9], 9000).1, 0.);
    world.tiles[9].extra = cloud(2000, 0);
    step(&mut m, &world, &db, 0.01, 9100);
    assert_eq!(m.look(9, &world.tiles[9], 9100).1, 1.);
}

#[test]
fn hives_send_bees_hot_ovens_sizzle_and_haunted_blocks_let_a_ghost_out() {
    let (mut world, mut db) = scene();
    (db.records[2].action, db.records[2].visual_effect) = (OVEN, 0);
    db.records[3].visual_effect = GHOST_EFFECT;
    place(&mut world, 9, BEEHIVE, 0);
    place(&mut world, 10, 2, 0);
    let count = |world: &World, kind: i32, seconds: f32| {
        let mut m = Machines::default();
        (0..(seconds * 10.) as u32).flat_map(|_| step(&mut m, world, &db, 0.1, 0)).filter(|s| s.0 == kind).count()
    };
    assert!((20..80).contains(&count(&world, BEE_PARTICLE, 100.)));
    assert_eq!(count(&world, SIZZLE_PARTICLE, 100.), 0);
    world.tiles[10].extra = Some(TileExtra::Known { kind: OVEN_EXTRA, bytes: vec![3, 0, 0, 0] });
    assert!((60..160).contains(&count(&world, SIZZLE_PARTICLE, 100.)));
    assert_eq!(count(&world, GHOST_PARTICLE, 400.), 0);
    place(&mut world, 11, 3, 0);
    assert!((1..40).contains(&count(&world, GHOST_PARTICLE, 400.)));
}
