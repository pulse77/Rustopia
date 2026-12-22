// SPDX-License-Identifier: MIT
//! Regression tests for the blocks DrawTile handles on its own.
use super::*;

/// The 8x8 test world without tiles, one local player in it and a catalog up to the Vampire Bed.
fn scene() -> (World, ItemDatabase, Players) {
    let (mut world, mut db, mut player) = crate::avatar::tests::scene();
    let plain = db.records[0].clone();
    db.records.resize(VAMPIRE_BED as usize + 1, plain);
    for (id, item) in db.records.iter_mut().enumerate() {
        item.id = id as u32;
        item.audio_volume = 3000;
    }
    for tile in &mut world.tiles {
        (tile.foreground, tile.background, tile.flags, tile.extra) = (0, 0, 0, None);
    }
    player.local = true;
    player.net_id = 1;
    player.position = [70., 65.];
    let mut players = Players::default();
    players.local_id = Some(1);
    players.actors.insert(1, player);
    (world, db, players)
}

fn known(kind: u8, bytes: Vec<u8>) -> Option<TileExtra> {
    Some(TileExtra::Known { kind, bytes })
}

fn cell_of(e: &Extras, world: &World, db: &ItemDatabase, index: usize, ms: u32) -> [u32; 2] {
    let tile = &world.tiles[index];
    let mut frame = [7, 2];
    e.frame(index, tile, &db.records[tile.foreground as usize], ms, &mut frame);
    frame
}

#[test]
fn a_death_trap_wall_moves_after_its_switch() {
    let (mut world, db, players) = scene();
    world.tiles[9].foreground = 6154;
    let mut e = Extras::default();
    e.advance(0.1, 5000, &world, &players, &[]);
    assert_eq!(cell_of(&e, &world, &db, 9, 5000), [9, 2], "an idle wall is open");
    world.tiles[9].flags = ON;
    e.advance(0.1, 6000, &world, &players, &[]);
    assert_eq!(cell_of(&e, &world, &db, 9, 6000), [7, 2]);
    world.tiles[9].flags = 0;
    e.advance(0.1, 10_000, &world, &players, &[]);
    let looks = [10_200, 10_201, 13_200, 13_201].map(|ms| cell_of(&e, &world, &db, 9, ms)[0]);
    assert_eq!(looks, [9, 7, 7, 9]);
}

#[test]
fn deadly_blocks_answer_a_death() {
    let (mut world, mut db, players) = scene();
    (world.tiles[9].foreground, world.tiles[10].foreground) = (DEMON_CRYSTAL, NAVAL_MINE);
    let mut e = Extras::default();
    let booms = e.advance(0.1, 500, &world, &players, &[[1, 1], [2, 1], [-1, 0], [8, 0], [0, 900]]);
    assert_eq!(booms.len(), 1);
    assert_eq!((booms[0].0, booms[0].1, booms[0].2.value), (SHRAPNEL, [80., 48.], 6994.));
    assert_eq!(e.deaths.get(&9), Some(&500));
    db.records[DEMON_CRYSTAL as usize].texture_x = 3;
    db.records[DEMON_CRYSTAL as usize].texture_y = 5;
    assert_eq!([0, 199, 200, 400].map(|ms| cell_of(&e, &world, &db, 9, ms)), [[3, 5], [3, 5], [4, 5], [3, 5]]);
    world.tiles[9].foreground = 0;
    e.advance(0.1, 600, &world, &players, &[]);
    assert!(e.deaths.is_empty());
}

#[test]
fn the_vampire_bed_stands_open() {
    let (mut world, db, _) = scene();
    world.tiles[9].foreground = VAMPIRE_BED;
    assert_eq!(cell_of(&Extras::default(), &world, &db, 9, 0), [23, 30]);
    assert!(uncovers(VAMPIRE_BED) && !uncovers(2));
}

