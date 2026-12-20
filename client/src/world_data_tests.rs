// MIT licensed. World-data audit regressions (docs/research/5.43-audit/world-data.md).
use super::*;
use std::time::Duration;

fn db(count: u32) -> ItemDatabase {
    let mut bytes = 1u16.to_le_bytes().to_vec();
    bytes.extend_from_slice(&count.to_le_bytes());
    for id in 0..count {
        let mut record = [0; 65];
        record[..4].copy_from_slice(&id.to_le_bytes());
        record[34] = 200;
        bytes.extend_from_slice(&record);
    }
    ItemDatabase::parse_network(&bytes).unwrap()
}

/// A version-27 map with the given tiles and dropped objects (item, uid).
fn map(tiles: &[Vec<u8>], objects: &[(u16, u32)]) -> Vec<u8> {
    let mut bytes = 27u16.to_le_bytes().to_vec();
    bytes.extend(64u32.to_le_bytes());
    bytes.extend(4u16.to_le_bytes());
    bytes.extend(b"TEST");
    for value in [tiles.len() as u32, 1, tiles.len() as u32] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend([0xd4, 0, 0, 0, 0xbd]);
    for tile in tiles {
        bytes.extend(tile);
    }
    bytes.extend([0; 12]);
    bytes.extend((objects.len() as u32).to_le_bytes());
    bytes.extend((objects.len() as u32).to_le_bytes());
    for &(item, uid) in objects {
        bytes.extend(item.to_le_bytes());
        bytes.extend(16f32.to_le_bytes());
        bytes.extend(32f32.to_le_bytes());
        bytes.extend([3, 0]);
        bytes.extend(uid.to_le_bytes());
    }
    bytes.extend([0; 16]);
    bytes
}
fn tile(fg: u16, bg: u16, flags: u16, extra: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    for word in [fg, bg, 0, flags] {
        out.extend(word.to_le_bytes());
    }
    out.extend(extra);
    out
}
fn parse(bytes: &[u8], items: &ItemDatabase) -> World {
    World::parse_for_profile(bytes, items, ProtocolVersion::Modern562).unwrap()
}

#[test]
fn illegal_items_become_zero_and_two_and_are_logged() {
    let items = db(100);
    take_load_notes();
    let world = parse(&map(&[tile(150, 2, 0, &[]), tile(4, 300, 0, &[])], &[(5000, 1)]), &items);
    assert_eq!((world.tiles[0].foreground, world.tiles[0].background), (0, 2));
    assert_eq!((world.tiles[1].foreground, world.tiles[1].background), (4, 0));
    assert_eq!(world.objects[0].item, 2);
    let notes = take_load_notes();
    assert_eq!(notes.len(), 3, "{notes:?}");
    assert!(notes[0].contains("tile 0") && notes[0].contains("foreground item 150"));
    assert!(notes[1].contains("tile 1") && notes[1].contains("background item 300"));
    assert!(notes[2].contains("uid 1") && notes[2].contains("item 5000"));
    assert!(take_load_notes().is_empty());

    // Many repairs are summarised instead of logged one by one.
    let tiles: Vec<_> = (0..20).map(|_| tile(999, 0, 0, &[])).collect();
    parse(&map(&tiles, &[]), &items);
    let notes = take_load_notes();
    assert_eq!(notes.len(), LOAD_NOTE_EXAMPLES + 1);
    assert_eq!(notes.last().unwrap(), "... and 12 more replacements");
}

#[test]
fn kind_zero_extra_is_no_extra_and_keeps_alignment() {
    let items = db(100);
    let world = parse(&map(&[tile(4, 0, 1, &[0]), tile(5, 0, 0, &[])], &[]), &items);
    assert!(world.tiles[0].extra.is_none());
    assert_eq!(world.tiles[0].flags & 1, 0);
    assert_eq!(world.tiles[1].foreground, 5);
    // Kinds past the native table stay explicit errors.
    let bad = map(&[tile(4, 0, 1, &[0x60])], &[]);
    assert!(World::parse_for_profile(&bad, &items, ProtocolVersion::Modern562).is_err());
}

