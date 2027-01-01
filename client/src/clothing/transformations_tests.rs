use super::*;

const FIG: Figure = Figure { center: 100., bottom: 200., tint: [255; 4], shadow: false, ms: 0 };
const WALKING: [f32; 2] = [250., 0.];

fn at(ms: u64) -> Figure {
    Figure { ms, ..FIG }
}
fn wearing(items: &[(usize, u16)]) -> Player {
    let mut p = crate::avatar::tests::scene().2;
    p.clothing = [0; 9];
    for &(slot, id) in items {
        p.clothing[slot] = id;
    }
    p.state = [0; 2];
    (p.grounded, p.facing_left, p.velocity) = (true, false, [0.; 2]);
    p
}
fn formed(slot: usize, id: u16, bit: u32) -> Player {
    let mut p = wearing(&[(slot, id)]);
    p.body.may_2019 = bit;
    p
}
fn moving(p: &mut Player, grounded: bool, velocity: [f32; 2]) {
    (p.grounded, p.velocity) = (grounded, velocity);
}
/// The last sprite of the figure.
fn picture(p: &Player, ms: u64) -> (&'static str, [u32; 2]) {
    let list = whole(p, &State::default(), at(ms)).unwrap();
    (list.last().unwrap().asset, list.last().unwrap().cell)
}
/// The arms after two seconds in one pose, with the feet where they were for the recording.
fn settled(p: &mut Player, state: AnimationState, velocity: [f32; 2]) -> [f32; 2] {
    moving(p, state != AnimationState::Air, velocity);
    p.pose.state = state;
    for _ in 0..200 {
        p.pose.bob = [-0.5, 0.25];
        let before = p.pose.angles;
        arms(p, before, 0.01);
    }
    p.pose.angles
}
fn close(a: [f32; 2], b: [f32; 2]) {
    assert!(a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.1), "{a:?} is not {b:?}");
}

#[test]
fn ordinary_clothes_leave_the_avatar_alone() {
    let p = wearing(&[(SHOES, GROWFORMER), (CHEST, DIAMOND_DUST), (BACK, FOX_SPIRIT), (HAND, 10952)]);
    assert_eq!(form(&p), None);
    assert!(whole(&p, &State::default(), FIG).is_none());
    // The bits alone do nothing either.
    assert_eq!(form(&formed(SHOES, 0, DIAMOND_FORM | FOX_FORM | TONFA_FORM | DRAGON_FORM)), None);
}

#[test]
fn robots_share_their_cells_but_not_their_pace() {
    let mut p = wearing(&[(SHOES, GROWFORMER)]);
    p.state[1] = ROBOT_MODE;
    assert_eq!(picture(&p, 450), (ROBOT, [3, 0]));
    let mut winter = wearing(&[(HAND, 9176), (SHIRT, 9178), (PANTS, 9180), (SHOES, 9174), (BACK, 9172)]);
    assert_eq!(picture(&winter, 450), (WINTER_BOT, [2, 0]));
    for p in [&mut p, &mut winter] {
        moving(p, true, WALKING);
        assert_eq!(picture(p, 0).1, [0, 1]);
        moving(p, false, [0., -9.]);
        assert_eq!(picture(p, 0).1, [2, 3]);
        moving(p, false, [0., 9.]);
        assert_eq!(picture(p, 0).1, [3, 3]);
        p.pose.interact([0.; 2], false);
        assert_eq!(picture(p, 200).1, [1, 3]);
    }
    winter.clothing[BACK] = 0;
    assert_eq!(form(&winter), None);
}

