// MIT licensed. Capture provenance: test-fixtures/modern559/README.md.
use super::*;
use crate::inventory::Inventory;
use std::time::Duration;

fn hex(text: &str) -> Vec<u8> {
    let text = text.trim();
    (0..text.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&text[at..at + 2], 16).unwrap())
        .collect()
}
fn db() -> ItemDatabase {
    let mut bytes = 1u16.to_le_bytes().to_vec();
    bytes.extend_from_slice(&10000u32.to_le_bytes());
    for id in 0..10000u32 {
        let mut record = [0; 65];
        record[..4].copy_from_slice(&id.to_le_bytes());
        record[34] = 200;
        bytes.extend_from_slice(&record);
    }
    ItemDatabase::parse_network(&bytes).unwrap()
}
fn modern_map(tiles: &[Vec<u8>]) -> Vec<u8> {
    let mut bytes = 27u16.to_le_bytes().to_vec();
    bytes.extend_from_slice(&64u32.to_le_bytes());
    bytes.extend_from_slice(&4u16.to_le_bytes());
    bytes.extend_from_slice(b"TEST");
    for value in [tiles.len() as u32, 1, tiles.len() as u32] {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    bytes.extend_from_slice(&[0xd4, 0, 0, 0, 0xbd]);
    for tile in tiles {
        bytes.extend_from_slice(tile);
    }
    bytes.extend_from_slice(&hex(
        "9e95010000000000b19a0b00000000000000000004000000000000000000000000000000",
    ));
    bytes
}
#[test]
fn modern559_inventory_exact_capture_and_profile_boundary() {
    let bytes = hex(include_str!("../test-fixtures/modern559/inventory.hex"));
    let items = db();
    let inventory =
        Inventory::read_for_profile(&bytes, &items, ProtocolVersion::Modern562).unwrap();
    assert_eq!(inventory.capacity, 16);
    assert_eq!(inventory.stacks.len(), 15);
    assert_eq!(inventory.quantity(2), 133);
    assert_eq!(inventory.quantity(15), 4);
    assert_eq!(inventory.quantity(5028), 1);
    assert_eq!(inventory.stacks[&370].flags, 1);
    assert!(Inventory::read(&bytes, &items).is_err());
    for end in 0..bytes.len() {
        assert!(
            Inventory::read_for_profile(&bytes[..end], &items, ProtocolVersion::Modern562).is_err()
        );
    }
    let mut trailing = bytes.clone();
    trailing.push(0);
    // 5.63 140688050 never looks past the last record.
    assert_eq!(
        Inventory::read_for_profile(&trailing, &items, ProtocolVersion::Modern562).unwrap(),
        inventory
    );
}
#[test]
fn modern_howler_has_no_payload_and_preserves_next_tile() {
    let mut tiles = vec![vec![0; 8]; 348];
    tiles.push(vec![2, 0, 0, 0, 0, 0, 1, 0, 52]);
    tiles.push(vec![4, 0, 0, 0, 0, 0, 0, 0]);
    let map =
        World::parse_for_profile(&modern_map(&tiles), &db(), ProtocolVersion::Modern562).unwrap();
    assert!(
        matches!(&map.tiles[348].extra, Some(TileExtra::Known { kind: 52, bytes }) if bytes.is_empty())
    );
    assert_eq!(map.tiles[349].foreground, 4);
}
#[test]
fn heart_monitor_preserves_owner_and_checks_name_length() {
    let items = db();
    let mut monitor = hex("d8040000000041000b4d0000000300414243");
    let bytes = modern_map(&[monitor.clone(), hex("0200000000000000")]);
    let mut world = World::parse_for_profile(&bytes, &items, ProtocolVersion::Modern562).unwrap();
    assert!(matches!(&world.tiles[0].extra,
        Some(TileExtra::HeartMonitor { owner: 77, name }) if name == b"ABC"));
    assert_eq!(world.tiles[1].foreground, 2);
    monitor.pop();
    assert!(
        world
            .replace_tile_for_profile(
                0,
                &monitor,
                &items,
                Duration::ZERO,
                ProtocolVersion::Modern562
            )
            .is_err()
    );
    assert!(matches!(&world.tiles[0].extra,
        Some(TileExtra::HeartMonitor { owner: 77, name }) if name == b"ABC"));
}
#[test]
fn world_version_28_reads_the_v27_layout_and_six_trailing_bytes() {
    let items = db();
    let sign = hex(include_str!("../test-fixtures/modern559/sign-tile.hex"));
    let mut bytes = modern_map(&[sign]);
    bytes[..2].copy_from_slice(&28u16.to_le_bytes());
    // v27 layout must not accept a v28 map without its tail, and vice versa.
    assert!(World::parse_for_profile(&bytes, &items, ProtocolVersion::Modern562).is_err());
    bytes.extend_from_slice(&[0, 0, 0xb0, 0x0e, 0, 0]);
    let world = World::parse_for_profile(&bytes, &items, ProtocolVersion::Modern562).unwrap();
    assert_eq!(world.version, 28);
    assert_eq!(world.serialization.as_ref().unwrap().v28_tail, Some([0, 0, 0xb0, 0x0e, 0, 0]));
    bytes[..2].copy_from_slice(&27u16.to_le_bytes());
    assert!(World::parse_for_profile(&bytes, &items, ProtocolVersion::Modern562).is_err());
    bytes[..2].copy_from_slice(&29u16.to_le_bytes());
    assert!(World::parse_for_profile(&bytes, &items, ProtocolVersion::Modern562).is_err());
}

#[test]
fn modern559_tiles_align_and_public_lock_updates_atomically() {
    let items = db();
    let lock = hex(include_str!(
        "../test-fixtures/modern559/private-lock-tile.hex"
    ));
    let sign = hex(include_str!("../test-fixtures/modern559/sign-tile.hex"));
    let tree = hex(include_str!("../test-fixtures/modern559/splice-tile.hex"));
    let extra42 = hex(include_str!("../test-fixtures/modern559/extra42-tile.hex"));
    let bytes = modern_map(&[lock.clone(), sign, tree, extra42]);
    let mut world = World::parse_for_profile(&bytes, &items, ProtocolVersion::Modern562).unwrap();
    assert_eq!(world.tiles.len(), 4);
    assert_eq!(world.world_lock, Some(0));
    assert_eq!(world.tiles[0].foreground, 9640);
    assert!(!world.object_counter_verified());
    assert_eq!(
        world.serialization.as_ref().unwrap().pre_tiles,
        [0xd4, 0, 0, 0, 0xbd]
    );
    assert_eq!(world.serialization.as_ref().unwrap().suffix.len(), 36);
    assert!(
        matches!(&world.tiles[1].extra, Some(TileExtra::Sign {label,..}) if label == b"hello world this is a sign!!!")
    );
    assert!(
        matches!(&world.tiles[2].extra, Some(TileExtra::Tree(tree)) if tree.elapsed == 0 && tree.fruit_count == 4)
    );
    assert!(
        matches!(&world.tiles[3].extra, Some(TileExtra::Known {kind:42,bytes}) if bytes.len() == 21)
    );
    assert!(!world.can_edit(1, None).unwrap());
    let public = hex(include_str!(
        "../test-fixtures/modern559/public-lock-tile.hex"
    ));
    world
        .replace_tile_for_profile(
            0,
            &public,
            &items,
            Duration::ZERO,
            ProtocolVersion::Modern562,
        )
        .unwrap();
    assert!(world.can_edit(1, None).unwrap());
    assert!(
        matches!(&world.tiles[0].extra, Some(TileExtra::Lock(data)) if data.modern_tail == Some([1,0,0,0,0,0,0,0]))
    );
    for end in 0..public.len() {
        assert!(
            world
                .replace_tile_for_profile(
                    0,
                    &public[..end],
                    &items,
                    Duration::ZERO,
                    ProtocolVersion::Modern562
                )
                .is_err()
        );
        assert!(world.can_edit(1, None).unwrap());
    }
    world
        .replace_tile_for_profile(0, &lock, &items, Duration::ZERO, ProtocolVersion::Modern562)
        .unwrap();
    assert!(!world.can_edit(1, None).unwrap());
    assert!(World::parse(&bytes, &items).is_err());
}
#[test]
fn modern559_unrecovered_layouts_are_explicit_errors() {
    let items = db();
    let bytes = modern_map(&[vec![0; 8]]);
    let mut wrong_version = bytes.clone();
    wrong_version[..2].copy_from_slice(&29u16.to_le_bytes());
    assert!(
        World::parse_for_profile(&wrong_version, &items, ProtocolVersion::Modern562)
            .unwrap_err()
            .contains("unsupported world version")
    );
    let mut objects = bytes.clone();
    let at = objects.len() - 36 + 12;
    objects[at] = 1;
    assert!(World::parse_for_profile(&objects, &items, ProtocolVersion::Modern562).is_err());
    objects[at + 4] = 1;
    let record = [223, 0, 0, 192, 243, 68, 0, 192, 48, 68, 1, 0, 1, 0, 0, 0];
    objects.splice(at + 8..at + 8, record);
    let populated = World::parse_for_profile(&objects, &items, ProtocolVersion::Modern562).unwrap();
    assert_eq!(populated.last_object_uid, 1);
    assert_eq!(populated.objects[0].item, 223);
    objects[at + 4] = 0;
    assert!(World::parse_for_profile(&objects, &items, ProtocolVersion::Modern562).is_err());
    let mut tail = bytes.clone();
    tail.push(0);
    assert!(World::parse_for_profile(&tail, &items, ProtocolVersion::Modern562).is_err());
    assert!(
        World::parse_for_profile(
            &bytes[..bytes.len() - 1],
            &items,
            ProtocolVersion::Modern562
        )
        .is_err()
    );
    let unknown = modern_map(&[vec![0, 0, 0, 0, 0, 0, 1, 0, 255, 0]]);
    assert!(
        World::parse_for_profile(&unknown, &items, ProtocolVersion::Modern562)
            .unwrap_err()
            .contains("unsupported modern tile extra 255")
    );
}
#[test]
#[ignore = "requires supplied private capture and main modern catalog; run explicitly for local validation"]
fn modern559_full_original_maps_and_catalog() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let items = ItemDatabase::parse_network(
        &std::fs::read(root.join("GrowtopiaServer/GrowtopiaGame/items.dat")).unwrap(),
    )
    .unwrap();
    assert_eq!(items.version, 26);
    let local = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap());
    let capture =
        std::fs::read(local.join(
            "GrowtopiaRewrite/analysis/5.59-packets/20261014T225447848Z-pid24316/packets.bin",
        ))
        .unwrap();
    for (offset, length, door) in [(27356usize, 48148usize, 2345usize), (200748, 48106, 2366)] {
        let world = World::parse_for_profile(
            &capture[offset + 60..offset + 60 + length],
            &items,
            ProtocolVersion::Modern562,
        )
        .unwrap();
        assert_eq!(
            (world.width, world.height, world.tiles.len()),
            (100, 60, 6000)
        );
        assert_eq!(world.tiles[door].foreground, 6);
        assert!(matches!(
            world.tiles[5901].extra,
            Some(TileExtra::Known { kind: 42, .. })
        ));
        assert!(!world.object_counter_verified());
        if offset == 27356 {
            assert_eq!(world.world_lock, Some(2245));
            assert_eq!(world.tiles[2258].foreground, 20);
            assert!(
                matches!(&world.tiles[2548].extra, Some(TileExtra::Tree(tree)) if tree.elapsed == 231 && tree.fruit_count == 1)
            );
        }
    }
}