#[test]
fn a_projector_copies_everyone_over_it() {
    let (mut world, _, players) = scene();
    let centre = players.actors[&1].center_point();
    let index = (centre[1] / 32.) as usize * world.width as usize + (centre[0] / 32.) as usize;
    let mut e = Extras::default();
    e.advance(0.1, 1000, &world, &players, &[]);
    assert!(e.twins.is_empty());
    world.tiles[index].foreground = PROJECTOR;
    for (ms, count) in [(1000, 1), (1400, 1), (1401, 2)] {
        e.advance(0.01, ms, &world, &players, &[]);
        assert_eq!(e.twins.len(), count, "{ms}");
    }
    let from = players.actors[&1].position;
    assert!(e.twins.iter().all(|t| (t.at[0] - from[0]).abs() <= 32. && (-32. ..=0.).contains(&(t.at[1] - from[1]))));
    world.tiles[index].foreground = 0;
    e.advance(2., 3000, &world, &players, &[]);
    assert!(e.twins.is_empty());
}

#[test]
fn a_copy_shrinks_at_its_end() {
    let mut twin = Twin { net_id: 1, at: [0.; 2], life: 1., scale: 1. };
    assert!(twin.update(0.5) && twin.scale == 1.);
    assert!(twin.update(0.45) && twin.scale < 1.);
    assert!(!twin.update(0.1));
}

#[test]
fn counting_clouds_shuffle_and_show_a_card() {
    let (mut world, ..) = scene();
    let mut show = |state: u32, number: &str, ms| {
        let mut bytes = state.to_le_bytes().to_vec();
        bytes.extend((number.len() as u16).to_le_bytes());
        bytes.extend(number.as_bytes());
        world.tiles[9].extra = known(75, bytes);
        cards(&world.tiles[9], Duration::from_millis(ms), 8)
    };
    assert_eq!(show(0, "", 0), None);
    assert_eq!(show(1, "", 950), Some(vec![[1, 1]]));
    assert_eq!(show(1, "", 1000), Some(vec![[0, 0]]));
    assert_eq!(show(2, "53", 0), Some(vec![[5, 1], [2, 2]]));
    assert_eq!(show(2, "what", 0), Some(vec![[0, 0], [0, 2]]));
    world.tiles[9].extra = known(75, vec![2, 0, 0]);
    assert_eq!(cards(&world.tiles[9], Duration::ZERO, 8), None);
}

#[test]
fn the_hidden_block_needs_the_angelic_hand() {
    let (mut world, db, mut players) = scene();
    world.tiles[9].foreground = HIDDEN_BLOCK;
    let mut hidden = |hand| {
        players.actors.get_mut(&1).unwrap().clothing[5] = hand;
        let place = Place {
            tile: &world.tiles[9],
            item: &db.records[HIDDEN_BLOCK as usize],
            index: 9,
            cell: [1, 1],
            rect: Rect { x: 0., y: 0., w: 32., h: 32. },
            tint: [255; 4],
            flipped: false,
            shadow: false,
            now: Duration::ZERO,
        };
        let camera = Camera { origin: [0.; 2], zoom: 1. };
        Extras::default().draw_tile(&mut Canvas::new(8, 8), &HashMap::new(), &camera, &players, &place)
    };
    assert_eq!([0, ANGELIC_HAND].map(&mut hidden), [true, false]);
}

#[test]
fn the_portrait_follows_a_near_player() {
    let far = [16. + 176.1, 16.];
    assert_eq!(near([16.; 2], [far].into_iter()), None);
    assert_eq!(near([16.; 2], [far, [192., 16.]].into_iter()), Some([192., 16.]));
    assert_eq!(eye_offsets([16.; 2], [116., 16.]), [[0.5, -5.], [8.5, -5.]]);
    assert_eq!(eye_offsets([16.; 2], [16., 0.]), [[-2., -7.5], [6., -7.5]]);
    assert_eq!(eye_offsets([16.; 2], [16.; 2]), [[-2., -5.], [6., -5.]]);
}

