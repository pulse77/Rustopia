// SPDX-License-Identifier: MIT
use super::*;

fn db() -> ItemDatabase {
    let (_, mut db, _) = crate::avatar::tests::scene();
    db.records.resize(14000, db.records[1].clone());
    for (id, item) in db.records.iter_mut().enumerate() {
        item.id = id as u32;
        item.flags = 0;
        item.action = 0;
        item.cooking_time = 100;
        item.name = format!("Item {id}").into_bytes();
    }
    db
}

#[test]
fn time_lists_every_unit() {
    assert_eq!(time(0), "None");
    assert_eq!(time(1), "1 secs");
    assert_eq!(time(60), "1 min");
    assert_eq!(time(3725), "1 hour, 2 mins, 5 secs");
    assert_eq!(time(2 * 86400 + 3600), "2 days, 1 hour");
}

#[test]
fn families_need_the_flag() {
    let mut db = db();
    assert_eq!(base_name(&db.records[0x246], false), "Item 582");
    for item in &mut db.records {
        item.flags = 0x800;
    }
    assert_eq!(base_name(&db.records[0x246], false), "Wizard Hat");
    assert_eq!(base_name(&db.records[0x246], true), "Item 582");
    assert_eq!(base_name(&db.records[0x247], true), "Wizard Hat Seed");
    assert_eq!(base_name(&db.records[2], false), "Item 2");
    assert!(FAMILIES.windows(2).all(|w| w[0].1 < w[1].0));
}

#[test]
fn trees_and_roots() {
    let db = db();
    assert_eq!(tree(&db, 3, 61, true).unwrap(), "`9Item 2 Tree\n`w1 min, 1 secs to harvest````");
    assert_eq!(tree(&db, 3, 0, true).unwrap(), "`9Item 2 Tree\n`w(Punch to harvest)````");
    assert_eq!(tree(&db, 3, 0, false).unwrap(), "`9Item 2 Tree``");
    assert_eq!(tree_name(&db, 2035).unwrap(), "`6Cosmic Tree``");
    let item = &db.records[8624];
    assert_eq!(root(item, 0, None), "`9Item 8624```w (Inactive)``");
    assert_eq!(root(item, 0x260, None), "`9Item 8624```w Level 4``");
    assert_eq!(root(item, 0, Some(1)), "`9Item 8624```w Level 2``");
    assert_eq!(mature_root(item, false), "`9Item 8624``");
}

#[test]
fn providers_and_the_well_of_love() {
    let mut db = db();
    db.records[10656].grow_time = 600;
    assert_eq!(provider(&db.records[2], 90, true), "`7Item 2\nReady in 1 min, 30 secs``");
    assert_eq!(provider(&db.records[2], 0, true), "`7Item 2 (`wPunch to collect``)``");
    let well = &db.records[10656];
    assert_eq!(well_of_love(well, 4, true), "`7Item 10656\n(4/10)``");
    assert_eq!(well_of_love(well, 10, true), "`7Item 10656\n(`wPunch to collect``)``");
    assert_eq!(well_of_love(well, 10, false), "`7Item 10656``");
}

#[test]
fn machines() {
    let mut db = db();
    assert_eq!(giving_tree(80, 1, true), "`7Giving Tree\n80% Decorated\n1 secs to gift!``");
    assert_eq!(giving_tree(0, 0, true), "`7Giving Tree (`wPunch to nab a gift!``)``");
    assert_eq!(solar(16, 43200), "`2Solar Collector\n`1Only works when planting``\n50% charged``");
    assert_eq!(spirit_storage(100), "`2Spirit Storage``\n100% of Capacity");
    assert!(spirit_storage(105).ends_with("`4105% of Capacity``\n`4RISK OF EXPLOSION``"));
    assert_eq!(heat(3558, 8), "`4Steam Engine``\n8 degrees``");
    assert_eq!(egg(1999), "`7Massive Bunny Egg!\n199% of maximum size``");
    for (fed, text) in [(0, "`o0%"), (1, "`925%"), (2, "`850%"), (3, "`475%")] {
        assert_eq!(guzzler(&db.records[10924], fed), format!("`9Item 10924``\n{text} Chance to Explode``"));
    }
    assert_eq!(oven_heading(0), None);
    let food = &mut db.records[2];
    assert_eq!(oven_line(food, 100), "\n`8Perfect Item 2``");
    assert_eq!(oven_line(food, 140), "\n`bBurnt Item 2``");
    food.cooking_time = -100i32 as u32;
    assert_eq!(oven_line(food, 119), "\n`#Overcooked Item 2``");
    food.cooking_time = 0;
    assert_eq!(oven_line(food, 119), "\n`8 Item 2``");
}

#[test]
fn fish_mounts() {
    let mut db = db();
    assert_eq!(fish_mount("", &db.records[2], 9, 15), "A `9Real Nice`` Item 2");
    db.records[2].action = 64;
    let fish = &db.records[2];
    assert_eq!(fish_mount("Bob", fish, 15, 15), "\"Bob\"\nThe `9Perfect 15lb.`` Item 2");
    assert_eq!(fish_mount("", fish, 14, 15), "A 14lb.`` Item 2");
}

#[test]
fn captions_fade_in_stay_and_fade_out() {
    let ms = Duration::from_millis;
    let mut f = Fading::default();
    let alpha = |f: &Fading<&str>, at| f.visible(ms(at)).map(|v| (v.0, (v.2 * 100.).round())).collect::<Vec<_>>();
    f.advance(ms(1000), Some((5, "a")));
    assert!(alpha(&f, 1000).is_empty());
    f.advance(ms(1150), Some((5, "a")));
    assert_eq!(alpha(&f, 1150), [(5, 50.)]);
    f.advance(ms(9000), Some((5, "a")));
    assert_eq!(alpha(&f, 9000).len(), 0, "a gap longer than its life starts it again");
    f.advance(ms(9300), Some((5, "a")));
    assert_eq!(alpha(&f, 9300), [(5, 100.)]);
    f.advance(ms(9800), Some((6, "b")));
    assert_eq!(alpha(&f, 9800), [(5, 50.)]);
    f.advance(ms(10300), None);
    assert_eq!(alpha(&f, 10300), [(6, 50.)]);
}
