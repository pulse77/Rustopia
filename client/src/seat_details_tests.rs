use super::*;
use crate::{avatar_animation::AnimationState, emotes::Emote};

/// The avatar stands at the centre of tile (1, 3) of a map 8 tiles wide.
fn scene(item: u16) -> (World, ItemDatabase, Player) {
    let (mut world, mut db, mut player) = crate::avatar::tests::scene();
    let plain = db.records[0].clone();
    db.records.resize(usize::from(HIDING_HORSE) + 1, plain);
    for (id, record) in db.records.iter_mut().enumerate() {
        record.id = id as u32;
    }
    let table = &mut db.records[usize::from(DINING_TABLE)];
    (table.texture_x, table.texture_type, table.flags) = (7, 3, 1);
    player.position = [38., 98.];
    player.velocity = [0.; 2];
    player.grounded = true;
    world.tiles[25].foreground = item;
    (world, db, player)
}

#[test]
fn the_far_end_of_a_table_turns_its_sitter() {
    let (mut world, db, _) = scene(DINING_TABLE);
    assert!(!turns_round(&world, &db, 25), "a table alone");
    world.tiles[26].foreground = DINING_TABLE;
    assert!(turns_round(&world, &db, 26));
    assert!(!turns_round(&world, &db, 25), "the near end");
    world.tiles[27].foreground = DINING_TABLE;
    assert!(!turns_round(&world, &db, 26), "the middle");
    // Mirrored tables count their neighbours the other way round.
    for index in 25..28 {
        world.tiles[index].flags = 0x20;
    }
    assert!(turns_round(&world, &db, 25) && !turns_round(&world, &db, 27));
    world.tiles[25].foreground = 2;
    assert!(!turns_round(&world, &db, 25) && !turns_round(&world, &db, usize::MAX));
}

#[test]
fn a_burrito_runs_only_under_a_rider() {
    let (mut world, db, mut player) = scene(BURRITO);
    world.tiles[25].flags = 0x20;
    crate::furniture::update(&mut player, &world, &db, 1.);
    ride(&player, &mut world);
    assert_eq!(world.tiles[25].flags, 0x20);
    crate::furniture::update(&mut player, &world, &db, 1.5);
    ride(&player, &mut world);
    assert_eq!(world.tiles[25].flags, 0x60);
    player.velocity[0] = 10.;
    crate::furniture::update(&mut player, &world, &db, 0.1);
    ride(&player, &mut world);
    assert_eq!(world.tiles[25].flags, 0x20);
    // Another seat keeps its flag.
    world.tiles[25].foreground = 0x6a;
    world.tiles[25].flags = ON;
    crate::furniture::update(&mut player, &world, &db, 0.1);
    ride(&player, &mut world);
    assert_eq!(world.tiles[25].flags, ON);
}

#[test]
fn a_sleeper_shuts_the_hiding_horse() {
    let (world, db, mut player) = scene(HIDING_HORSE);
    crate::furniture::update(&mut player, &world, &db, 0.1);
    assert!(!horse_is_shut([&player].into_iter(), [1, 3]));
    player.pose.state = AnimationState::Emote(Emote::Sleep);
    assert!(horse_is_shut([&player].into_iter(), [1, 3]));
    assert!(!horse_is_shut([&player].into_iter(), [2, 3]));
    let figure = crate::furniture::layers(&player, &db, [0.; 2], false, 0, &Default::default());
    let drawn: Vec<_> = figure.iter().map(|l| (l.asset, l.cell, l.anchor)).collect();
    assert_eq!(drawn, [(CLOSED_HORSE.0, CLOSED_HORSE.1, [32., 96.])]);
    (player.invisible, player.local) = (true, false);
    assert!(!horse_is_shut([&player].into_iter(), [1, 3]));
    assert_eq!(lid(tile_extras_view::VAMPIRE_BED), Some(tile_extras_view::COFFIN_LID));
    assert_eq!(lid(0x118), None);
}

#[test]
fn a_pineapple_can_be_rotten() {
    let (_, db, mut player) = scene(0);
    player.state[0] = 3 << 21;
    for (word, sheet) in [(0, "game/pbod.rttex"), (ROTTEN, "game/pbodrot.rttex")] {
        player.body.may_2019 = word;
        let figure = crate::furniture::layers(&player, &db, [0.; 2], false, 0, &Default::default());
        assert_eq!(figure.iter().filter(|l| l.asset.starts_with("game/pbod")).map(|l| l.asset).collect::<Vec<_>>(), [sheet]);
    }
}

#[test]
fn ricky_changes_hands_with_every_punch() {
    let (_, _, mut player) = scene(0);
    punched(&mut player, 1000);
    assert_eq!(player.extra.paws, Paws::default(), "only Ricky has them");
    player.clothing[PANTS] = RICKY;
    let mut punch = |ms| {
        punched(&mut player, ms);
        player.extra.paws.frame()
    };
    assert_eq!(punch(1000), (14, [8., 6.]));
    assert_eq!(punch(1200), (15, [9., 6.]));
    assert_eq!(punch(1275), (15, [9., 6.]), "too soon");
    assert_eq!(punch(1276), (14, [8., 6.]));
}