// Independently specified lengths. Exercise the map and replacement paths
// with a non-empty object table after a sentinel tile.
#[test]
fn modern_extra_boundaries_and_replacements() {
    let mut items = db();
    items.records.resize(10657, items.records[2].clone());
    // 5.63 TileExtra::Init creates the sub-records kinds 62, 14 and 48 read only for
    // actions 111, 49 and 88; item 2 has none of them.
    items.records[11].action = 111;
    items.records[12].action = 49;
    items.records[13].action = 88;
    items.records[14].action = 72;
    items.records[15].action = 109;
    let mut cases = vec![];
    for (kinds, size) in [
        (&[5, 17, 22, 29, 33, 34, 45, 46, 51, 52, 58, 59, 61, 62, 65, 74, 76, 82][..], 0),
        (&[8, 16, 66], 1),
        (&[20, 54, 64], 2),
        (&[9, 15, 23, 27, 32, 38, 39, 40, 41, 50, 57, 73, 78, 79], 4),
        (&[10, 18, 25, 26, 30, 60], 5),
        (&[6, 7, 12, 13], 7),
        (&[28, 35, 56, 75], 6),
        (&[21, 47], 7),
        (&[24, 53, 67, 77, 80, 81], 8),
        (&[44, 49], 9),
        (&[37], 10),
        (&[63, 68, 72], 12),
        (&[36], 14),
        (&[43, 69, 70], 16),
        (&[19], 18),
        (&[55], 20),
        (&[42], 21),
        (&[71], 24),
        (&[14], 25),
        (&[48], 28),
        (&[31], 16),
    ] {
        for &kind in kinds {
            cases.push((2u16, kind, vec![0; size]));
        }
    }
    assert_eq!(cases.len(), 77);
    let mut portrait = vec![0; 28];
    portrait[20..22].copy_from_slice(&12958u16.to_le_bytes());
    portrait.extend([2, 0, 0xff, 0]);
    let mut plain_portrait = portrait[..28].to_vec();
    plain_portrait[20..22].copy_from_slice(&12958u16.to_le_bytes());
    cases.extend([
        (13, 48, portrait),
        // Without the action-88 look record the hat-12958 text is not read.
        (2, 48, plain_portrait),
        (11, 62, vec![0; 14]),
        (14, 31, vec![0; 32]),
        (15, 61, vec![0; 35]),
        (3394, 33, hex("02005553")),
        (10656, 9, vec![5; 8]),
        (2, 75, hex("02000000010037")),
        // Winterfest Calendar - 2017 reads a second provider word.
        (5318, 9, vec![5; 8]),
        // Mailbox: three strings and a flag byte.
        (2, 6, hex("01004102004243000001")),
        (2, 64, hex("0300414243")),
        // Robot: one command with a non-empty string, then two words.
        (2, 63, hex(concat!("01000000", "12000000", "00", "00000000", "00000000", "02004142", "00000000", "01000000"))),
        // Mannequin holding Will of the Wild adds two state words (action 49 only).
        (2, 14, {
            let mut m = hex("0000");
            m.extend([0; 5]);
            m.extend(5712u16.to_le_bytes());
            m.extend([0; 16]);
            m
        }),
        (12, 14, {
            let mut m = hex("0000");
            m.extend([0; 5]);
            m.extend(5712u16.to_le_bytes());
            m.extend([0; 16]);
            m.extend([7; 8]);
            m
        }),
        (2, 25, hex("01020000000200000004000000")),
        (2, 47, hex("03004142430200000004")),
        // 5.63 Friends Entrance: two u32 fields, no list (1406b3329).
        (2, 81, hex("0100000007000000")),
        (2, 24, hex("02000000fdffffff")),
        (2, 43, hex("02000000040000000600000008000000")),
    ]);
    let profile = ProtocolVersion::Modern562;
    for (fg, kind, body) in cases {
        let mut wire = fg.to_le_bytes().to_vec();
        wire.extend([0, 0, 0, 0, 1, 0, kind]);
        wire.extend(&body);
        let mut map = modern_map(&[wire.clone(), hex("0400000000000000")]);
        let at = map.len() - 24;
        map[at] = 1;
        map[at + 4] = 1;
        map.splice(at + 8..at + 8, hex("02000000000000000000010001000000"));
        let mut w = World::parse_for_profile(&map, &items, profile)
            .unwrap_or_else(|e| panic!("{kind}: {e}"));
        assert_eq!(w.tiles[1].foreground, 4);
        assert_eq!(w.objects[0].uid, 1);
        w.replace_tile_for_profile(1, &wire, &items, Duration::ZERO, profile)
            .unwrap();
        for end in 0..wire.len() {
            assert!(
                w.replace_tile_for_profile(1, &wire[..end], &items, Duration::ZERO, profile)
                    .is_err(),
                "{kind} {end}"
            );
        }
        for tile in &w.tiles {
            if let Some(TileExtra::Provider(clock)) = &tile.extra {
                assert_eq!(kind, 9);
                assert_eq!(clock.elapsed.to_le_bytes().as_slice(), body.as_slice());
                continue;
            }
            let Some(extra @ TileExtra::Known { kind: k, bytes }) = &tile.extra else {
                panic!()
            };
            assert_eq!((*k, bytes), (kind, &body));
            if kind == 24 && body[0] == 2 {
                assert_eq!(extra.vending_price(), Some(-3));
            }
            if kind == 43 && body[0] == 2 {
                assert_eq!(extra.displayed_items(), [2, 4, 6, 8]);
            }
        }
    }
    let mut w = World::parse_for_profile(&modern_map(&[vec![0; 8]]), &items, profile).unwrap();
    // 5.63 accepts odd kind-25 counts; a count of 2 with one word is truncated.
    let mut odd = hex("0200000000000100");
    odd.extend(hex("19000100000000000000"));
    assert!(w.clone().replace_tile_for_profile(0, &odd, &items, Duration::ZERO, profile).is_ok());
    for bad in ["20ffffffff", "19000200000000000000", "3fffffffff", "420100"] {
        let mut wire = hex("0200000000000100");
        wire.extend(hex(bad));
        assert!(
            w.replace_tile_for_profile(0, &wire, &items, Duration::ZERO, profile)
                .is_err()
        );
        assert_eq!(w.tiles[0].foreground, 0);
    }
}