#[test]
fn the_growformer_changes_for_nine_tenths_of_a_second() {
    let mut p = wearing(&[(SHOES, GROWFORMER)]);
    p.state[1] = ROBOT_MODE;
    let mut state = State::default();
    assert_eq!(state.update(&p, 0.1), Some("audio/transform.wav"));
    let shown = |p: &Player, state: &State| whole(p, state, FIG).map(|list| (list[0].asset, list[0].cell));
    assert_eq!(shown(&p, &state), Some((ROBOT_CHANGE, [0, 0])));
    assert_eq!(state.update(&p, 300.), None);
    assert_eq!(shown(&p, &state), Some((ROBOT_CHANGE, [2, 0])));
    state.update(&p, 601.);
    assert_eq!(shown(&p, &state), Some((ROBOT, [0, 0])));
    // Back again, from the last frame.
    p.state[1] = 0;
    assert!(state.update(&p, 0.1).is_some());
    assert_eq!(shown(&p, &state), Some((ROBOT_CHANGE, [3, 1])));
    // Taking the shoes off ends it at once.
    p.clothing[SHOES] = 0;
    assert_eq!(state.update(&p, 0.1), None);
    assert_eq!(shown(&p, &state), None);
}

#[test]
fn diamond_dust_poses() {
    let mut p = formed(CHEST, DIAMOND_DUST, DIAMOND_FORM);
    assert_eq!(picture(&p, 450), (DIAMOND, [3, 0]));
    assert_eq!(picture(&p, 13 * 150).1, [1, 1]);
    moving(&mut p, true, WALKING);
    assert_eq!(picture(&p, 5 * 150).1, [1, 2]);
    p.facing_left = true;
    let body = whole(&p, &State::default(), FIG).unwrap()[0];
    assert!(body.flipped);
    assert_eq!((body.anchor, body.alignment, body.size), ([100., 168.], 1, [64; 2]));
    // A ghost keeps its own figure.
    p.state[0] = 1 << 16;
    assert_eq!(form(&p), None);
}

#[test]
fn the_fox_has_a_tail_and_three_crystals() {
    let mut p = formed(BACK, FOX_SPIRIT, FOX_FORM);
    let list = whole(&p, &State::default(), at(100)).unwrap();
    assert_eq!(list.len(), 5);
    assert_eq!((list[0].asset, list[0].cell, list[0].anchor), (LARGE1, [1, 5], [84., 180.]));
    assert_eq!((list[1].asset, list[1].cell, list[1].anchor), (PARTICLES6, [1, 8], [104., 184.]));
    p.facing_left = true;
    moving(&mut p, false, [0., 5.]);
    let list = whole(&p, &State::default(), FIG).unwrap();
    assert_eq!((list[0].cell, list[0].anchor), ([2, 7], [116., 172.]));
    assert_eq!((list[1].cell, list[2].anchor), ([8, 8], [140., 188.]));

    // A punch fires a crystal, which fades in again.
    let mut state = State::default();
    assert!(state.update(&p, 1.).is_some());
    p.pose.interact([0.; 2], false);
    state.update(&p, 1.);
    state.update(&p, 500.);
    let alphas = |state: &State| whole(&p, state, FIG).unwrap()[2..].iter().map(|s| s.tint[3]).collect::<Vec<_>>();
    assert_eq!(alphas(&state), [255, 127, 255]);
    state.update(&p, 600.);
    assert_eq!(alphas(&state), [255; 3]);
}

#[test]
fn tonfas_and_masks_have_their_own_rows() {
    for (id, row) in [(10952, 0), (10954, 2), (10956, 4), (10958, 6), (10960, 8)] {
        let mut p = formed(HAND, id, TONFA_FORM);
        let rate = if id == 10960 { 200 } else { 100 };
        assert_eq!(picture(&p, 7 * rate), (TURTLES, [6, row]));
        moving(&mut p, false, [0., -5.]);
        assert_eq!(picture(&p, 0).1, [14, row]);
        p.pose.interact([0.; 2], false);
        assert_eq!(picture(&p, if id == 10960 { 150 } else { 300 }).1, [2, row + 1]);
    }
    for (id, kind) in [(11506, 0), (11508, 1)] {
        let mut p = formed(FACE, id, DRAGON_FORM);
        assert_eq!(picture(&p, 11 * 200), (TURTLES, [10, 12 + kind]));
        moving(&mut p, true, WALKING);
        assert_eq!(picture(&p, 200).1, [4, 10 + kind]);
    }
}

