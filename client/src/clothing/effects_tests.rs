use super::*;

/// Items 0 to 16000, each drawn from its own sheet at cell (2, 5).
fn items() -> ItemDatabase {
    let mut db = crate::avatar::tests::scene().1;
    let blank = db.records[0].clone();
    db.records = (0..=16000)
        .map(|id| ItemInfo { id, texture: b"game/own.rttex".to_vec(), texture_x: 2, texture_y: 5, ..blank.clone() })
        .collect();
    db
}
fn flags(db: &mut ItemDatabase, id: usize, flags: u32, on: &[[u32; 2]], off: &[[u32; 2]]) {
    let item = &mut db.records[id];
    item.extension_v7 = Some((flags, Vec::new()));
    (item.on_frames, item.off_frames) = (on.to_vec(), off.to_vec());
}
fn wearing(slot: usize, id: u16) -> Player {
    let mut p = crate::avatar::tests::scene().2;
    p.clothing = [0; 9];
    p.clothing[slot] = id;
    (p.grounded, p.facing_left, p.velocity) = (true, false, [0.; 2]);
    p
}
const FIG: Figure = Figure { center: 100., bottom: 200., tint: [255; 4], shadow: false, ms: 0 };
const FEET: [f32; 2] = [100., 200.];
const SIZE: [f32; 2] = [20., 30.];
fn air(vy: f32) -> Motion {
    Motion { velocity: [0., vy], ..Motion::default() }
}
fn ground() -> Motion {
    Motion { on_ground: true, ..Motion::default() }
}
fn worn(slot: usize, id: u16) -> [u16; 9] {
    let mut all = [0; 9];
    all[slot] = id;
    all
}
fn kinds(fx: &mut Effects) -> Vec<i32> {
    fx.take().iter().map(|s| s.kind).collect()
}

#[test]
fn a_jump_beats_the_wings_once_and_landing_opens_them() {
    let mut fx = Effects::default();
    let da_vinci = worn(BACK, 8286);
    assert_eq!(fx.wing_frame(), 3);
    fx.jumped(&da_vinci, ground(), FEET, SIZE);
    fx.update(&da_vinci, air(-300.), FEET, SIZE, 0.05);
    assert_eq!((fx.wing_frame(), fx.flap), (0, 3));
    fx.update(&da_vinci, air(-200.), FEET, SIZE, 0.1);
    assert_eq!((fx.wing_frame(), fx.flap), (3, 1));
    for _ in 0..10 {
        fx.update(&da_vinci, air(50.), FEET, SIZE, 0.05);
    }
    assert_eq!(fx.wing_frame(), 0);
    for _ in 0..10 {
        fx.update(&da_vinci, ground(), FEET, SIZE, 0.05);
    }
    assert_eq!(fx.wing_frame(), 3);
}

#[test]
fn legendary_wings_keep_beating_only_while_gliding() {
    let seen = |gliding: bool| {
        let (mut fx, legendary) = (Effects::default(), worn(BACK, 1784));
        let mut frames = std::collections::BTreeSet::new();
        for i in 0..60 {
            fx.set_active(if gliding { BACK_ACTIVE } else { 0 });
            fx.update(&legendary, air(40.), FEET, SIZE, 0.02);
            if i > 30 {
                frames.insert(fx.wing_frame());
            }
        }
        frames.len()
    };
    assert!(seen(true) >= 3);
    assert_eq!(seen(false), 1);
}

#[test]
fn shamrock_wings_beat_on_the_ground() {
    let (mut fx, shamrock) = (Effects::default(), worn(BACK, 9422));
    let mut flaps = std::collections::BTreeSet::new();
    for _ in 0..60 {
        fx.update(&shamrock, ground(), FEET, SIZE, 0.02);
        flaps.insert(fx.flap);
    }
    assert_eq!(flaps.into_iter().collect::<Vec<_>>(), [6, 7]);
}

#[test]
fn landing_closes_the_gliders() {
    let mut fx = Effects::default();
    fx.set_active(HAND_ACTIVE | BACK_ACTIVE | 1);
    assert!(fx.hand_active() && fx.back_active());
    fx.update(&[0; 9], ground(), FEET, SIZE, 0.016);
    assert!(!fx.hand_active() && !fx.back_active());
}