#[test]
#[ignore = "requires supplied offline catalog"]
fn report_item_routes() {
    let path = "../GrowtopiaServer/GrowtopiaGame/items.dat";
    let offline = audit_catalog(path, "item-coverage");
    if let Some(path) = std::env::var_os("GT_AUDIT_CATALOG") {
        let current = audit_catalog(path.to_str().unwrap(), "current-coverage");
        let mut diff = String::from(
            "id,offline_action,current_action,collision_changed,flags_changed,texture_type_changed\n",
        );
        let mut changed = 0;
        for (a, b) in offline.records.iter().zip(&current.records) {
            assert_eq!(a.id, b.id);
            if a.action != b.action {
                changed += 1;
            }
            if (a.action, a.collision_type, a.flags, a.texture_type)
                != (b.action, b.collision_type, b.flags, b.texture_type)
            {
                diff.push_str(&format!(
                    "{},{},{},{},{},{}\n",
                    a.id,
                    a.action,
                    b.action,
                    a.collision_type != b.collision_type,
                    a.flags != b.flags,
                    a.texture_type != b.texture_type
                ));
            }
        }
        println!(
            "{changed} changed actions across {} shared IDs",
            offline.records.len().min(current.records.len())
        );
        std::fs::write("target/item-differences.csv", diff).unwrap();
    }
}

