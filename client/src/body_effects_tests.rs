use super::*;

/// Items 0 to 14000, each drawn from its own sheet at cell (2, 5), reaching three tiles.
fn items() -> ItemDatabase {
    let mut db = crate::avatar::tests::scene().1;
    let blank = db.records[0].clone();
    db.records = (0..=14000)
        .map(|id| ItemInfo {
            id,
            texture: b"game/own.rttex".to_vec(),
            texture_x: 2,
            texture_y: 5,
            extension_v10: Some([3, 0]),
            ..blank.clone()
        })
        .collect();
    db
}
fn wearing(slot: usize, id: u16) -> Player {
    let mut p = crate::avatar::tests::scene().2;
    p.clothing = [0; 9];
    p.clothing[slot] = id;
    (p.grounded, p.facing_left, p.velocity) = (true, false, [0.; 2]);
    p
}
const FIG: Figure = Figure { center: 100., bottom: 200., tint: [255; 4], shadow: false, ms: 0 };
fn at(ms: u64) -> Figure {
    Figure { ms, ..FIG }
}
fn picture(p: &Player, ms: u64) -> (&'static str, [u32; 2]) {
    let list = whole(p, at(ms)).unwrap();
    (list.last().unwrap().asset, list.last().unwrap().cell)
}

#[test]
fn robes_replace_the_figure() {
    let mut p = wearing(HAT, 0);
    assert!(whole(&p, FIG).is_none());
    for (bit, row) in [(22, 2), (23, 0), (24, 4)] {
        p.state[1] = 1 << bit;
        assert_eq!(picture(&p, 1000), (ROBE, [5, row]));
    }
    p.grounded = false;
    p.velocity = [0., -50.];
    assert_eq!(picture(&p, 0), (ROBE, [0, 5]));
    p.velocity = [0., 50.];
    assert_eq!(picture(&p, 0), (ROBE, [1, 5]));
    p.grounded = true;
    p.pose.interact([0.; 2], false);
    assert_eq!(picture(&p, 0), (ROBE, [2, 5]));
    // The pineapple state comes first, and "no body" leaves nothing of it.
    p.state[0] = 3 << 21;
    assert!(whole(&p, FIG).is_none());
    p.state[0] = 1 << 2;
    assert_eq!(whole(&p, FIG), Some(vec![]));
}

#[test]
fn whole_figures_are_mirrored_and_ghosts_see_through() {
    let mut p = wearing(FACE, GOBLIN_MASK);
    p.facing_left = true;
    p.state[0] = 1;
    let body = whole(&p, FIG).unwrap()[0];
    assert!(body.flipped);
    assert_eq!((body.tint, body.anchor, body.alignment), ([255, 255, 255, 191], [100., 200.], 2));
}

#[test]
fn dumb_rock_walks_jumps_and_punches() {
    let mut p = wearing(FACE, GOBLIN_MASK);
    // The rock wins over the goblin mask.
    p.body.may_2019 = DUMB_ROCK;
    assert_eq!(picture(&p, 200), (ROCK, [0, 0]));
    p.velocity = [60., 0.];
    assert_eq!(picture(&p, 200), (ROCK, [2, 0]));
    p.grounded = false;
    assert_eq!(picture(&p, 0), (ROCK, [4, 0]));
    p.pose.interact([0.; 2], false);
    let list = whole(&p, FIG).unwrap();
    assert_eq!((list[0].asset, list[0].anchor), (PUNCH_ARM, [108., 186.]));
    assert_eq!(list[1].cell, [5, 0]);
}

#[test]
fn present_goblin_steps_with_its_foot() {
    let mut p = wearing(FACE, GOLDEN_GOBLIN_MASK);
    assert_eq!(picture(&p, 0), (GOBLIN, [0, 1]));
    p.velocity = [60., 0.];
    p.pose.bob = [1., -2.];
    assert_eq!(picture(&p, 0).1, [1, 1]);
    p.pose.bob = [0., 0.];
    p.pose.targets = [-2., 1.];
    assert_eq!(picture(&p, 0).1, [2, 1]);
    p.pose.targets = [1., -2.];
    assert_eq!(picture(&p, 0).1, [3, 1]);
}

