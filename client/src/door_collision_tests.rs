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
       respawn_timeout: false,
       adventure: Default::default(),
       battle_weather: None,
        version: 3,
        flags: 0,
        name: b"TEST".to_vec(),
        width: 8,
        height: 8,
        tiles: vec![
            Tile {
                component: None,
                foreground: 0,
                background: 0,
                parent: 0,
                flags: 0,
                extra: None,
                damage: Default::default(),
                received_at: std::time::Duration::ZERO,
                effect_timer: std::time::Duration::ZERO,
                popped_until: std::time::Duration::ZERO,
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

/// 5.63 IsWorldLock 14066a950: the 23 IDs of 5.43 140c9b5e0 plus 16014, for every profile.
#[test]
fn world_lock_ids_follow_the_5_63_list_for_every_profile() {
    use crate::protocol::ProtocolVersion;
    use crate::world::{is_world_lock, is_world_lock_for_profile};
    let native = [
        242, 1796, 7188, 2408, 2950, 4428, 4802, 5260, 5814, 5980, 8470, 9640, 10410, 11072,
        11550, 11586, 14296, 14536, 14538, 11902, 12654, 13200, 13636, 16014,
    ];
    assert_eq!((0..=u16::MAX).filter(|&id| is_world_lock(id)).count(), native.len());
    for id in native {
        for profile in [ProtocolVersion::Legacy2994, ProtocolVersion::Modern562] {
            assert!(is_world_lock_for_profile(id, profile), "{id} {profile:?}");
        }
    }
    for id in [202, 4994, 16012, 16016] {
        assert!(!is_world_lock(id), "{id}");
    }
    // A Pax Romana Lock (16014) and a previously missing 10410 become the world lock.
    let (mut world, _, _) = scene();
    for (index, id) in [(18, 10410), (20, 16014)] {
        world.tiles[index].foreground = id;
        world.tiles[index].extra = Some(lock(99, vec![]));
    }
    world.refresh_world_lock();
    assert_eq!(world.world_lock, Some(20));
    world.tiles[20].foreground = 202;
    world.refresh_world_lock_for_profile(ProtocolVersion::Modern562);
    assert_eq!(world.world_lock, Some(18));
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

#[test]
fn confirmed_hits_toggle_loaded_blocks_and_restore_the_original_frame() {
    let (mut world, db, _) = scene();
    let mut packet = [0u8; 56];
    packet[0] = 8;
    packet[20] = 6;
    packet[44] = 3;
    packet[48] = 3;
    for id in [596, 824, 598, 912, 1226, 226, 1276, 1278, 696] {
        for flags in [0x20, 0x60] {
            let tile = &mut world.tiles[27];
            tile.foreground = id;
            tile.flags = flags;
            tile.damage = Default::default();
            let frame = |w: &World| {
                crate::tile_visuals::timed_world_frame(w, &db, 27, false, Duration::ZERO)
            };
            let initial = frame(&world);
            crate::interaction::tile_damage(&mut world, &db, &packet, Duration::ZERO).unwrap();
            assert_eq!(world.tiles[27].flags, flags ^ 64, "{id}");
            assert_ne!(frame(&world), initial, "{id}");
            crate::interaction::tile_damage(&mut world, &db, &packet, Duration::from_millis(100))
                .unwrap();
            assert_eq!(world.tiles[27].flags, flags, "{id}");
            assert_eq!(frame(&world), initial, "{id}");
        }
    }
}

#[test]
fn passage_timer_tracks_overlap_and_expires_without_changing_permissions() {
    let (mut world, db, mut p) = scene();
    let mut players = crate::avatar::Players::default();
    p.position = [80., 98.];
    players.actors.insert(1, p);
    for id in [5036, 3798] {
        players.actors.get_mut(&1).unwrap().position[0] = 80.;
        world.tiles[27].foreground = id;
        players.visual_time = Duration::ZERO;
        players.update_passages(&world, &db, players.visual_time);
        assert!(players.passage_open(27, id));
        players.actors.get_mut(&1).unwrap().position[0] = 76.;
        for ms in [199, 200] {
            players.visual_time = Duration::from_millis(ms);
            players.update_passages(&world, &db, players.visual_time);
            assert_eq!(players.passage_open(27, id), ms < 200);
        }
        assert_eq!(world.tiles[27].flags, 0);
    }
}

#[test]
#[ignore = "requires installed Growtopia cache"]
fn installed_switch_sequence() {
    use crate::render::{Canvas, Rect};
    let root =
        std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap()).join("Growtopia");
    let db =
        ItemDatabase::parse_offline(&std::fs::read(root.join("cache/items.dat")).unwrap()).unwrap();
    let (mut w, _, mut p) = scene();
    p.position = [96., 98.];
    let mut players = crate::avatar::Players::default();
    players.actors.insert(1, p);
    let mut c = Canvas::new(192, 384);
    let packet = crate::interaction::request(8, 6, [0., 0.], [3, 3]);
    for (row, id) in [596, 824, 226, 1276, 598, 5036].into_iter().enumerate() {
        let item = &db.records[id];
        let path = format!("game/{}", String::from_utf8_lossy(&item.texture));
        let t = crate::assets::load_texture(root.join("cache").join(&path))
            .or_else(|_| crate::assets::load_texture(root.join(&path)))
            .unwrap();
        w.tiles[27].foreground = id as u16;
        w.tiles[27].damage = Default::default();
        for col in 0..3 {
            let now = Duration::from_millis(col * 250);
            if col > 0 {
                if item.collision_type == 3 {
                    players.visual_time = now;
                    players.actors.get_mut(&1).unwrap().position[0] =
                        if col == 1 { 96. } else { 64. };
                    players.update_passages(&w, &db, now);
                } else {
                    crate::interaction::tile_damage(&mut w, &db, &packet[4..], now).unwrap();
                }
            }
            let mut f = crate::tile_visuals::timed_world_frame(&w, &db, 27, false, now);
            f[0] += u32::from(players.passage_open(27, id as u16));
            assert_eq!(f[0] != item.texture_x as u32, col == 1, "{id}");
            c.blit(
                &t,
                Rect {
                    x: f[0] as f32 * 32.,
                    y: f[1] as f32 * 32.,
                    w: 32.,
                    h: 32.,
                },
                Rect {
                    x: col as f32 * 64.,
                    y: row as f32 * 64.,
                    w: 64.,
                    h: 64.,
                },
                [255; 4],
                false,
            );
        }
    }
    c.write_png(std::path::Path::new("target/switches.png"))
        .unwrap();
}

#[test]
fn item_13014_blocks_only_during_a_respawn_timeout() {
    // Tile::IsCollidable 5.43 140ccc830: TILE_COLLISION_ADVENTURE item 0x32b6 follows
    // GameLogicComponent::HasDeathRespawnTimeout.
    let (mut world, _, _) = crate::avatar::tests::scene();
    world.tiles[0].foreground = 13014;
    assert!(!world.solid_for(0, 8, None).unwrap());
    world.respawn_timeout = true;
    assert!(world.solid_for(0, 8, None).unwrap());
}

#[test]
fn cloud_tiles_block_only_while_their_extra_says_so() {
    // Tile::IsCollidable 5.43 140cccbb1 (TILE_COLLISION_CLOUD): isCloudCollidable > 0.
    let (mut world, _, _) = crate::avatar::tests::scene();
    assert!(world.solid_for(0, 12, None).unwrap());
    let cloud = |collidable: i32| {
        let mut bytes = 1500i32.to_le_bytes().to_vec();
        bytes.extend(collidable.to_le_bytes());
        bytes.extend(500i32.to_le_bytes());
        Some(crate::world::TileExtra::Known { kind: 72, bytes })
    };
    world.tiles[0].extra = cloud(0);
    assert!(!world.solid_for(0, 12, None).unwrap());
    world.tiles[0].extra = cloud(1);
    assert!(world.solid_for(0, 12, None).unwrap());
}