fn audit_catalog(path: &str, output: &str) -> ItemDatabase {
    use crate::interaction::placeable;
    use std::collections::BTreeMap;
    let data = std::fs::read(path).unwrap();
    let items = ItemDatabase::parse_offline(&data).unwrap();
    let mut groups = BTreeMap::new();
    let mut routes = BTreeMap::new();
    let mut actions = std::collections::BTreeSet::new();
    for i in &items.records {
        let a = i.action;
        actions.insert(a);
        let route = match a {
            0 | 1 if matches!(i.id, 18 | 32) => "tool",
            0 | 1 => "other_or_reserved",
            23 => "modern_background",
            8 => "consumable",
            20 => "wearable",
            19 => "seed",
            _ if placeable(a, false) => "ordinary",
            _ if placeable(a, true) => "modern_special",
            _ => "unclassified",
        };
        *groups
            .entry((a, i.collision_type, i.flags, i.texture_type, route))
            .or_insert(0usize) += 1;
        *routes.entry(route).or_insert(0usize) += 1;
    }
    let mut csv = String::from("action,collision,flags,texture_type,request_route,records\n");
    for ((a, c, f, t, r), n) in groups {
        csv.push_str(&format!("{a},{c},{f},{t},{r},{n}\n"));
    }
    std::fs::create_dir_all("target").unwrap();
    std::fs::write(format!("target/{output}.csv"), csv).unwrap();
    println!(
        "{path} v{} hash {:08x} {} items {} actions {routes:?}",
        items.version,
        crate::items::hash(&data),
        items.records.len(),
        actions.len()
    );
    items
}

