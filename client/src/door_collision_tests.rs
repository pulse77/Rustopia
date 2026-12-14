use crate::{
    avatar::{Input, Player},
    items::ItemDatabase,
    world::{LockData, Tile, TileExtra, World},
};
use std::time::Duration;

fn scene() -> (World, ItemDatabase, Player) {
    let bytes = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("gameFiles/Growtopia v2-994/items.dat"),
    )
    .unwrap();
    let items = ItemDatabase::parse_network(&bytes).unwrap();
    let mut world = World {
        version: 3,
        flags: 0,
        name: b"TEST".to_vec(),
        width: 8,
        height: 8,
        tiles: vec![
            Tile {
                foreground: 0,
                background: 0,
                parent: 0,
                flags: 0,
                extra: None,
                damage: Default::default()
            };
            64
        ],
        world_lock: None,
        objects: vec![],
        last_object_uid: 0,
        serialization: None,
        environment: None,
    };
    for tile in &mut world.tiles[32..40] {
        tile.foreground = 2;
    }
    let player=Player::spawn(b"spawn|avatar\nnetID|1\nuserID|77\nname|Probe\ntype|local\ninvis|0\nmstate|0\nsmstate|0\nposXY|64|98\ncolrect|0|0|20|30\n").unwrap();
    (world, items, player)
}
fn move_right(player: &mut Player, world: &World, items: &ItemDatabase) {
    for frame in 0..120 {
        player
            .step(
                Input {
                    right: true,
                    ..Default::default()
                },
                world,
                items,
                1. / 60.,
                Duration::from_secs_f32(frame as f32 / 60.),
            )
            .unwrap();
    }
}
fn lock(owner: i32, access: Vec<i32>) -> TileExtra {
    TileExtra::Lock(LockData {
        flags: 0,
        owner,
        access,
        guild: None,
        modern_tail: None,
    })
}

fn wire_map(tiles: &[Vec<u8>]) -> Vec<u8> {
    let mut bytes = 3u16.to_le_bytes().to_vec();
    bytes.extend(0u32.to_le_bytes());
    bytes.extend(4u16.to_le_bytes());
    bytes.extend(b"TEST");
    for n in [tiles.len() as u32, 1, tiles.len() as u32] {
        bytes.extend(n.to_le_bytes());
    }
    for tile in tiles {
        bytes.extend(tile);
    }
    bytes.extend([0; 20]);
    bytes
}
fn wire_tile(id: u16, parent: u16, flags: u16, extra: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for n in [id, 0, 0, flags] {
        bytes.extend(n.to_le_bytes());
    }
    if flags & 2 != 0 {
        bytes.extend(parent.to_le_bytes());
    }
    bytes.extend(extra);
    bytes
}
fn wire_lock(flags: u8, owner: i32, access: &[i32]) -> Vec<u8> {
    let mut bytes = vec![3, flags];
    bytes.extend(owner.to_le_bytes());
    bytes.extend((access.len() as u32).to_le_bytes());
    for user in access {
        bytes.extend(user.to_le_bytes());
    }
    bytes
}

#[test]
fn serialized_locks_keep_signed_ids_parent_precedence_and_bounds() {
    let (_, items, _) = scene();
    let tiles = [
        wire_tile(2810, 0, 0, &[]),
        wire_tile(242, 0, 1, &wire_lock(0x80, 99, &[77, -8])),
        wire_tile(202, 0, 1, &wire_lock(0, 44, &[])),
        wire_tile(2810, 2, 2, &[]),
        wire_tile(1796, 0, 1, &wire_lock(0, 88, &[55])),
    ];
    let bytes = wire_map(&tiles);
    let world = World::parse(&bytes, &items).unwrap();
    assert_eq!(world.world_lock, Some(4)); // Last Windows-recognized world lock wins.
    assert!(world.can_edit(0, Some(55)).unwrap());
    assert!(!world.can_edit(0, Some(77)).unwrap());
    assert!(world.can_edit(1, Some(-8)).unwrap());
    assert!(!world.can_edit(1, None).unwrap()); // Extra flags do not mean public.
    assert!(world.can_edit(3, Some(44)).unwrap());
    assert!(!world.can_edit(3, Some(55)).unwrap()); // Parent overrides world lock.
    let mut invalid = world.clone();
    invalid.tiles[3].parent = 60000;
    assert!(invalid.can_edit(3, Some(44)).is_err());
    for end in 24..bytes.len() {
        assert!(World::parse(&bytes[..end], &items).is_err());
    }
    let mut oversized = wire_lock(0, 99, &[]);
    oversized[6..10].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(World::parse(&wire_map(&[wire_tile(242, 0, 1, &oversized)]), &items).is_err());
}

