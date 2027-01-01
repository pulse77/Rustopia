use super::*;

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

#[test]
fn the_table_is_sorted_and_points_at_real_entries() {
    assert!(TABLE.windows(2).all(|pair| pair[0].0 <= pair[1].0));
    for row in TABLE {
        assert!(row.1 <= IN_FRONT && row.2 != 0 && row.2 < 4096, "{}", row.0);
        // Nothing at all only in one of the poses added later, where `PUNCH` draws something.
        assert!(!row.3.is_empty() || row.2 & 31 == 0, "{}", row.0);
        for piece in row.3 {
            assert!((piece.sheet as usize) < SHEETS.len() && !piece.cells.is_empty(), "{}", row.0);
            assert!(piece.moves.iter().all(|m| m.0 < 6 && (m.1 as usize) < CURVES.len()), "{}", row.0);
        }
    }
    for (period, corners) in CURVES {
        assert!(corners.windows(2).all(|pair| pair[0].0 < pair[1].0));
        assert_eq!((corners[0].0, corners[corners.len() - 1].0), (0, *period));
    }
}

#[test]
fn eagle_wings_are_a_mirrored_pair_that_beats_in_the_air() {
    let mut p = wearing(6, 11350);
    let fx = Effects::default();
    let wings = layers("RenderBackpack", &p, FIG, &fx);
    assert_eq!(wings.len(), 2);
    assert_eq!(wings[0].asset, "game/particles_large4.rttex");
    assert_eq!((wings[0].size, wings[0].flipped, wings[1].flipped), ([64; 2], false, true));
    assert_eq!((wings[0].anchor[0], wings[1].anchor[0]), (68., 132.));
    p.grounded = false;
    // At rest the wing position is 3, the last of the four frames.
    assert_eq!(layers("RenderBackpack", &p, FIG, &fx)[0].cell, [12, 1]);
    assert!(layers("RenderHat", &p, FIG, &fx).is_empty());
}

#[test]
fn garuda_wings_have_frames_of_their_own_for_punching() {
    let piece = |pose| &TABLE.iter().find(|r| r.0 == 12354 && r.2 & pose != 0).unwrap().3[0];
    assert_eq!(piece(IDLE).cell(0, 3)[1], 6);
    assert_eq!(piece(PUNCH).cell(0, 3)[1], 7);
    let air = piece(RISE);
    assert_eq!([0, 1, 2, 3].map(|wing| air.cell(0, wing)), [[11, 6], [10, 6], [9, 6], [8, 6]]);
}

#[test]
fn a_face_item_turns_with_the_wearer() {
    let mut p = wearing(4, 11506);
    let fx = Effects::default();
    let right = layers("RenderFaceItem", &p, FIG, &fx)[0];
    p.facing_left = true;
    let left = layers("RenderFaceItem", &p, FIG, &fx)[0];
    assert_ne!(right.flipped, left.flipped);
}

#[test]
fn stand_ins_are_replaced_or_hidden_and_other_items_are_left_alone() {
    // A particle aura draws nothing here, but its icon is hidden.
    let aura = wearing(6, 10644);
    assert!(replaces(&aura, 6) && layers("RenderBackpack", &aura, FIG, &Effects::default()).is_empty());
    assert!(replaces(&wearing(6, 12354), 6));
    assert!(!replaces(&wearing(6, 1784), 6) && !replaces(&wearing(6, 0), 6));
    // The skateboard is added to ordinary shoes.
    assert!(!replaces(&wearing(3, 13334), 3));
}

#[test]
fn every_item_draws_something_in_every_ordinary_pose() {
    for id in [9760, 10168, 10440, 11352, 12228, 13320, 13500, 14004] {
        for bit in [IDLE, WALK, PUNCH, RISE, FALL] {
            assert!(rows(id).iter().any(|row| row.2 & bit != 0), "{id} {bit}");
        }
        assert!(!sheets(id).is_empty());
    }
}

#[test]
fn curves_run_between_their_corners_and_repeat() {
    let curve: Curve = (100, &[(0, 0.), (50, 10.), (100, 0.)]);
    assert_eq!([0, 25, 50, 75, 125].map(|ms| follow(&curve, ms)), [0., 5., 10., 5., 5.]);
}

#[test]
fn a_shadow_is_black() {
    let p = wearing(6, 12354);
    let fig = Figure { tint: [0, 0, 0, 255], shadow: true, ..at(1500) };
    assert!(layers("RenderBackpack", &p, fig, &Effects::default()).iter().all(|s| s.tint == [0, 0, 0, 255]));
}