#[test]
fn shield_and_guardian_stand_in_front() {
    let db = items();
    let mut p = wearing(HAT, 0);
    assert!(front(&p, &db, FIG).is_empty());
    p.state[1] = 1 << 12 | 1 << 14;
    let list = front(&p, &db, at(250));
    assert_eq!((list[0].asset, list[0].cell, list[0].anchor), ("game/own.rttex", [4, 5], [103., 187.]));
    assert!((list[0].scale[0] - 0.6).abs() < 1e-4);
    assert_eq!((list[1].asset, list[1].cell, list[1].anchor), (PARTICLES2, [12, 1], [120., 187.]));
    assert_eq!(list[1].tint[3], 255);
    assert_eq!(front(&p, &db, FIG)[1].tint[3], 127);
    p.facing_left = true;
    assert_eq!(front(&p, &db, FIG)[1].anchor[0], 80.);
    assert!(front(&p, &db, Figure { shadow: true, ..FIG }).is_empty());
}

#[test]
fn ghosts_pass_in_front_and_behind() {
    let mut p = wearing(CHEST, 9010);
    assert!(orbits(&p, at(500), false).is_empty());
    let near = orbits(&p, at(500), true);
    assert_eq!((near[0].asset, near[0].cell), (PARTICLES4, [2, 7]));
    assert!(near[0].additive && near[0].flipped);
    assert!((near[0].scale[0] - 0.7).abs() < 1e-4);
    assert!((near[0].anchor[0] - 100.).abs() < 1e-3);
    let far = orbits(&p, at(1500), false);
    assert!(!far[0].flipped && (far[0].scale[0] - 0.3).abs() < 1e-4);
    assert!(orbits(&p, at(1500), true).is_empty());
    for (id, cell) in [(9008, [5, 7]), (9012, [0, 6]), (9014, [5, 6])] {
        p.clothing[CHEST] = id;
        assert_eq!(orbits(&p, FIG, true)[0].cell, cell);
    }
}

#[test]
fn pineapples_orbit_on_their_holiday_or_with_the_flag() {
    let mut p = wearing(HAT, 0);
    p.state[0] = 1 << 23;
    assert!(orbits(&p, FIG, true).is_empty());
    p.body.holiday = PINEAPPLE_HOLIDAY;
    assert_eq!((orbits(&p, FIG, true)[0].asset, orbits(&p, FIG, true)[0].cell), (PARTICLES, [9, 7]));
    p.body.may_2019 = FESTIVE_PINEAPPLE;
    assert_eq!((orbits(&p, FIG, true)[0].asset, orbits(&p, FIG, true)[0].cell), (PARTICLES4, [15, 0]));
    // Bit 25 needs no holiday and glows behind the body the whole time.
    p.body = State::default();
    p.state[0] = 1 << 25;
    let glow = orbits(&p, FIG, false);
    assert_eq!((glow.len(), glow[0].cell, glow[0].additive), (1, [7, 7], true));
    assert!((1.4..=1.6).contains(&glow[0].scale[0]));
    assert_eq!(orbits(&p, FIG, true).len(), 1);
}

#[test]
fn star_fighter_unfolds_and_folds() {
    let db = items();
    let mut p = wearing(SHOES, 9136);
    p.velocity = [10., 0.];
    p.pose.bob = [0.; 2];
    let cells = |p: &Player, ms| fighter_layers(p, &db, at(ms)).iter().map(|s| s.cell).collect::<Vec<_>>();
    assert_eq!(cells(&p, 0), [[2, 11], [2, 10]]);
    assert_eq!(fighter_layers(&p, &db, FIG).iter().map(|s| s.anchor).collect::<Vec<_>>(), [[116., 198.], [84., 198.]]);
    assert_eq!((fighter_hides_body(&p), fighter_raises(&p)), (false, 3.));
    p.body.may_2019 = TRANSFORMED;
    update(&mut p, false, 0, 0.001);
    assert_eq!(cells(&p, 0), [[2, 13], [2, 12]]);
    update(&mut p, false, 0, 0.5);
    assert_eq!(cells(&p, 0), [[4, 13], [4, 12]]);
    update(&mut p, false, 0, 0.5);
    assert_eq!(cells(&p, 0), [[4, 11], [4, 10]]);
    assert_eq!((fighter_hides_body(&p), fighter_raises(&p)), (true, 0.));
    // Standing perfectly still it blinks.
    p.velocity = [0.; 2];
    assert_eq!(cells(&p, 500), [[5, 11], [5, 10]]);
    p.body.may_2019 = 0;
    update(&mut p, false, 0, 0.001);
    assert_eq!(cells(&p, 0), [[5, 13], [5, 12]]);
    p.clothing[SHIRT] = 10048;
    assert!(cells(&p, 0).is_empty() && !fighter_hides_body(&p));
}