#[test]
fn tile_set_rewrites_received_flags() {
    let mut items = db(100);
    items.records[5].action = 13;
    items.records[6].action = 2;
    items.records[7].action = 15;
    take_load_notes();
    let door = [&[1u8, 1, 0, b'A'][..], &[0]].concat();
    let world = parse(
        &map(
            &[
                // An empty foreground drops 0x4/0x40/0x80/0x200.
                tile(0, 2, 0x02c4 | 0x1000, &[]),
                // Doors (and locks) keep only 0x1fff.
                tile(5, 0, 0xe001, &door),
                // A sign-type item owns an extra even though the flag is clear.
                tile(6, 0, 0, &[2, 0, 0, 7, 0, 0, 0]),
                // Bedrock without the data-bedrock IDs does not.
                tile(7, 0, 0, &[]),
            ],
            &[],
        ),
        &items,
    );
    assert_eq!(world.tiles[0].flags, 0x1000);
    assert_eq!(world.tiles[1].flags, 1);
    assert!(matches!(&world.tiles[2].extra, Some(TileExtra::Sign { owner: 7, .. })));
    assert_eq!(world.tiles[2].flags, 1);
    assert!(world.tiles[3].extra.is_none());
    let notes = take_load_notes();
    assert_eq!(notes.len(), 1);
    assert!(notes[0].contains("tile 2"));
    assert!(creates_extra(15, 6546) && !creates_extra(15, 8) && creates_extra(117, 1));
    assert_eq!(world.fires_lit(), 1);
}

#[test]
fn darkness_and_containment_nodes() {
    let mut items = db(6100);
    items.records[9].visual_effect = 33;
    items.records[10].visual_effect = 41;
    let mut world = parse(&map(&[tile(9, 0, 0, &[]), tile(0, 10, 0, &[]), tile(4, 0, 0, &[])], &[]), &items);
    assert!(world.tiles[0].darkened(&items) && world.tiles[1].darkened(&items));
    assert!(!world.tiles[2].darkened(&items));
    let node = tile(6084, 0, 0x41, &[67, 9, 0, 0, 0, 0, 0, 0, 0]);
    world = parse(&map(&[node], &[]), &items);
    assert_eq!(world.tiles[0].flags, 1);
    assert!(matches!(&world.tiles[0].extra, Some(TileExtra::Known { kind: 67, bytes }) if bytes[..4] == [0; 4]));
}

fn guild_lock(flags: u8, guild: u32) -> TileExtra {
    TileExtra::Lock(LockData {
        modern_tail: Some([0; 8]),
        flags,
        owner: 1,
        access: vec![3],
        guild: Some(GuildData { flags, fields: [guild, 0, 0, 0] }),
    })
}

#[test]
fn guild_branch_of_has_key_to_lock() {
    let viewer = |guild_id, guild_role| AccessViewer { user_id: Some(9), guild_id, guild_role, friend_of_owner: false };
    // Bit 0x40 clear: elders and co-leaders when bit 0x80 is set.
    let lock = guild_lock(0x80, 77);
    assert!(lock.permits_viewer(&viewer(77, GUILD_ROLE_ELDER), 0));
    assert!(lock.permits_viewer(&viewer(77, GUILD_ROLE_CO_LEADER), 0));
    assert!(!lock.permits_viewer(&viewer(77, 0), 0));
    assert!(!lock.permits_viewer(&viewer(78, GUILD_ROLE_ELDER), 0));
    assert!(!guild_lock(0, 77).permits_viewer(&viewer(77, GUILD_ROLE_CO_LEADER), 0));
    // Bit 0x40 set: everyone with 0x80, otherwise co-leaders only.
    assert!(guild_lock(0xc0, 77).permits_viewer(&viewer(77, 0), 0));
    assert!(guild_lock(0x40, 77).permits_viewer(&viewer(77, GUILD_ROLE_CO_LEADER), 0));
    assert!(!guild_lock(0x40, 77).permits_viewer(&viewer(77, 3), 0));
    // No guild, owner and access list as before.
    assert!(!guild_lock(0xc0, 0).permits_viewer(&viewer(0, 0), 0));
    assert!(lock.permits_user(Some(1), 0) && lock.permits_user(Some(3), 0));
    assert!(!lock.permits_user(Some(9), 0));
    assert!(lock.permits_user(None, 0x80));
}

