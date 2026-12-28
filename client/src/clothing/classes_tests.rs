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
        assert!(row.1 <= IN_FRONT && row.2 != 0 && row.2 < 32 && !row.3.is_empty(), "{}", row.0);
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
    assert!(cells(&p).iter().all(|cell| (12..15).contains(cell)));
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