#[test]
fn da_vinci_wings_are_two_mirrored_halves_whichever_way_the_wearer_looks() {
    let db = items();
    let mut p = wearing(BACK, 8286);
    let right = back(&p, &db, FIG, &Effects::default()).unwrap();
    p.facing_left = true;
    assert_eq!(back(&p, &db, FIG, &Effects::default()).unwrap(), right);
    let [a, b] = right[..] else { panic!("{right:?}") };
    assert_eq!((a.asset, a.size, a.cell), ("game/ld_wn2.rttex", [64, 64], [1, 1]));
    assert_eq!((a.anchor, a.flipped), ([61., 184.], false));
    assert_eq!((b.anchor, b.flipped), ([139., 184.], true));
}

#[test]
fn stroke_wings_follow_the_jump() {
    let db = items();
    let mut p = wearing(BACK, 4534);
    let cell = |p: &Player| back(p, &db, FIG, &Effects::default()).unwrap()[0].cell;
    assert_eq!(cell(&p), [4, 5]);
    (p.grounded, p.velocity) = (false, [0., 50.]);
    assert_eq!(cell(&p), [2, 5]);
    p.velocity[1] = -50.;
    assert_eq!(cell(&p), [4, 5]);
    p.clothing[BACK] = 9172;
    assert_eq!(cell(&p), [4, 5]);
    p.clothing[BACK] = 9182;
    assert_eq!(cell(&p), [3, 5]);
}

#[test]
fn ordinary_back_items_and_missing_sheets_stay_ordinary() {
    let db = items();
    assert_eq!(back(&wearing(BACK, 48), &db, FIG, &Effects::default()), None);
    assert_eq!(back(&wearing(BACK, 0), &db, FIG, &Effects::default()), None);
    // No sheet of its own in this database.
    assert_eq!(back(&wearing(BACK, 7834), &db, FIG, &Effects::default()), None);
    assert_eq!(back(&wearing(BACK, 3134), &db, FIG, &Effects::default()), Some(Vec::new()));
}

#[test]
fn extra_sheets_are_loaded_for_the_items_that_draw_them() {
    let mut db = items();
    db.records[7834].extra_file = b"game/ht_wn.rttex".to_vec();
    db.records[48].extra_file = b"game/other.rttex".to_vec();
    assert_eq!(item_sheets(&db, 7834), ["game/ht_wn.rttex"]);
    assert!(item_sheets(&db, 48).is_empty());
    assert_eq!(back(&wearing(BACK, 7834), &db, FIG, &Effects::default()).unwrap()[0].asset, "game/ht_wn.rttex");
}

#[test]
fn parasols_open_only_while_falling_with_the_glider_out() {
    let db = items();
    let mut p = wearing(HAND, 1020);
    p.pose.angles[1] = 200.;
    let mut fx = Effects::default();
    assert_eq!(held(&p, &db, FIG, &fx), None);
    (p.grounded, p.velocity) = (false, [0., 30.]);
    assert_eq!(held(&p, &db, FIG, &fx), None);
    fx.set_active(HAND_ACTIVE);
    let open = held(&p, &db, FIG, &fx).unwrap();
    assert_eq!(open.cell, [3, 5]);
    // Eight pixels along the raised arm from (93, 188), then three up.
    let [x, y] = open.upright.unwrap();
    assert!((x - 95.736).abs() < 0.01 && (y - 177.482).abs() < 0.01, "{x} {y}");
    p.velocity[1] = -30.;
    assert_eq!(held(&p, &db, FIG, &fx), None);
    assert_eq!((falling_arm(true), falling_arm(false)), (200., 330.));
}

#[test]
fn the_rocket_parasol_opens_in_the_air_and_burns_while_gliding() {
    let mut db = items();
    flags(&mut db, 7696, 0x21, &[[7, 1]], &[[8, 1], [9, 1]]);
    db.records[7696].audio_volume = 400;
    let mut p = wearing(HAND, 7696);
    assert_eq!(held(&p, &db, FIG, &Effects::default()), None);
    p.grounded = false;
    assert_eq!(held(&p, &db, FIG, &Effects::default()).unwrap().cell, [8, 1]);
    assert_eq!(held(&p, &db, Figure { ms: 400, ..FIG }, &Effects::default()).unwrap().cell, [9, 1]);
    let mut fx = Effects::default();
    fx.update(&worn(HAND, 7696), air(20.), FEET, SIZE, 0.016);
    assert!(fx.take().is_empty());
    fx.set_active(HAND_ACTIVE);
    fx.update(&worn(HAND, 7696), air(20.), FEET, SIZE, 0.016);
    assert_eq!(kinds(&mut fx), [0x10c]);
}

