// SPDX-License-Identifier: MIT
use super::*;
use std::time::Duration;

const GENERATOR: u16 = 4992;
const PUNCH_JAMMER: u16 = 1276;

fn scene() -> (World, ItemDatabase, Player) {
    let (world, _, player) = crate::avatar::tests::scene();
    let mut db = crate::hazards::tests::database(5667);
    for id in [GENERATOR, PUNCH_JAMMER] {
        let item = &mut db.records[usize::from(id)];
        (item.action, item.break_hits, item.reset_time) = (12, 200, 5);
    }
    (world, db, player)
}

fn hit(world: &mut World, db: &ItemDatabase, at: usize) {
    let mut b = vec![0; 56];
    b[20..24].copy_from_slice(&6i32.to_le_bytes());
    b[44..48].copy_from_slice(&(at as i32).to_le_bytes());
    crate::interaction::tile_damage(world, db, &b, Duration::from_secs(1)).unwrap();
}

#[test]
fn switches_follow_hits_and_end_with_the_block() {
    let (mut world, db, _) = scene();
    assert!(!antigravity_on(&world));
    world.tiles[1].foreground = GENERATOR;
    world.tiles[2].foreground = PUNCH_JAMMER;
    for at in [1, 2] {
        hit(&mut world, &db, at);
    }
    assert!(antigravity_on(&world) && crate::world::punch_jammer_on(&world));
    // A second hit before the damage heals only turns the Punch Jammer.
    for at in [1, 2] {
        hit(&mut world, &db, at);
    }
    assert!(antigravity_on(&world) && !crate::world::punch_jammer_on(&world));
    crate::interaction::set_foreground(&mut world, 1, &db.records[0]);
    assert!(!antigravity_on(&world));
}

#[test]
fn the_other_jammers_change_nothing_here() {
    let (mut world, _, _) = scene();
    for (i, id) in [226, 1278, 3616, 3750, 4758, 4884].into_iter().enumerate() {
        world.tiles[i].foreground = id;
        world.tiles[i].flags = 0x40;
    }
    assert!(!antigravity_on(&world) && !crate::world::punch_jammer_on(&world));
}

#[test]
fn a_punch_jammer_stops_the_knockback_and_the_sound() {
    let (_, _, player) = scene();
    let from = [player.position[0] - 64., player.position[1]];
    let punched = |jammed, own: &str| {
        let mut p = player.clone();
        p.pending_sounds.clear();
        p.velocity = [0.; 2];
        p.extra.weapon_sfx[1] = own.into();
        p.on_punched(from, 300., 0, jammed);
        (p.velocity[0], p.pending_sounds.pop_front().map(|s| s.into_owned()))
    };
    assert_eq!(punched(false, ""), (300., Some("audio/punch.wav".into())));
    assert_eq!(punched(false, "audio/zap.wav"), (300., Some("audio/zap.wav".into())));
    assert_eq!(punched(true, "audio/zap.wav"), (0., None));
}

#[test]
fn the_pineapple_floats_over_a_protected_avatar() {
    let (_, mut db, mut player) = scene();
    let item = &mut db.records[usize::from(GUARDIAN_PINEAPPLE)];
    (item.texture, item.texture_x, item.texture_y) = (b"tiles_page6.rttex".to_vec(), 12, 5);
    player.position = [100., 200.];
    player.size = [20., 30.];
    player.facing_left = false;
    player.state = [PINEAPPLE_AURA, 0];
    assert!(aura(&player, &db, 0).is_none(), "the bit belongs to the second word");
    player.state = [0, PINEAPPLE_AURA];
    let layer = aura(&player, &db, 0).unwrap();
    assert_eq!((layer.cell, layer.anchor, layer.mirror), ([13, 5], [113., 217.], Some(false)));
    assert_eq!((layer.scale, layer.tint[3]), ([0.4; 2], 150));
    player.facing_left = true;
    let layer = aura(&player, &db, 250).unwrap();
    assert_eq!((layer.cell, layer.anchor[0], layer.mirror), ([14, 5], 107., Some(true)));
    assert!((layer.scale[0] - 0.6).abs() < 1e-5);
}