#[test]
fn friends_entrance_admission() {
    let entrance = |other: u32| TileExtra::Known { kind: 81, bytes: [5u32.to_le_bytes(), other.to_le_bytes()].concat() };
    let mut viewer = AccessViewer::user(Some(4));
    assert!(!entrance(1).friends_entrance_admits(&viewer, 0, 7));
    assert!(entrance(1).friends_entrance_admits(&viewer, 0, 4));
    assert!(!entrance(0).friends_entrance_admits(&viewer, 0, 4));
    assert!(entrance(0).friends_entrance_admits(&viewer, 0x80, 7));
    viewer.friend_of_owner = true;
    assert!(entrance(1).friends_entrance_admits(&viewer, 0, 7));
    assert!(!entrance(1).friends_entrance_admits(&viewer, 0, -1));

    // Collision type 13 uses it, with the world lock's owner.
    let mut items = db(100);
    items.records[20].action = 3;
    let lock = [&[3u8, 0][..], &7u32.to_le_bytes(), &0u32.to_le_bytes(), &[0; 8]].concat();
    let mut world = parse(&map(&[tile(4, 0, 1, &[81, 5, 0, 0, 0, 1, 0, 0, 0])], &[]), &items);
    world.tiles.push(Tile { extra: Some(TileExtra::Lock(LockData { modern_tail: None, flags: 0, owner: 7, access: vec![], guild: None })), ..world.tiles[0].clone() });
    world.world_lock = Some(1);
    assert_eq!(world.world_owner_id(), 7);
    assert!(world.solid_for(0, 13, Some(4)).unwrap());
    assert!(!world.solid_for(0, 13, Some(7)).unwrap());
    let _ = lock;
}

fn known(kind: u8, bytes: Vec<u8>) -> TileExtra {
    TileExtra::Known { kind, bytes }
}
fn word(extra: &TileExtra, at: usize) -> u32 {
    let TileExtra::Known { bytes, .. } = extra else { panic!() };
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
}

#[test]
fn finalize_growth_counts_up_down_and_skips() {
    let mut up = known(39, 10u32.to_le_bytes().to_vec());
    up.finalize_growth(1, 0, 5);
    assert_eq!(up.known_growth(1), Some(15));
    let mut down = known(27, 10u32.to_le_bytes().to_vec());
    down.finalize_growth(1, 0, 25);
    assert_eq!(down.known_growth(1), Some(0));
    let mut name = vec![2, 0, b'h', b'i'];
    name.extend(100u32.to_le_bytes());
    name.push(3);
    let mut named = known(21, name);
    named.finalize_growth(1, 0, 1);
    assert_eq!(named.known_growth(1), Some(101));
    // Skipped kinds (e.g. 15 egg count) stay untouched.
    let mut egg = known(15, 4u32.to_le_bytes().to_vec());
    egg.finalize_growth(1, 0, 99);
    assert_eq!(word(&egg, 0), 4);
}

#[test]
fn kind_55_pays_its_list_and_resets_growth() {
    let mut body = Vec::new();
    for w in [3u32, 4, 11, 100, 12, 200, 5] {
        body.extend(w.to_le_bytes());
    }
    body.extend([0; 8]);
    let mut extra = known(55, body);
    extra.finalize_growth(1, 0, 5);
    // growth 5 + 5 = 10; odd entries += otherData (3) * 10.
    assert_eq!((word(&extra, 12), word(&extra, 20)), (130, 230));
    assert_eq!((word(&extra, 8), word(&extra, 16)), (11, 12));
    assert_eq!(extra.known_growth(1), Some(0));
}

#[test]
fn fishgotchi_eats_starves_and_dies() {
    let mut body = vec![0; 35];
    body[14..18].copy_from_slice(&10u32.to_le_bytes());
    body[26..30].copy_from_slice(&2u32.to_le_bytes());
    body[30..34].copy_from_slice(&6u32.to_le_bytes());
    let mut fish = known(61, body);
    fish.finalize_growth(1, 109, 3);
    assert_eq!(word(&fish, 14), 4);
    fish.finalize_growth(1, 109, 6);
    // need 12, food 4: starving += 8 / 2.
    assert_eq!((word(&fish, 14), word(&fish, 18)), (0, 4));
    fish.finalize_growth(1, 109, 3);
    assert_eq!(word(&fish, 18), 7);
    let TileExtra::Known { bytes, .. } = &fish else { panic!() };
    assert_eq!(bytes[5], 1);
    let before = fish.clone();
    fish.finalize_growth(1, 109, 100);
    assert_eq!(format!("{fish:?}"), format!("{before:?}"));
}