#[test]
fn jetpacks_stream_after_a_jump_and_while_gliding() {
    let (mut fx, soda) = (Effects::default(), worn(BACK, 1762));
    fx.update(&soda, air(10.), FEET, SIZE, 0.05);
    assert!(fx.take().is_empty());
    fx.jumped(&soda, ground(), FEET, SIZE);
    fx.update(&soda, air(-200.), FEET, SIZE, 0.05);
    let jets = fx.take();
    assert_eq!(jets.iter().map(|s| (s.kind, s.at)).collect::<Vec<_>>(), [(0x52, [100., 196.]), (0x52, [91., 196.])]);
    assert_eq!(jets[0].add.value, -200.);
    for _ in 0..20 {
        fx.update(&soda, air(10.), FEET, SIZE, 0.05);
    }
    fx.take();
    fx.update(&soda, air(10.), FEET, SIZE, 0.05);
    assert!(fx.take().is_empty());
    fx.set_active(BACK_ACTIVE);
    fx.update(&soda, air(10.), FEET, SIZE, 0.05);
    assert_eq!(kinds(&mut fx), [0x52, 0x52]);
    // Not under water, and not for somebody who cannot be seen.
    for m in [Motion { wet: true, ..air(10.) }, Motion { hidden: true, ..air(10.) }] {
        fx.set_active(BACK_ACTIVE);
        fx.update(&soda, m, FEET, SIZE, 0.05);
        assert!(fx.take().is_empty());
    }
}

#[test]
fn the_hot_sauce_pack_needs_a_second_jump() {
    let (mut fx, pack) = (Effects::default(), worn(BACK, 9610));
    fx.jumped(&pack, ground(), FEET, SIZE);
    fx.update(&pack, air(-200.), FEET, SIZE, 0.05);
    assert!(fx.take().is_empty());
    fx.jumped(&pack, air(-100.), FEET, SIZE);
    fx.update(&pack, air(-200.), FEET, SIZE, 0.05);
    assert_eq!(kinds(&mut fx), [0x171, 0x171]);
}

#[test]
fn jumps_leave_the_effect_of_the_item() {
    for (slot, id, expected) in [
        (BACK, 1166, vec![0x33]),
        (BACK, 1738, vec![0x4f]),
        (BACK, 1824, vec![0x5b, 0x5b]),
        (BACK, 9422, vec![0x16d, 0x16d]),
        (BACK, 4534, vec![0x6d, 0x6d]),
        (SHOES, 1940, vec![0x65, 0x65]),
        (SHOES, 2574, vec![0x13]),
        (BACK, 48, vec![]),
    ] {
        let mut fx = Effects::default();
        fx.jumped(&worn(slot, id), ground(), FEET, SIZE);
        assert_eq!(kinds(&mut fx), expected, "{id}");
        fx.jumped(&worn(slot, id), Motion { hidden: true, ..ground() }, FEET, SIZE);
        assert!(fx.take().is_empty());
    }
}

fn rayman_set() -> Player {
    let mut p = wearing(HAIR, 5482);
    for (slot, id) in [(SHIRT, 5484), (SHOES, 5486), (FACE, 5488), (HAND, 5480)] {
        p.clothing[slot] = id;
    }
    p
}

#[test]
fn the_full_rayman_set_replaces_the_figure() {
    let db = items();
    let fx = Effects::default();
    let mut p = rayman_set();
    let figure = rayman(&p, &db, FIG, &fx).unwrap();
    // Centred 32 above the ground, so the 64 pixel picture stands on it.
    assert_eq!((figure.asset, figure.size, figure.anchor), (RAYMAN_SHEET, [64, 64], [100., 168.]));
    assert_eq!(figure.cell, [0, 0]);
    (p.grounded, p.velocity) = (false, [0., -10.]);
    assert_eq!(rayman(&p, &db, FIG, &fx).unwrap().cell, [5, 3]);
    p.velocity[1] = 10.;
    assert_eq!(rayman(&p, &db, FIG, &fx).unwrap().cell, [4, 5]);
    let mut gliding = Effects::default();
    gliding.set_active(BACK_ACTIVE);
    assert_eq!(rayman(&p, &db, Figure { ms: 200 * 8, ..FIG }, &gliding).unwrap().cell, [0, 5]);
    p.state[0] = 1 << 16;
    assert_eq!(rayman(&p, &db, FIG, &fx), None);
    p.state[0] = 0;
    p.clothing[SHOES] = 0;
    assert_eq!(rayman(&p, &db, FIG, &fx), None);
}