// Test-only inverse of the modern extra reader, exercised on captured maps too.
// The client sends an interaction request, never a synthesized tile.
/// Test writer for everything after a tile's flags: extra, guild trailer and component.
pub(super) fn encode_tile_tail(
    foreground: u16,
    extra: Option<&TileExtra>,
    component: Option<&[u8]>,
    items: &ItemDatabase,
) -> Vec<u8> {
    let mut out = encode_extra(extra);
    let guild = match extra {
        Some(TileExtra::Door { guild, .. } | TileExtra::Sign { guild, .. }) => guild.as_ref(),
        Some(TileExtra::Lock(lock)) => lock.guild.as_ref(),
        _ => None,
    };
    if let Some(guild) = guild.filter(|_| is_guild_item(items, foreground)) {
        if foreground != 5814 {
            out.push(guild.flags);
        }
        for field in guild.fields {
            out.extend(field.to_le_bytes());
        }
    }
    if let Some(component) = component {
        out.extend((component.len() as u32).to_le_bytes());
        out.extend(component);
    }
    out
}

fn encode_extra(extra: Option<&TileExtra>) -> Vec<u8> {
    fn text(out: &mut Vec<u8>, value: &[u8]) {
        out.extend(u16::try_from(value.len()).unwrap().to_le_bytes());
        out.extend(value);
    }
    let mut out = Vec::new();
    match extra {
        None => {}
        Some(TileExtra::Door { label, flags, .. }) => {
            out.push(1);
            text(&mut out, label);
            out.push(*flags);
        }
        Some(TileExtra::Sign { label, owner, .. }) => {
            out.push(2);
            text(&mut out, label);
            out.extend(owner.to_le_bytes());
        }
        Some(TileExtra::Lock(lock)) => {
            out.extend([3, lock.flags]);
            out.extend(lock.owner.to_le_bytes());
            out.extend((lock.access.len() as u32).to_le_bytes());
            for id in &lock.access {
                out.extend(id.to_le_bytes());
            }
            out.extend(lock.modern_tail.unwrap());
        }
        Some(TileExtra::Provider(clock)) => {
            out.push(9);
            out.extend(clock.elapsed.to_le_bytes());
        }
        Some(TileExtra::Tree(tree)) => {
            out.push(4);
            out.extend(tree.elapsed.to_le_bytes());
            out.push(tree.fruit_count);
        }
        Some(TileExtra::HeartMonitor { owner, name }) => {
            out.push(11);
            out.extend(owner.to_le_bytes());
            text(&mut out, name);
        }
        Some(TileExtra::Known { kind, bytes }) => {
            out.push(*kind);
            out.extend(bytes);
        }
    }
    out
}