#[test]
fn guild_network_tail_uses_v9_property_word_not_initial_item_flags() {
    let (_, items, _) = scene();
    assert_ne!(items.records[3798].flags & 0x200, 0);
    assert_eq!(
        items.records[3798].extension_v9.as_ref().unwrap()[0] & 0x200,
        0
    );
    assert_ne!(
        items.records[5818].extension_v9.as_ref().unwrap()[0] & 0x200,
        0
    );
    let mut vip = vec![2, 0, 0]; // Empty label followed by owner.
    vip.extend(77i32.to_le_bytes());
    let mut entrance = vec![1, 0, 0, 0, 0x80]; // Empty label, door flags, guild flags.
    for field in [123u32, 2, 3, 4] {
        entrance.extend(field.to_le_bytes());
    }
    let mut guild_lock = wire_lock(0x40, 77, &[]);
    for field in [123u32, 6, 7, 8] {
        guild_lock.extend(field.to_le_bytes());
    }
    let bytes = wire_map(&[
        wire_tile(3798, 0, 1, &vip),
        wire_tile(5818, 0, 1, &entrance),
        wire_tile(5814, 0, 1, &guild_lock),
        wire_tile(2, 0, 0, &[]),
    ]);
    let world = World::parse(&bytes, &items).unwrap();
    assert!(matches!(
        &world.tiles[0].extra,
        Some(TileExtra::Sign {
            owner: 77,
            guild: None,
            ..
        })
    ));
    let Some(TileExtra::Door {
        guild: Some(guild), ..
    }) = &world.tiles[1].extra
    else {
        panic!("guild door");
    };
    assert_eq!(guild.flags, 0x80);
    assert_eq!(guild.fields, [123, 2, 3, 4]);
    let Some(TileExtra::Lock(lock)) = &world.tiles[2].extra else {
        panic!("guild lock");
    };
    assert_eq!(lock.guild.as_ref().unwrap().flags, 0x40);
    assert_eq!(lock.guild.as_ref().unwrap().fields, [123, 6, 7, 8]);
    assert_eq!(world.tiles[3].foreground, 2);
}

#[test]
fn vents_and_access_doors_follow_user_id_not_net_id() {
    let (mut world, items, player) = scene();
    for id in [
        2810, 224, 60, 552, 686, 972, 1162, 3126, 4240, 5036, 5748, 7066, 7164, 7860,
    ] {
        assert_eq!(items.records[id].collision_type, 3);
        world.tiles[28].foreground = id as u16;
        for (owner, access, public, passes) in [
            (77, vec![], false, true),
            (99, vec![77], false, true),
            (1, vec![], false, false),
            (99, vec![1], false, false),
            (99, vec![], true, true),
        ] {
            world.tiles[18].foreground = 202;
            world.tiles[18].extra = Some(lock(owner, access));
            world.tiles[28].parent = 18;
            world.tiles[28].flags = if public { 0x80 } else { 0 };
            let mut p = player.clone();
            move_right(&mut p, &world, &items);
            if passes {
                assert!(p.position[0] > 160., "item{id}");
            } else {
                assert!(p.position[0] <= 108., "item{id}");
            }
        }
    }
}
#[test]
fn unowned_and_world_locked_vent_collision_changes_without_reconnecting() {
    let (mut world, items, player) = scene();
    world.tiles[28].foreground = 2810;
    assert!(world.can_edit(28, None).unwrap());
    let mut p = player.clone();
    move_right(&mut p, &world, &items);
    assert!(p.position[0] > 160.);
    world.tiles[18].foreground = 242;
    world.tiles[18].extra = Some(lock(99, vec![]));
    world.refresh_world_lock();
    assert_eq!(world.world_lock, Some(18));
    let mut p = player.clone();
    move_right(&mut p, &world, &items);
    assert!(p.position[0] <= 108.);
    world.tiles[18].flags = 0x80;
    let mut p = player.clone();
    move_right(&mut p, &world, &items);
    assert!(p.position[0] > 160.);
    world.tiles[18].flags = 0;
    world.tiles[18].extra = Some(lock(99, vec![77]));
    let mut p = player;
    move_right(&mut p, &world, &items);
    assert!(p.position[0] > 160.);
}

