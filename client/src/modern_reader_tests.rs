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
    assert!(Inventory::read_for_profile(&trailing, &items, ProtocolVersion::Modern562).is_err());
}
#[test]
fn modern_howler_has_no_payload_and_preserves_next_tile() {
    let mut tiles = vec![vec![0;8];348];
    tiles.push(vec![2,0,0,0,0,0,1,0,52]);
    tiles.push(vec![4,0,0,0,0,0,0,0]);
    let map = World::parse_for_profile(&modern_map(&tiles), &db(), ProtocolVersion::Modern562).unwrap();
    assert!(matches!(&map.tiles[348].extra, Some(TileExtra::Known { kind: 52, bytes }) if bytes.is_empty()));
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
    assert!(world.replace_tile_for_profile(0, &monitor, &items, Duration::ZERO,
        ProtocolVersion::Modern562).is_err());
    assert!(matches!(&world.tiles[0].extra,
        Some(TileExtra::HeartMonitor { owner: 77, name }) if name == b"ABC"));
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
    wrong_version[..2].copy_from_slice(&28u16.to_le_bytes());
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
    let unknown = modern_map(&[vec![0, 0, 0, 0, 0, 0, 1, 0, 66, 0]]);
    assert!(
        World::parse_for_profile(&unknown, &items, ProtocolVersion::Modern562)
            .unwrap_err()
            .contains("unsupported modern tile extra 66")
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