#[test]
fn modern_placement_and_display_state() {
    use crate::interaction::placeable;
    for action in [3, 23, 34, 46, 49, 56, 61, 62, 83, 91, 103, 116, 134, 145] {
        assert!(placeable(action, true));
        assert!(!placeable(action, false));
    }
    for action in [0, 1, 4, 8, 13, 15, 20, 37, 44, 64, 112, 114, 255] {
        assert!(!placeable(action, true));
    }
    let mut body = hex("03004142430000000000");
    for id in 1u16..=9 {
        body.extend(id.to_le_bytes());
    }
    let stand = TileExtra::Known {
        kind: 14,
        bytes: body,
    };
    assert_eq!(stand.outfit(), Some([1, 2, 3, 4, 5, 6, 7, 8, 9]));
    assert_eq!(stand.item_label().as_deref(), Some("ABC"));
    let sucker = TileExtra::Known {
        kind: 62,
        bytes: hex("02000000e8030000000088130000"),
    };
    assert_eq!(sucker.item_label().as_deref(), Some("1000 / 5000"));
    assert_eq!(sucker.displayed_items()[0], 2);
}

#[test]
fn bucket_uses_normal_placement_and_water_is_a_tile_update() {
    let mut items = db();
    items.records[822].action = 8;
    let mut tiles = vec![vec![0; 8]; 9];
    tiles[4] = hex("a003020000000100093c000000");
    let mut map = modern_map(&tiles);
    map[12..16].copy_from_slice(&3u32.to_le_bytes());
    map[16..20].copy_from_slice(&3u32.to_le_bytes());
    let mut world = World::parse_for_profile(&map, &items, ProtocolVersion::Modern562).unwrap();
    let mut payload = [0u8; 52];
    payload[20..24].copy_from_slice(&822u32.to_le_bytes());
    payload[44] = 1;
    payload[48] = 1;
    // 5.63 140ed7280 has no special toggle for packet 3 with item 822.
    crate::interaction::tile_change_at(&mut world, &items, &payload, Duration::ZERO).unwrap();
    assert_eq!(world.tiles[4].foreground, 822);
    assert_eq!(world.tiles[4].flags & 0x400, 0);
    for expected in [0x401u16, 1] {
        let mut update = tiles[4].clone();
        update[6..8].copy_from_slice(&expected.to_le_bytes());
        world.replace_tile_for_profile(4, &update, &items, Duration::ZERO, ProtocolVersion::Modern562).unwrap();
        let tile = &world.tiles[4];
        assert_eq!((tile.foreground, tile.background, tile.flags), (928, 2, expected));
        assert!(matches!(&tile.extra, Some(TileExtra::Provider(clock)) if clock.elapsed == 60));
    }
    assert_eq!(crate::tile_visuals::water_frame(&world, 1, 1), 12);
    world.tiles[5].flags |= 0x400;
    assert_eq!(crate::tile_visuals::water_frame(&world, 1, 1), 29);
}