#[test]
fn shoe_wings_flap_in_turns() {
    let mut db = items();
    let mut p = wearing(SHOES, 100);
    assert!(shoe_wings(&p, &db, FIG, p.looks()[3], false).is_none());
    db.records[100].visual_effect = 31;
    let cell = |p: &Player, ms, second| shoe_wings(p, &db, at(ms), p.looks()[3], second).unwrap().cell;
    assert_eq!((cell(&p, 0, false), cell(&p, 0, true)), ([3, 10], [3, 11]));
    assert_eq!((cell(&p, 70, false), cell(&p, 70, true)), ([3, 11], [3, 10]));
    assert_eq!(shoe_wings(&p, &db, FIG, p.looks()[3], false).unwrap().anchor, [100., 203.]);
    // 8812 has slow wings without the effect.
    p.clothing[SHOES] = 8812;
    let slow: Vec<_> = (0..4).map(|k| cell(&p, k * 100, false)).collect();
    assert_eq!(slow, [[3, 10], [4, 10], [3, 11], [4, 10]]);
    assert_eq!(cell(&p, 0, true), [4, 10]);
    p.state[0] = 1 << 16;
    assert!(shoe_wings(&p, &db, FIG, p.looks()[3], false).is_none());
}

#[test]
fn thruster_boots_spark_only_on_the_ground() {
    let mut p = wearing(SHOES, THRUSTER_BOOTS);
    let mut run = |p: &mut Player, jetting| {
        (0..600).for_each(|_| update(p, jetting, 0, 1. / 60.));
        p.body.take()
    };
    let sparks = run(&mut p, false);
    let feet = p.position[1] + p.size[1];
    assert!((5..=45).contains(&sparks.len()), "{}", sparks.len());
    assert!(sparks.iter().all(|s| s.kind == 0x35 && s.at[1] == feet - 6. && (200. ..=340.).contains(&s.add.angle)));
    p.grounded = false;
    assert!(run(&mut p, false).is_empty());
    p.grounded = true;
    p.extra.seat.sitting = true;
    assert!(run(&mut p, false).is_empty());
}

#[test]
fn airlock_pulls_and_shrinks_the_dead() {
    let mut p = wearing(HAT, 0);
    let tile = [(p.position[0] / 32.) as i32 + 1, (p.position[1] / 32.) as i32];
    touched_deadly(&mut p, tile, AIRLOCK);
    assert!(p.body.airlock().is_none(), "only the dead are pulled in");
    p.killed();
    touched_deadly(&mut p, tile, 2);
    assert!(p.body.airlock().is_none());
    touched_deadly(&mut p, tile, AIRLOCK);
    let feet = [p.position[0] + p.size[0] * 0.5, p.position[1] + p.size[1]];
    for i in 0..120 {
        update(&mut p, false, i * 16, 1. / 60.);
    }
    let lock = *p.body.airlock().unwrap();
    assert!(lock.scale[0] > 0.07 && lock.scale[0] < 0.3, "{:?}", lock.scale);
    let x = feet[0] + lock.offset[0];
    assert!((x - (tile[0] as f32 * 32. + 16.)).abs() < 14., "{x}");
    assert_eq!(lock.place(feet, feet), [feet[0] + lock.offset[0], feet[1] + lock.offset[1]]);
    p.pose.death_time = 2.6;
    update(&mut p, false, 0, 1. / 60.);
    assert!(p.body.airlock().is_none());
}

#[test]
fn dance_items_make_bystanders_dance_once() {
    let db = items();
    let mut master = wearing(SHOES, 10492);
    master.net_id = 1;
    master.pose.act(b"/dance");
    let mut other = wearing(HAT, 0);
    (other.net_id, other.local) = (2, false);
    let mut far = other.clone();
    far.net_id = 3;
    far.position[0] += 97.;
    let mut actors: BTreeMap<i32, Player> = [(1, master), (2, other), (3, far)].into();
    let run = |actors: &mut BTreeMap<i32, Player>, seconds: u32| {
        (0..seconds * 10).for_each(|_| update_dances(actors, &db, 0.1));
        [2, 3].map(|id| actors[&id].pose.emote() == Some(Emote::Dance))
    };
    assert_eq!(run(&mut actors, 2), [false, false]);
    assert_eq!(run(&mut actors, 2), [true, false]);
    // The dance stops with the dancer, and may begin again with the next one.
    actors.get_mut(&1).unwrap().pose.state = AnimationState::Idle;
    assert_eq!(run(&mut actors, 1), [false, false]);
    actors.get_mut(&1).unwrap().pose.act(b"/dance");
    assert_eq!(run(&mut actors, 4), [true, false]);
    // Someone who stops dancing on their own is left alone.
    actors.get_mut(&2).unwrap().pose.state = AnimationState::Idle;
    assert_eq!(run(&mut actors, 5), [false, false]);
}