#[test]
fn a_mask_hides_its_wearer_first_and_then_glows() {
    let p = formed(FACE, 11506, DRAGON_FORM);
    let mut state = State::default();
    state.update(&p, 1.);
    assert_eq!(whole(&p, &state, FIG), Some(vec![]));
    state.update(&p, 800.);
    assert_eq!(whole(&p, &state, FIG).unwrap().len(), 1);
    state.update(&p, 3000.);
    let list = whole(&p, &state, FIG).unwrap();
    assert_eq!((list[1].cell, list[1].tint), ([1, 10], [255; 4]));
    assert_eq!((glow(1000.), glow(2250.), glow(6750.)), (0., 0.5, 0.5));
}

#[test]
fn the_pirate_ship_surrounds_its_wearer() {
    let mut p = formed(SHOES, PIRATE_SHIP, SHIP_FORM);
    let draw = |p: &Player, list: &str| layers(list, p, &State::default(), at(200));
    let behind = draw(&p, "RenderBehind");
    assert_eq!((behind[0].cell, behind[0].anchor), ([14, 13], [116., 188.]));
    assert_eq!((behind[1].cell, behind[1].anchor), ([5, 6], [84., 202.]));
    let front = draw(&p, "RenderInFront");
    assert_eq!((front[0].cell, front[1].cell), ([5, 7], [14, 12]));
    assert!(replaces(&p, SHOES) && !replaces(&p, BACK));
    close([lift(&p, 0), lift(&p, 250)], [-5., -3.]);
    p.extra.seat.sitting = true;
    assert!(!pirate_ship(&p) && draw(&p, "RenderBehind").is_empty());
    p.extra.seat.sitting = false;
    p.clothing[FACE] = 4260;
    assert!(!pirate_ship(&p));
    assert_eq!(lift(&p, 0), 0.);
}

#[test]
fn nightking_capes_fold_after_two_seconds() {
    let mut p = wearing(&[(BACK, 8580)]);
    p.pose.state = AnimationState::Idle;
    let mut state = State::default();
    let cells = |p: &Player, state: &State| {
        ["RenderBackpack", "RenderFrontpack"].map(|list| layers(list, p, state, FIG).first().map(|s| s.cell))
    };
    state.update(&p, 1990.);
    assert_eq!(cells(&p, &state), [Some([0, 4]), None]);
    assert!(!hides_arms(&p, &state));
    state.update(&p, 20.);
    assert_eq!(cells(&p, &state), [Some([6, 4]), Some([4, 4])]);
    assert!(hides_arms(&p, &state));
    state.update(&p, 200.);
    assert_eq!(cells(&p, &state), [Some([6, 4]), Some([5, 4])]);
    moving(&mut p, true, WALKING);
    state.update(&p, 20.);
    assert_eq!(cells(&p, &state), [None, None]);
    assert!(!hides_arms(&p, &state));
}

#[test]
fn the_cape_flaps_once() {
    let mut p = wearing(&[(BACK, 8576)]);
    p.pose.state = AnimationState::Idle;
    p.pending_sounds.clear();
    for _ in 0..400 {
        update(&mut p, [0.; 2], 0.01);
    }
    assert_eq!(p.pending_sounds.iter().filter(|s| s.as_ref() == "audio/wing_flap.wav").count(), 1);
}

#[test]
fn the_stealth_box_rises_when_it_moves() {
    let mut p = wearing(&[(SHIRT, STEALTH_DEVICE)]);
    assert!(stealth(&p));
    assert_eq!((stealth_box(&p, FIG).cell, stealth_box(&p, FIG).anchor), ([9, 22], [100., 188.]));
    moving(&mut p, true, WALKING);
    assert_eq!(stealth_box(&p, FIG).anchor, [100., 186.]);
    p.extra.seat.sitting = true;
    assert!(!stealth(&p));
}

#[test]
fn the_leopard_tail_sways() {
    let mut p = wearing(&[(BACK, LEOPARD_TAIL)]);
    p.net_id = 0;
    let tail = |p: &Player, ms| layers("RenderBackpack", p, &State::default(), at(ms))[0];
    assert!(replaces(&p, BACK));
    assert_eq!((tail(&p, 600).cell, tail(&p, 600).anchor), ([3, 3], [84., 208.]));
    assert_eq!(tail(&p, 800).cell, [0, 3]);
    p.facing_left = true;
    assert_eq!(tail(&p, 0).anchor, [116., 208.]);
}