fn tamagotchi(growth: u32, other: u32, owner: u32, food: u32, water: u32, sick: u32) -> TileExtra {
    let mut b = vec![0, 1, 0, b'T'];
    for w in [growth, other, owner] {
        b.extend(w.to_le_bytes());
    }
    b.push(2);
    for w in [food, water, 0, sick] {
        b.extend(w.to_le_bytes());
    }
    known(31, b)
}

#[test]
fn tamagotchi_needs_food_and_water() {
    // Fed and watered: only ages; owner counts down; fruit kept.
    let mut t = tamagotchi(0, 0, 100, 50, 50, 0);
    t.finalize_growth(1, 72, 10);
    assert_eq!((word(&t, 4), word(&t, 12), word(&t, 17), word(&t, 21)), (10, 90, 40, 40));
    // Water runs out first: sick time is the larger deficit, otherData gets the rest.
    let mut t = tamagotchi(0, 0, 5, 8, 3, 0);
    t.finalize_growth(1, 72, 10);
    assert_eq!(word(&t, 29), 7);
    assert_eq!(word(&t, 8), 3);
    let TileExtra::Known { bytes, .. } = &t else { panic!() };
    assert_eq!((bytes[16], word(&t, 12)), (0, 0));
    // Healthy and a day old: otherData collects the time past one day, capped at a day.
    let mut t = tamagotchi(86_390, 0, 1000, 1000, 1000, 0);
    t.finalize_growth(1, 72, 20);
    assert_eq!(word(&t, 8), 10);
    // Long sick: dead flag set.
    let mut t = tamagotchi(0, 0, 0, 0, 0, 86_400);
    t.finalize_growth(1, 72, 1);
    let TileExtra::Known { bytes, .. } = &t else { panic!() };
    assert_eq!(bytes[0] & 1, 1);
}

#[test]
fn bloom_progress_special_cases() {
    let mut items = db(10700);
    items.records[3200].audio_volume = 100;
    items.records[3200].grow_time = 1;
    items.records[10656].grow_time = 600;
    items.records[50].grow_time = 40;
    let now = Duration::from_secs(10);
    let mut t = Tile {
        foreground: 3200,
        background: 0,
        parent: 0,
        flags: 1,
        extra: Some(known(39, 20u32.to_le_bytes().to_vec())),
        component: None,
        received_at: now,
        damage: Default::default(),
        effect_timer: Duration::ZERO,
        popped_until: Duration::ZERO,
    };
    assert!((t.fruit_bloom_progress(&items, now + Duration::from_secs(5)) - 0.25).abs() < 1e-6);
    t.foreground = 10656;
    t.extra = Some(known(9, [100u32.to_le_bytes(), 5u32.to_le_bytes()].concat()));
    assert!((t.fruit_bloom_progress(&items, now) - 0.5).abs() < 1e-6);
    t.foreground = 50;
    t.extra = Some(TileExtra::Tree(TreeGrowth::new(30, 0, now)));
    assert!((t.fruit_bloom_progress(&items, now + Duration::from_secs(30)) - 1.).abs() < 1e-6);
    t.extra = None;
    assert_eq!(t.fruit_bloom_progress(&items, now), 0.);
}

#[test]
fn kind_37_reads_name_count_growth_then_list() {
    let mut items = db(100);
    items.records[4].action = 0;
    let mut body = vec![37, 1, 0, b'x'];
    body.extend(2u32.to_le_bytes());
    body.extend(55u32.to_le_bytes());
    body.extend([1, 0, 0, 0, 2, 0, 0, 0]);
    let world = parse(&map(&[tile(4, 0, 1, &body), tile(5, 0, 0, &[])], &[]), &items);
    assert_eq!(world.tiles[0].extra.as_ref().unwrap().known_growth(4), Some(55));
    assert_eq!(world.tiles[1].foreground, 5);
}