#[test]
fn rayman_parts_work_alone() {
    let mut db = items();
    flags(&mut db, 5480, 0xe000, &[], &[]);
    let mut p = wearing(HAND, 5480);
    p.pose.angles = [30., 0.];
    assert!(hides_arms(&p, &db) && !hand_away(&p, &db));
    let fist = off_hand(&p, &db, FIG).unwrap();
    assert_eq!((fist.cell, fist.anchor, fist.angle), ([3, 5], [107., 180.], 30.));
    p.pose.interact([300., 180.], false);
    assert!(hand_away(&p, &db));
    assert!(!hides_arms(&wearing(HAND, 48), &db));

    let (mut p, mut fx) = (wearing(HAIR, 5482), Effects::default());
    assert_eq!(hair_cell(&p, 0, &fx), Some([1, 3]));
    (p.grounded, p.velocity) = (false, [0., -10.]);
    assert_eq!(hair_cell(&p, 0, &fx), Some([2, 3]));
    p.velocity[1] = 10.;
    assert_eq!(hair_cell(&p, 0, &fx), Some([5, 3]));
    fx.set_active(BACK_ACTIVE);
    assert_eq!([0, 100].map(|ms| hair_cell(&p, ms, &fx).unwrap()), [[3, 3], [4, 3]]);
    assert_eq!(hair_cell(&wearing(HAIR, 48), 0, &fx), None);
}

#[test]
fn item_data_picks_the_frame() {
    let mut db = items();
    let list = [[1, 0], [2, 0], [3, 0]];
    flags(&mut db, 100, ANIMATED, &list, &[]);
    db.records[100].audio_volume = 50;
    let cell = |db: &ItemDatabase, ms, gliding| look(&db.records[100], ms, gliding).unwrap().cell.unwrap();
    assert_eq!([0, 50, 100, 150].map(|ms| cell(&db, ms, false)), [[1, 0], [2, 0], [3, 0], [1, 0]]);
    flags(&mut db, 100, ANIMATED | ONLY_GLIDING, &list, &[]);
    assert_eq!((cell(&db, 50, false), cell(&db, 50, true)), ([1, 0], [2, 0]));
    flags(&mut db, 100, ANIMATED | SWINGS, &list, &[]);
    assert_eq!((cell(&db, 0, false), cell(&db, 37, false)), ([2, 0], [3, 0]));
    // Stitchlips: skin below, stitches above.
    flags(&mut db, 100, 0xb0, &[], &[[16, 7]]);
    let both = look(&db.records[100], 0, false).unwrap();
    assert_eq!((both.cell, both.over, both.skin), (None, Some([16, 7]), true));
    // An item without flags, and one whose class has rules of its own.
    assert_eq!(look(&db.records[101], 0, false), None);
    flags(&mut db, 7196, 0x21, &list, &[]);
    assert_eq!(look(&db.records[7196], 0, false), None);
    assert!(OWN_CLASS.is_sorted());
}

#[test]
fn capes_lie_over_the_shoulders() {
    let mut db = items();
    flags(&mut db, 13198, 0x80021, &[[5, 30], [6, 30]], &[[9, 30]]);
    let p = wearing(BACK, 13198);
    assert_eq!(look(&db.records[13198], 200, false).unwrap().cell, Some([6, 30]));
    let over = front(&p, &db, FIG);
    assert_eq!((over.len(), over[0].cell, over[0].anchor), (1, [9, 30], [100., 200.]));
    assert!(front(&wearing(BACK, 48), &db, FIG).is_empty());
}

#[test]
fn a_glow_is_four_faint_copies() {
    let sprite = Sprite::new("game/own.rttex", [0, 0], [10., 10.], 2, [255; 4]);
    let copies = glow(sprite, 0);
    assert_eq!(copies.len(), 4);
    assert!(copies.iter().all(|c| c.additive && c.tint == [63, 63, 63, 127] && c.scale == [1.03125; 2]));
    assert!(glow(Sprite { tint: [255, 255, 255, 100], ..sprite }, 0).is_empty());
}

#[test]
fn shoes_and_vehicles_lift_the_wearer() {
    assert_eq!(hover(&[0; 9], false, 250), 0.);
    assert_eq!(hover(&worn(SHOES, 3074), false, 0), -5.);
    assert!((hover(&worn(HAND, 1876), false, 250) + 3.).abs() < 1e-4);
    assert_eq!(hover(&worn(SHOES, 9360), false, 0), -8.);
    assert_eq!(hover(&worn(SHOES, 7756), false, 0), 3.);
    assert_eq!(hover(&worn(BACK, 8586), false, 0), -4.);
    // A file with `ShouldHover` floats like them, on top of the height of shoes.
    assert_eq!((hover(&[0; 9], true, 0), hover(&worn(SHOES, 9360), true, 0)), (-5., -13.));
    assert_eq!(hover(&worn(SHOES, 3074), true, 0), -5.);
}