/// The recorded angles of one item of each group.
#[test]
fn arms_of_riders() {
    use AnimationState::{Air, Idle, Walk};
    for (slot, id, walk, idle) in [
        (SHOES, 766, [330., 300.], None),
        (SHOES, 12050, [330., 300.], None),
        (SHOES, 592, [320., 320.], Some([320., 320.])),
        // Its feet are held still, which moves the arms.
        (SHOES, 14068, [325., 325.], Some([320., 320.])),
        (SHOES, 1496, [315., 45.], None),
        (SHOES, 7432, [270., 20.], None),
        (SHOES, 6376, [330., 300.], Some([350., 310.])),
        (SHOES, 6982, [345., 345.], None),
        (SHOES, 10878, [274., 45.], Some([274., 0.])),
        (HAND, 8432, [330., 5.], Some([330., 5.])),
        (HAND, 11240, [330., 340.], Some([330., 340.])),
        (HAND, 2890, [335., 270.], Some([335., 270.])),
        (BACK, 12848, [315., 45.], None),
        (HAT, 9454, [275., 277.5], None),
    ] {
        let mut p = wearing(&[(slot, id)]);
        p.pose.clock = 0;
        close(settled(&mut p, Walk, WALKING), walk);
        p.pose.angles = [7.; 2];
        close(settled(&mut p, Idle, [0.; 2]), idle.unwrap_or([7.; 2]));
    }
    let mut gun = wearing(&[(HAND, 7406), (SHOES, 766)]);
    close(settled(&mut gun, Air, [0., 300.]), [330., 5.]);
    let mut ghost = wearing(&[(SHOES, 766)]);
    ghost.state[0] = 1 << 16;
    close(settled(&mut ghost, Walk, WALKING), [275., 277.5]);
}

#[test]
fn arms_keep_the_ordinary_pose_otherwise() {
    let mut p = wearing(&[(SHOES, 40)]);
    p.pose.angles = [12., 34.];
    close(settled(&mut p, AnimationState::Walk, WALKING), [12., 34.]);
    // Neither a seat nor a punch is overridden.
    p = wearing(&[(SHOES, 766)]);
    p.pose.angles = [12., 34.];
    p.extra.seat.sitting = true;
    close(settled(&mut p, AnimationState::Walk, WALKING), [12., 34.]);
    p.extra.seat.sitting = false;
    p.pose.interact([0.; 2], false);
    close(settled(&mut p, AnimationState::Walk, WALKING), [12., 34.]);
}

#[test]
fn gliding_shoes_hold_the_feet_still() {
    let mut p = wearing(&[(SHOES, 11306)]);
    moving(&mut p, true, WALKING);
    p.pose.state = AnimationState::Walk;
    p.pose.bob = [-1., 0.5];
    arms(&mut p, [0.; 2], 0.01);
    assert_eq!(p.pose.bob, [0.; 2]);
    p.pose.state = AnimationState::Air;
    p.pose.bob = [-1., 0.5];
    arms(&mut p, [0.; 2], 0.01);
    assert_eq!(p.pose.bob, [-1., 0.5]);
}

#[test]
fn a_hero_and_a_dragon_change_in_a_burst() {
    for (slot, item, bit, kinds) in
        [(HAND, 10960, TONFA_FORM, &[0x336, 0x3eb, 0x3f1][..]), (FACE, 11506, DRAGON_FORM, &[0x421][..])]
    {
        let mut p = wearing(&[(slot, item)]);
        let sent = |p: &mut Player| {
            update(p, [0.; 2], 0.02);
            std::mem::take(&mut p.v2).once.iter().map(|e| e.kind).collect::<Vec<_>>()
        };
        assert!(sent(&mut p).is_empty());
        p.body.may_2019 = bit;
        assert_eq!(sent(&mut p), kinds);
        assert!(sent(&mut p).is_empty());
        p.body.may_2019 = 0;
        assert_eq!(sent(&mut p), kinds, "and back");
    }
}