/// Parses every saved live map against the matching native catalog and reports
/// extra kinds, guild items and component items. Files can hold world and player
/// names; they stay under LocalAppData and are never committed.
#[test]
#[ignore = "requires saved live maps and the native items.dat; run explicitly"]
fn live_saved_maps_report() {
    let local = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap());
    let catalog = std::env::var_os("GT_LIVE_CATALOG")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| local.join("Growtopia/cache/items.dat"));
    let dir = std::env::var_os("GT_LIVE_MAPS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| local.join("GrowtopiaRewrite/logs/rejected-maps"));
    let items = ItemDatabase::parse_for_profile(&std::fs::read(catalog).unwrap(), ProtocolVersion::Modern562)
        .unwrap();
    let mut failures = 0;
    let mut paths: Vec<_> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).collect();
    paths.sort();
    for path in paths {
        let bytes = std::fs::read(&path).unwrap();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        match World::parse_for_profile(&bytes, &items, ProtocolVersion::Modern562) {
            Err(e) => {
                failures += 1;
                println!("{name}: FAIL {e}");
            }
            Ok(w) => {
                let mut kinds = std::collections::BTreeMap::<u8, usize>::new();
                let (mut guild, mut components) = (0, 0);
                for tile in &w.tiles {
                    if let Some(extra) = &tile.extra {
                        *kinds.entry(extra.kind()).or_default() += 1;
                    }
                    if tile.component.is_some() {
                        components += 1;
                    }
                    if is_guild_item(&items, tile.foreground) {
                        guild += 1;
                    }
                }
                println!(
                    "{name}: ok v{} {}x{} kinds={kinds:?} guild_items={guild} components={components}",
                    w.version, w.width, w.height
                );
            }
        }
    }
    assert_eq!(failures, 0);
}

/// 5.60 TileExtra_Serialize trailers and version 21+ components, each followed
/// by a sentinel tile so a wrong length shows up as a misread neighbour.
#[test]
fn modern_guild_starship_and_component_boundaries() {
    let mut items = db();
    items.records.resize(10657, items.records[2].clone());
    let mut guild = [0u32; 16];
    guild[0] = 0x200;
    for id in [5814, 5816] {
        items.records[id].extension_v9 = Some(guild);
    }
    let trailer = hex("0b000000020000000300000004000000");
    let tile = |fg: u16, flags: u16, tail: &[u8]| {
        let mut wire = fg.to_le_bytes().to_vec();
        wire.extend([0, 0, 0, 0]);
        wire.extend(flags.to_le_bytes());
        wire.extend(tail);
        wire
    };
    // Guild door: door body, flag byte, four words.
    let mut door = hex("010200455800");
    door.push(9);
    door.extend(&trailer);
    // Guild Lock: lock body, modern tail, four words without the flag byte.
    let mut lock = hex("030700000000000000000000000000000000");
    lock.extend(&trailer);
    // Data Starship Hull: bedrock body plus seven words.
    let mut hull = vec![42];
    hull.extend([0; 21]);
    hull.extend([1; 28]);
    // Root (no extra) and Battle Pet Cage (extra 36) with components.
    let root = hex("03000000a1f5ff");
    let mut cage = vec![36];
    cage.extend(hex("0000"));
    cage.extend([0; 12]);
    cage.extend(hex("02000000a0f4"));
    let cases = [
        (5816, 1, door),
        (5814, 1, lock),
        (6546, 1, hull),
        (8624, 0, root),
        (8630, 0, hex("00000000")),
        (3548, 1, cage),
    ];
    let profile = ProtocolVersion::Modern562;
    for (fg, flags, tail) in cases {
        let wire = tile(fg, flags, &tail);
        let map = modern_map(&[wire.clone(), hex("0400000000000000")]);
        let mut w = World::parse_for_profile(&map, &items, profile)
            .unwrap_or_else(|e| panic!("{fg}: {e}"));
        assert_eq!(w.tiles[1].foreground, 4, "{fg}");
        let t = &w.tiles[0];
        match fg {
            5816 => assert!(
                matches!(&t.extra, Some(TileExtra::Door { guild: Some(g), .. }) if g.flags == 9 && g.fields == [11, 2, 3, 4])
            ),
            5814 => assert!(
                matches!(&t.extra, Some(TileExtra::Lock(l)) if l.flags == 7 && l.guild.as_ref().is_some_and(|g| g.fields[0] == 11))
            ),
            6546 => assert!(matches!(&t.extra, Some(TileExtra::Known { kind: 42, bytes }) if bytes.len() == 49)),
            8624 => assert_eq!(t.component.as_deref(), Some(&hex("a1f5ff")[..])),
            8630 => assert_eq!(t.component.as_deref(), Some(&[][..])),
            _ => {
                assert!(matches!(&t.extra, Some(TileExtra::Known { kind: 36, .. })));
                assert_eq!(t.component.as_deref(), Some(&hex("a0f4")[..]));
            }
        }
        w.replace_tile_for_profile(0, &wire, &items, Duration::ZERO, profile).unwrap();
        for end in 0..wire.len() {
            assert!(w.replace_tile_for_profile(0, &wire[..end], &items, Duration::ZERO, profile).is_err());
        }
    }
    // A non-component foreground never reads a length.
    assert!(!has_component(8625) && has_component(8714) && !has_component(8720));
}