#[test]
fn trails_live_and_die() {
    let mut others = Particles::default();
    for kind in OWN_KINDS {
        let mut trails = Trails::default();
        let add = Add { value: 1., ..Add::default() };
        assert!(trails.spawn(Spawn { kind, at: FEET, add }, &mut others));
        assert_eq!(trails.len(), 1, "{kind:#x}");
        for _ in 0..600 {
            trails.tick(0.01);
            for p in &trails.list {
                let look = p.look();
                assert!(look.cell[0] < 16 && look.cell[1] < 16, "{kind:#x} {:?}", look.cell);
                assert!(look.at.iter().chain(&look.scale).all(|v| v.is_finite()));
            }
        }
        assert!(trails.is_empty(), "{kind:#x}");
    }
    assert_eq!(others.iter().count(), 0);
}

#[test]
fn trails_pass_on_other_kinds_and_refuse_bad_numbers() {
    let (mut trails, mut others) = (Trails::default(), Particles::default());
    assert!(trails.spawn(Spawn { kind: 0x2b, at: FEET, add: Add::default() }, &mut others));
    assert_eq!((trails.len(), others.iter().count()), (0, 1));
    assert!(!trails.spawn(Spawn { kind: 0x52, at: [f32::NAN, 0.], add: Add::default() }, &mut others));
    for _ in 0..600 {
        trails.spawn(Spawn { kind: 0x5d, at: FEET, add: Add::default() }, &mut others);
    }
    assert_eq!(trails.len(), MAX_TRAILS);
}

#[test]
fn a_jet_points_down_and_keeps_the_speed_of_its_wearer() {
    let (mut trails, mut others) = (Trails::default(), Particles::default());
    let add = Add { angle: 0., value: -100., ..Add::default() };
    trails.spawn(Spawn { kind: 0x52, at: FEET, add }, &mut others);
    let p = trails.list[0];
    assert!(p.vel[0].abs() < 1e-3 && (p.vel[1] - 150.).abs() < 1e-3, "{:?}", p.vel);
}

#[test]
fn spirits_glow_over_the_wearer() {
    let db = items();
    let p = wearing(BACK, 6004);
    let head = spirit(&p, &db, FIG).unwrap();
    assert!(head.additive);
    assert_eq!((head.anchor, head.cell), ([FIG.center, FIG.bottom - 31.], [2, 5]));
    assert_eq!(spirit(&p, &db, Figure { shadow: true, ..FIG }), None);
    assert_eq!(spirit(&wearing(BACK, 6006), &db, FIG), None);
}
#[test]
fn the_mining_mech_has_its_robot() {
    let mut db = items();
    flags(&mut db, 9376, 0x21, &[[1, 0]], &[[2, 1]]);
    let p = wearing(CHEST, 9376);
    assert_eq!(mech(&p, &db, FIG).unwrap().cell, [1, 0]);
    assert!(mech(&wearing(CHEST, 9378), &db, FIG).is_none());
}

#[test]
fn some_classes_make_their_wearer_float() {
    assert!(floats(&wearing(BACK, 14004)) && floats(&wearing(HAIR, 13320)) && !floats(&wearing(BACK, 9210)));
    let mut p = wearing(BACK, 0);
    p.custom.other = 12432;
    assert!(floats(&p));
}

#[test]
fn the_first_auras_flicker_behind_the_body_in_place_of_their_icon() {
    let db = items();
    let fx = Effects::default();
    for (item, size, from) in [(2722, 32, [7, 7]), (3114, 32, [9, 8]), (6284, 16, [2, 1]), (8026, 16, [4, 14])] {
        let p = wearing(BACK, item);
        assert_eq!(back(&p, &db, FIG, &fx), Some(vec![]));
        let at = |ms| aura(&p, Figure { ms, ..FIG }).unwrap();
        let [one, two] = [at(75), at(25)];
        assert_eq!((one.cell, two.cell), (from, [from[0] + 1, from[1]]));
        assert_eq!((one.size, one.anchor, one.tint[3]), ([size; 2], [100., 176.], 128));
        assert_eq!(one.additive, item != 3114);
        assert!([one, two].iter().all(|s| s.scale.iter().all(|v| (1.4..=1.6).contains(v))) && one.scale != two.scale);
    }
    // Neither the Prismatic Aura, nor a shadow, nor a ghost.
    assert_eq!(aura(&wearing(BACK, 5020), FIG), None);
    let mut p = wearing(BACK, 2722);
    assert_eq!(aura(&p, Figure { shadow: true, ..FIG }), None);
    p.state[0] |= 1 << 16;
    assert_eq!(aura(&p, FIG), None);
}