#[test]
fn authoritative_world_lock_removal_discards_cached_permissions() {
    let (mut world, items, _) = scene();
    world.tiles[28].foreground = 2810;
    world.tiles[18].foreground = 242;
    world.tiles[18].extra = Some(lock(99, vec![]));
    world.refresh_world_lock();
    assert!(!world.can_edit(28, Some(77)).unwrap());
    let mut packet = vec![0; 56];
    packet[20..24].copy_from_slice(&18i32.to_le_bytes());
    packet[44..48].copy_from_slice(&2i32.to_le_bytes());
    packet[48..52].copy_from_slice(&2i32.to_le_bytes());
    crate::interaction::tile_change_at(&mut world, &items, &packet, Duration::ZERO).unwrap();
    assert_eq!(world.world_lock, None);
    assert!(world.can_edit(28, Some(77)).unwrap());
    assert_eq!(world.tiles[18].foreground, 0);
}

#[test]
fn serialized_public_updates_change_collision_for_unauthorized_players_immediately() {
    let (mut world, items, player) = scene();
    world.tiles[18].foreground = 242;
    world.tiles[18].extra = Some(lock(99, vec![]));
    world.refresh_world_lock();
    for id in [
        2810, 224, 60, 552, 686, 972, 1162, 3126, 4240, 5036, 5748, 7066, 7164, 7860, 3798,
    ] {
        let mut extra = vec![2, 0, 0];
        extra.extend(99i32.to_le_bytes());
        let extra = if id == 3798 { extra } else { vec![] };
        let base = if id == 3798 { 1 } else { 0 };
        for (flags, passes) in [(base, false), (base | 0x80, true), (base, false)] {
            let bytes = wire_tile(id, 0, flags, &extra);
            world
                .replace_tile(28, &bytes, &items, Duration::ZERO)
                .unwrap();
            let mut p = player.clone();
            move_right(&mut p, &world, &items);
            assert_eq!(p.position[0] > 160., passes, "item{id} flags{flags}");
            let previous = world.tiles[28].flags;
            assert!(
                world
                    .replace_tile(28, &bytes[..bytes.len() - 1], &items, Duration::ZERO)
                    .is_err()
            );
            assert_eq!(world.tiles[28].flags, previous);
            assert_eq!(world.world_lock, Some(18));
        }
    }
}
#[test]
fn vip_entrance_uses_own_extra_and_missing_user_id_never_borrows_net_id() {
    let (mut world, items, player) = scene();
    world.tiles[28].foreground = 3798;
    assert_eq!(items.records[3798].collision_type, 6);
    for (owner, public, passes) in [(77, false, true), (1, false, false), (99, true, true)] {
        world.tiles[28].extra = Some(TileExtra::Sign {
            label: vec![],
            owner,
            guild: None,
        });
        world.tiles[28].flags = if public { 0x80 } else { 0 };
        let mut p = player.clone();
        move_right(&mut p, &world, &items);
        assert_eq!(p.position[0] > 160., passes);
    }
    world.tiles[28].flags = 0x80;
    world.tiles[28].extra = None;
    let mut p = player.clone();
    move_right(&mut p, &world, &items);
    assert!(p.position[0] <= 108.);
    world.tiles[28].flags = 0;
    world.tiles[28].extra = Some(TileExtra::Sign {
        label: vec![],
        owner: 1,
        guild: None,
    });
    let mut p = player;
    p.user_id = None;
    move_right(&mut p, &world, &items);
    assert!(p.position[0] <= 108.);
}
#[test]
fn duct_background_and_toggle_doors_preserve_distinct_collision_rules() {
    let (mut world, items, player) = scene();
    world.tiles[28].background = 2796;
    assert_eq!(items.records[2796].collision_type, 0);
    let mut p = player.clone();
    move_right(&mut p, &world, &items);
    assert!(p.position[0] > 160.);
    for (id, flag, passes) in [
        (598, 0, false),
        (598, 0x40, true),
        (3286, 0, false),
        (3286, 0x40, true),
        (1226, 0, true),
        (1226, 0x40, false),
    ] {
        world.tiles[28].foreground = id;
        world.tiles[28].flags = flag;
        let mut p = player.clone();
        move_right(&mut p, &world, &items);
        assert_eq!(p.position[0] > 160., passes, "item{id} flags{flag}");
    }
}

#[test]
fn dragon_gate_open_flag_controls_collision() {
    let (mut world, db, mut player) = scene();
    assert_eq!(db.records[598].collision_type, 4);
    world.tiles[27].foreground = 598;
    move_right(&mut player, &world, &db);
    assert!(player.position[0] + player.size[0] <= 96.);
    world.tiles[27].flags |= 64;
    move_right(&mut player, &world, &db);
    assert!(player.position[0] > 96.);
}