#[test]
fn an_aura_is_behind_the_body_and_rests_on_its_own_loop() {
    let mut p = wearing(6, 11352);
    let fx = Effects::default();
    assert!(layers("RenderAura", &p, FIG, &fx).is_empty());
    let cells = |p: &Player| -> Vec<u32> {
        (0..36).map(|n| layers("RenderBehind", p, at(n * 100), &fx)[0].cell[0]).collect()
    };
    let rest = cells(&p);
    assert_eq!(rest[..10], [0, 1, 2, 3, 4, 5, 6, 7, 0, 0]);
    assert_eq!(rest[..18], rest[18..]);
    // The flag wings open with cells 10 and 11 only once, so they are not in the loop.
    p.grounded = false;
    assert!(cells(&p).iter().all(|cell| (10..15).contains(cell)));
}

#[test]
fn mounts_lift_the_whole_wearer_as_far_as_they_reach_down() {
    for id in [10688, 12042, 12238, 12890, 13058, 13258, 13260, 13264, 13406, 13642] {
        let p = wearing(3, id);
        let shoes = layers("RenderShoes", &p, FIG, &Effects::default());
        assert_eq!(shoes[0].anchor[1] + lift(&p, 50), FIG.bottom, "{id}");
    }
    // `hover` has these already, or 5.63 leaves the wearer on the ground.
    for id in [11310, 10236, 11012, 11628, 6338, 6966, 7100, 10678, 11700, 13940] {
        assert_eq!(lift(&wearing(3, id), 250), 0., "{id}");
    }
}

#[test]
fn lifts_float_trot_rattle_and_add_up() {
    let mut p = wearing(3, 8898);
    assert!((lift(&p, 250) + 4.).abs() < 0.01 && (lift(&p, 750) + 2.).abs() < 0.01);
    p.clothing[8] = 11750;
    assert!((lift(&p, 0) + 11.).abs() < 0.01);
    let mut p = wearing(3, 13120);
    assert_eq!(lift(&p, 0), -7.);
    p.velocity = [100., 0.];
    assert_eq!([lift(&p, 0), lift(&p, 200), lift(&p, 400)], [-6., -8., -6.]);
    let mut p = wearing(3, 12268);
    assert!((0..50).all(|n| (lift(&p, n * 100) + 10.).abs() <= 1. && lift(&p, n * 100 + 50) == -10.));
    p.velocity = [100., 0.];
    assert_eq!(lift(&p, 100), -10.);
}

/// Items whose 5.63 class draws before the body or after everything else when it gets the tint the
/// game passes, 0. From running `RenderAura`, `RenderBehind` and `RenderInFront` of every class.
#[rustfmt::skip]
const DRAW_BEHIND: &[u16] = &[
    5020, 5481, 7174, 7480, 8486, 9173, 9210, 9212, 9236, 9378, 9408, 9648, 9730, 9732, 9956, 10246, 10332,
    10413, 10456, 10496, 10500, 10502, 10644, 10674, 10714, 10726, 10748, 10810, 10886, 11008, 11118, 11140,
    11166, 11232, 11352, 11386, 11672, 11714, 11722, 11724, 11750, 11752, 11760, 11792, 11882, 11884, 11906,
    11908, 11988, 12000, 12052, 12172, 12188, 12240, 12296, 12380, 12388, 12390, 12404, 12634, 12636, 12642,
    12644, 12834, 12836, 13022, 13024, 13162, 13320, 13370, 13408, 13422, 13552, 13554, 13604, 13632, 13644,
    13684, 13716, 13718, 13898, 13900, 13932, 13940, 14022, 14048, 14230,
];
#[rustfmt::skip]
const DRAW_IN_FRONT: &[u16] = &[
    5020, 6338, 7174, 7192, 8418, 8420, 8422, 8424, 8954, 9006, 9210, 9212, 9236, 9408, 9410, 9618, 9648,
    9712, 9732, 9954, 10016, 10172, 10250, 10496, 10500, 10674, 10810, 10886, 11012, 11134, 11288, 11714,
    11722, 11724, 11750, 11752, 12188, 12224, 12240, 12344, 12346, 12380, 12388, 12390, 12392, 12432, 12434,
    12634, 12878, 13022, 13024, 13268, 13322, 13370, 13422, 13552, 13554, 13632, 13642, 13644, 13936, 14022,
];
/// The ones items.dat makes artifacts (action 107), which are worn in the tenth place.
const ARTIFACTS: &[u16] = &[7174, 9212, 9236, 11134, 12224, 12432, 12434, 12634, 13268];
/// The ones that are not drawn here, and where they are or why not.
const ELSEWHERE: &[(&str, &[u16])] = &[
    ("the body of a full set or a transformation: effects.rs, transformations.rs", &[5481, 7480, 9173, 9956, 10413]),
    ("drawn by effects.rs", &[10016]),
    ("drawn by avatar_styles.rs in the colour the server picks", &[10810]),
    ("the same picture twice, the second without colour", &[10172]),
    ("a block, not clothing; its class belongs to the fox of 10426", &[10456]),
    ("a null item, which nobody can wear", &[9954]),
    ("drawn by custom.rs once a dragon is out or a season is set, tested there", &[10246, 10674]),
    ("looks that follow the target of the punch: aimed.rs", &[12172, 13552, 13554]),
];