/// Type 6 tile lists and type 15 lock placement (5.60 handlers described in
/// references/gtps-guide; see docs/research/gtps-guide-crossref.md).
#[test]
fn tile_list_and_lock_placement() {
    let mut items = db();
    items.records[242].action = 3;
    let profile = ProtocolVersion::Modern562;
    let mut map = modern_map(&vec![vec![0; 8]; 9]);
    map[12..16].copy_from_slice(&3u32.to_le_bytes());
    map[16..20].copy_from_slice(&3u32.to_le_bytes());
    let mut w = World::parse_for_profile(&map, &items, profile).unwrap();
    let record = |fg: u16, bg: u16| {
        let mut b = fg.to_le_bytes().to_vec();
        b.extend(bg.to_le_bytes());
        b.extend([0, 0, 0, 0]);
        b
    };
    let mut list = Vec::new();
    for (x, y, fg) in [(1i32, 0i32, 2u16), (2, 2, 4)] {
        list.extend(x.to_le_bytes());
        list.extend(y.to_le_bytes());
        list.extend(record(fg, 14));
    }
    list.extend((-1i32).to_le_bytes());
    assert_eq!(w.replace_tiles_for_profile(&list, &items, Duration::ZERO, profile).unwrap(), vec![1, 8]);
    assert_eq!((w.tiles[1].foreground, w.tiles[8].foreground, w.tiles[8].background), (2, 4, 14));
    // Missing terminator, outside position, truncation and trailing bytes change nothing.
    let before: Vec<u16> = w.tiles.iter().map(|t| t.foreground).collect();
    let mut outside = 3i32.to_le_bytes().to_vec();
    outside.extend(0i32.to_le_bytes());
    outside.extend(record(6, 0));
    outside.extend((-1i32).to_le_bytes());
    let mut changed_then_bad = list[..16].to_vec();
    changed_then_bad[8] = 6;
    let mut trailing = list.clone();
    trailing.push(0);
    for bad in [&list[..list.len() - 4], &outside[..], &changed_then_bad[..], &trailing[..], &[][..]] {
        assert!(w.replace_tiles_for_profile(bad, &items, Duration::ZERO, profile).is_err());
        assert_eq!(w.tiles.iter().map(|t| t.foreground).collect::<Vec<_>>(), before);
    }

    // Lock at index 4 owned by user 77 covering 0, 1 and 3.
    w.apply_lock_for_profile(4, 242, 77, &[0, 1, 3], &items, profile).unwrap();
    let lock = &w.tiles[4];
    assert_eq!(lock.foreground, 242);
    assert!(matches!(&lock.extra, Some(TileExtra::Lock(l)) if l.owner == 77 && l.modern_tail == Some([0; 8])));
    for i in [0, 1, 3] {
        assert_eq!((w.tiles[i].parent, w.tiles[i].flags & 2), (4, 2));
    }
    assert!(!w.can_edit(1, Some(5)).unwrap());
    assert!(w.can_edit(1, Some(77)).unwrap());
    // Same owner: the area moves, the lock's access list is kept.
    if let Some(TileExtra::Lock(l)) = &mut w.tiles[4].extra {
        l.access.push(5);
    }
    w.apply_lock_for_profile(4, 242, 77, &[5], &items, profile).unwrap();
    assert!(matches!(&w.tiles[4].extra, Some(TileExtra::Lock(l)) if l.access == [5]));
    assert_eq!((w.tiles[0].parent, w.tiles[0].flags & 2), (0, 0));
    assert_eq!((w.tiles[5].parent, w.tiles[5].flags & 2), (4, 2));
    // A bad index rejects the packet before the old area is released.
    assert!(w.apply_lock_for_profile(4, 242, 77, &[2, 9], &items, profile).is_err());
    assert_eq!(w.tiles[5].parent, 4);
    // New owner replaces the lock extra through Tile::Set, which drops flags 0xe000.
    w.tiles[4].flags |= 0xe000;
    w.apply_lock_for_profile(4, 242, 88, &[], &items, profile).unwrap();
    assert_eq!(w.tiles[4].flags & 0xe001, 1);
    assert!(matches!(&w.tiles[4].extra, Some(TileExtra::Lock(l)) if l.owner == 88 && l.access.is_empty()));
    assert_eq!(w.tiles[5].parent, 0);
}