/// Extra 31 of a worm called "Bo".
fn silk(flags: u8, age: u32, pose: u8, food: u32, water: u32, ill: u32) -> Option<TileExtra> {
    let mut b = vec![flags, 2, 0, b'B', b'o'];
    b.extend([age, 0, 0].iter().flat_map(|v| v.to_le_bytes()));
    b.push(pose);
    b.extend([food, water, 0x1122_33ff, ill].iter().flat_map(|v| v.to_le_bytes()));
    known(31, b)
}

#[test]
fn the_silkworm_lives_on_between_updates() {
    let (mut world, ..) = scene();
    let mut read = |extra, secs| {
        world.tiles[0].extra = extra;
        worm(&world.tiles[0], [0, 0], Duration::from_secs(secs)).unwrap()
    };
    let (w, body, ready) = read(silk(2, 100, 0, 50, 80, 0), 40);
    assert_eq!((w.age, w.food, w.water, w.sick, w.dead, ready), (140, 10, 40, false, false, true));
    assert_eq!(body, [0x33, 0x22, 0x11, 0xff]);
    assert!(w.left && !read(silk(0, 0, 0, 90, 90, 0), 15).0.left);
    assert!(read(silk(0, 100, 0, 50, 80, 0), 60).0.sick);
    assert!(read(silk(0, 100, 0, 0, 0, 0), 86_401).0.dead);
    assert!(read(silk(0, WORM_LIFE, 0, 9, 9, 0), 1).0.dead);
    let (w, _, ready) = read(silk(0x23, 100, 2, 50, 80, 0), 40);
    assert!(w.dead && w.left && w.age == 100 && w.pose == Pose::Dance && !ready);
    world.tiles[0].extra = known(31, vec![0, 9, 0]);
    assert!(worm(&world.tiles[0], [0, 0], Duration::ZERO).is_none());
}

#[test]
fn old_and_ill_worms_are_slow() {
    assert_eq!(worm_speed(0, false, false), 1.5);
    assert_eq!(worm_speed(0, false, true), 1.5);
    assert_eq!(worm_speed(WORM_LIFE, false, false), 0.25);
    assert_eq!(worm_speed(0, true, false), 0.375);
    assert_eq!(worm_speed(u32::MAX, false, false), 0.);
}

#[test]
fn guild_marks_follow_the_level_and_emblem() {
    assert_eq!([0, 5, 6, 10, 13].map(level_cells), [[4, 11], [4, 11], [5, 7], [5, 11], [6, 9]]);
    assert_eq!(emblem_items(242), [(242, 0.45)]);
    let two = emblem_items(18 << 16 | 242);
    assert_eq!([two[0].0, two[1].0], [18, 242]);
    assert!(two[1].1 < two[0].1);
}

#[test]
fn guild_words_end_the_extra() {
    let (mut world, mut db, _) = scene();
    world.tiles[9].foreground = 2;
    let mut bytes = vec![9, 9, 0];
    bytes.extend([5u32, 6, 7, 1].iter().flat_map(|v| v.to_le_bytes()));
    world.tiles[9].extra = known(65, bytes);
    assert_eq!(guild(&world.tiles[9], &db), None);
    let mut words = [0; 16];
    words[0] = 0x200;
    db.records[2].extension_v9 = Some(words);
    assert_eq!(guild(&world.tiles[9], &db), Some([5, 6, 7, 1]));
    world.tiles[9].extra = known(65, vec![1, 2]);
    assert_eq!(guild(&world.tiles[9], &db), None);
}

#[test]
fn only_two_hands_change_a_broken_tile() {
    let (scythe, none) = broken(10498);
    assert!(scythe.is_some_and(|(kind, add)| kind == SHRAPNEL && add.value == 1358.) && none.is_none());
    assert!(matches!(broken(7650), (None, Some("audio/thunderclap.wav"))));
    assert!(matches!(broken(2), (None, None)));
}

#[test]
fn only_sheets_of_placed_blocks_load() {
    let (mut world, ..) = scene();
    assert!(sheets(&world).is_empty());
    world.tiles[9].foreground = SILKWORM;
    world.tiles[10].foreground = COUNTING_CLOUD;
    assert_eq!(sheets(&world), [CARDS_SHEET, crate::pets::silkworm::SHEET]);
}