#[test]
fn every_class_that_draws_around_the_wearer_is_covered() {
    let db = crate::avatar::tests::scene().1;
    let draws = |id: u16, list: &str| {
        let mut p = wearing(0, id);
        // Each where items.dat puts it: what draws in one place may be skipped in the other.
        let artifact = ARTIFACTS.contains(&id);
        (p.clothing, p.custom.other) = if artifact { ([0; 9], id) } else { ([id; 9], 0) };
        [[0., 0.], [100., 0.], [0., -200.], [0., 200.], [0., 1.]].iter().enumerate().any(|(n, &velocity)| {
            (p.velocity, p.grounded) = (velocity, velocity[1] == 0.);
            if n == 4 {
                p.grounded = true;
                p.pose.interact([200., 100.], false);
            }
            // What rises or fades in needs a moment.
            (0..20).for_each(|_| crate::clothing::timed::update(&mut p, 1. / 60.));
            (0..8000).step_by(250).any(|ms| {
                let (fig, fx) = (at(ms), Effects::default());
                !layers(list, &p, fig, &fx).is_empty()
                    || !crate::clothing::hands::layers(list, &p, fig, &fx, [0.; 2], [255; 4]).is_empty()
                    || !crate::clothing::hands::worn_layers(list, &p, fig).is_empty()
                    || !crate::clothing::custom::layers(list, &p, &db, fig, &fx).is_empty()
                    || !crate::clothing::ancestral::layers(list, &p, fig).is_empty()
            })
        })
    };
    let known = |id| ELSEWHERE.iter().any(|(_, ids)| ids.contains(&id));
    let mut missing = Vec::new();
    for (ids, list) in [(DRAW_BEHIND, "RenderBehind"), (DRAW_IN_FRONT, "RenderInFront")] {
        missing.extend(ids.iter().filter(|&&id| !draws(id, list) && !known(id)).map(|id| (*id, list)));
    }
    assert!(missing.is_empty(), "no drawing and no reason: {missing:?}");
}

fn punching(player: &mut Player) {
    player.pose.interaction = Some(crate::avatar_animation::HandAction {
        build: false,
        target: [150., 200.],
        elapsed: 0.,
        retracting: false,
        scale: [1.; 2],
        emit_clock: 0.,
        begun: true,
        follows: false,
        announced: true,
        aimed: false,
        weapon: Default::default(),
    });
}

#[test]
fn wings_keep_beating_while_their_wearer_punches_in_the_air() {
    let fx = Effects::default();
    let mut p = wearing(6, 11350);
    let back = |p: &Player| layers("RenderBackpack", p, FIG, &fx)[0].cell;
    let rest = back(&p);
    p.grounded = false;
    let air = back(&p);
    punching(&mut p);
    assert_eq!(back(&p), air);
    p.grounded = true;
    assert_eq!(back(&p), rest);
    // The Garuda wings have a punch of their own, also in the air.
    let mut p = wearing(6, 12354);
    punching(&mut p);
    let punch = layers("RenderBackpack", &p, FIG, &fx)[0].cell;
    p.velocity[0] = 50.;
    assert_eq!(layers("RenderBackpack", &p, FIG, &fx)[0].cell, punch);
}

#[test]
fn a_leaf_propeller_stands_still_going_up_and_spins_faster_while_it_glides() {
    let mut p = wearing(0, 13610);
    p.grounded = false;
    p.velocity[1] = -100.;
    let hat = |p: &Player, ms| layers("RenderHat", p, at(ms), &Effects::default())[0].cell;
    assert_eq!([hat(&p, 0), hat(&p, 100)], [[15, 6]; 2]);
    p.velocity[1] = 100.;
    assert_eq!([hat(&p, 0), hat(&p, 100)], [[8, 7], [9, 7]]);
    assert_eq!(poses(Motion::of(&p), true), [GLIDE, FALL, 0]);
}

#[test]
fn a_whole_lion_has_legs() {
    let mut p = wearing(6, 13838);
    let fx = Effects::default();
    let cape = |p: &Player, ms| layers("RenderBackpack", p, at(ms), &fx)[1].cell;
    assert_eq!(cape(&p, 0), [0, 1]);
    for (slot, id) in [(7, 13870), (1, 13868), (2, 13866), (3, 13864)] {
        p.clothing[slot] = id;
    }
    assert_eq!(cape(&p, 0), [12, 1]);
    p.velocity[0] = 100.;
    assert_eq!([cape(&p, 0), cape(&p, 300)], [[0, 4], [3, 4]]);
    p.grounded = false;
    p.velocity[1] = 90.;
    assert_eq!(cape(&p, 0), [5, 4]);
}

#[test]
fn every_situation_finds_its_row() {
    assert!(super::SITUATIONS.windows(2).all(|pair| pair[0].0 <= pair[1].0));
    for &(id, list, situations, pose) in super::SITUATIONS {
        let found = rows(id).iter().any(|row| row.1 == list && row.2 & pose != 0);
        assert!(situations != 0 && (pose == NOTHING || found), "{id} {list} {pose}");
    }
}

#[test]
fn where_the_wearer_is_changes_some_items() {
    let fx = Effects::default();
    // The wings of Aquarius 9760 rest while their wearer swims, and wheels show no ride in a chair.
    let back = |p: &Player| layers("RenderBackpack", p, FIG, &fx)[0].cell;
    let mut p = wearing(6, 9760);
    let rest = back(&p);
    p.grounded = false;
    assert_ne!(back(&p), rest);
    p.pose.state = AnimationState::Swim;
    assert_eq!(back(&p), rest);
    let mut p = wearing(3, 13258);
    assert!(!layers("RenderShoes", &p, FIG, &fx).is_empty());
    p.extra.seat.sitting = true;
    assert!(layers("RenderShoes", &p, FIG, &fx).is_empty());
    // A riding dragon beats its wings sideways in the air as it does on the ground.
    let mut p = wearing(3, 6298);
    p.velocity = [90., 0.];
    let pairs = |p: &Player| layers("RenderShoes", p, at(600), &fx).iter().map(|s| s.cell).collect::<Vec<_>>();
    let walk = pairs(&p);
    p.grounded = false;
    p.velocity = [90., 80.];
    assert_eq!(pairs(&p), walk);
    p.velocity = [0., 80.];
    assert_ne!(pairs(&p), walk);
}

#[test]
fn wings_stay_lifted_until_they_have_come_down() {
    let back = |id, wing| {
        let mut fx = Effects::default();
        fx.wing = wing;
        layers("RenderBackpack", &wearing(6, id), FIG, &fx).iter().map(|s| s.cell).collect::<Vec<_>>()
    };
    for id in [WYVERN_WINGS, IMMORTAL_WINGS] {
        assert_ne!(back(id, 3.4), back(id, 3.9), "{id}");
    }
}

#[test]
fn snow_piles_up_around_a_wearer_who_stands_still() {
    let p = wearing(6, SNOW_AURA);
    let seen = |list, still| {
        let mut fx = Effects::default();
        fx.still = still;
        layers(list, &p, FIG, &fx).iter().map(|s| s.tint[3]).collect::<Vec<_>>()
    };
    assert_eq!(seen("RenderInFront", 3.), [0, 0, 0]);
    assert_eq!(seen("RenderInFront", 6.), [255, 255, 0]);
    assert_eq!(seen("RenderInFront", 8.), [255; 3]);
    assert!(seen("RenderBehind", 5.).iter().all(|&a| a == 0));
    assert!(seen("RenderBehind", 6.).contains(&255));
}

#[test]
fn capes_with_a_collar_draw_it_over_the_chest() {
    for (id, cell) in [(7648, [8, 0]), (8576, [3, 0]), (9064, [4, 13]), (12892, [17, 29]), (13840, [7, 7])] {
        let front = layers("RenderFrontpack", &wearing(6, id), FIG, &Effects::default());
        assert_eq!(front.iter().map(|s| s.cell).collect::<Vec<_>>(), [cell], "{id}");
    }
}

#[test]
fn a_phoenix_scarf_shines_in_its_shadow() {
    let fx = Effects::default();
    let shadow = Figure { center: 96., bottom: 204., tint: [0, 0, 0, 255], shadow: true, ..FIG };
    let scarf = wearing(8, 9730);
    let (own, copy) = (layers("RenderBehind", &scarf, FIG, &fx), layers("RenderBehind", &scarf, shadow, &fx));
    assert_eq!((copy[0].anchor, copy[0].tint), (own[0].anchor, [255, 255, 255, 150]));
    // The moon is moved with the shadow, and others are black in it.
    let moon = wearing(8, 11750);
    let (own, copy) = (layers("RenderBehind", &moon, FIG, &fx), layers("RenderBehind", &moon, shadow, &fx));
    assert_eq!((copy[0].anchor[0], copy[0].tint), (own[0].anchor[0] - 4., [255; 4]));
    assert_eq!(layers("RenderBackpack", &wearing(6, 11350), shadow, &fx)[0].tint[..3], [0; 3]);
}

#[test]
fn the_royal_helm_has_its_own_wave() {
    let fx = Effects::default();
    for (id, column) in [(13716, 0), (13718, 8)] {
        assert_eq!(pieces(AURA, &wearing(0, id), FIG, &fx)[0].cell, [column, 12]);
    }
}
