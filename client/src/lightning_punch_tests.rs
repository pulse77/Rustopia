// SPDX-License-Identifier: MIT
use super::*;
use crate::particles::Hold;

/// A player at (1000, 500), bottom centre, looking right.
fn player() -> Player {
    let mut p = crate::avatar::tests::scene().2;
    (p.size, p.position, p.facing_left) = ([20., 30.], [990., 470.], false);
    (p.velocity, p.clothing, p.state, p.net_id) = ([0.; 2], [0; 9], [0; 2], 7);
    p
}
const TARGET: [f32; 2] = [1064., 480.];

fn strike(kind: u8, p: &Player) -> Vec<Shot> {
    burn(kind, p, TARGET, 0.1, &mut Rand::seeded(1)).expect("a lightning weapon").0
}
fn kinds(shots: &[Shot]) -> Vec<i32> {
    shots.iter().map(|s| s.kind).collect()
}
fn close(a: [f32; 2], b: [f32; 2]) -> bool {
    length(a, b) < 0.01
}

#[test]
fn every_weapon_has_its_own_lightning() {
    let p = player();
    for (kind, expected) in [
        (47, vec![0x8b, 0x8c]),
        (49, vec![0x47]),
        (131, vec![0x8b, 0x8c]),
        (135, vec![0x14a, 0x14b, 0x14a, 0x14b]),
        (148, vec![0x147, 0x148]),
        (150, vec![0x16b, 0x16c]),
    ] {
        assert_eq!(kinds(&strike(kind, &p)), expected, "{kind}");
    }
    assert!(burn(17, &p, TARGET, 0.1, &mut Rand::seeded(1)).is_none());
}

#[test]
fn lightning_leaves_the_weapon() {
    let mut p = player();
    let spear = strike(47, &p);
    assert!(close(spear[0].at, [1001., 480.]) && close(spear[1].at, [1005., 480.]));
    assert_eq!((spear[0].add.hit, spear[1].add.value), (7, 1.));
    assert!((spear[0].add.value - 59.).abs() < 18.);
    assert!(close(strike(131, &p)[1].at, [1010., 480.]));
    assert!(close(strike(148, &p)[1].at, [1005., 487.]));
    assert!(close(strike(150, &p)[0].at, [1039., 461.]));
    p.facing_left = true;
    assert!(close(strike(47, &p)[0].at, [999., 480.]));
}

#[test]
fn the_doom_staff_waits_and_a_sitting_spirit_does_not_fire() {
    let mut p = player();
    let early = burn(150, &p, TARGET, 0.02, &mut Rand::seeded(1)).unwrap();
    assert!(early.0.is_empty());
    p.extra.seat.sitting = true;
    assert!(strike(135, &p).is_empty());
}

fn particle(kind: i32, value: f32) -> Particle {
    let mut all = crate::particles::Particles::default();
    // Any type will do: only its fields are wanted.
    assert!(all.add(0xa, [100., 200.], Add::default()));
    let mut p = all.iter().next().unwrap().clone();
    (p.kind, p.vel, p.angle, p.value, p.frame, p.hit) = (kind, [0.; 2], 0., value, 0, 7);
    assert!(init(&mut p, Add { angle: 0., value, value2: 0., hit: 7 }, &mut Rand::seeded(3)));
    p
}
fn tick(p: &mut Particle, item: u16) -> Option<bool> {
    let hold = move |id: i32| (id == 7).then_some(Hold { item, ..Hold::default() });
    let scene = Scene {
        player: &|_| None,
        hold: &hold,
        offset: &|_| [0.; 2],
        solid: &|_| false,
        camera: [512., 384.],
    };
    p.life -= 0.01;
    update(p, 0.01, &scene, &mut Rand::seeded(5))
}

#[test]
fn every_particle_is_drawn_and_ends() {
    let all: Vec<_> = (0..0x200).filter(|&k| known(k)).collect();
    assert_eq!(all.len(), 9);
    for kind in all {
        let mut p = particle(kind, 1.);
        assert_eq!(tick(&mut p, 0), Some(true));
        assert!(part(&p).is_some_and(|part| part.size[0] > 0.), "{kind:#x}");
        assert!((0..100).any(|_| tick(&mut p, 0) == Some(false)), "{kind:#x} never ends");
    }
    let mut other = particle(RED_BALL, 1.);
    other.kind = 1;
    assert!(tick(&mut other, 0).is_none() && part(&other).is_none());
}

#[test]
fn a_beam_reaches_its_target() {
    let shown = part(&particle(SPIRIT_BEAM, 64.)).unwrap();
    assert_eq!((shown.size, shown.at), ([2., 1.], [132., 200.]));
}

#[test]
fn weapons_recolour_red_lightning() {
    for (item, beam, ball) in [(0, [7, 7], [11, 7]), (5276, [7, 14], [8, 14]), (8944, [7, 14], [11, 7])] {
        for (kind, cell) in [(RED_BEAM, beam), (RED_BALL, ball)] {
            let mut p = particle(kind, 1.);
            tick(&mut p, item);
            assert_eq!(part(&p).unwrap().cell, cell, "{item}");
        }
    }
}

#[test]
fn shoulder_items_fire_every_tenth_of_a_second() {
    let mut p = player();
    let shots = |p: &Player, kind, elapsed| shoulder_shots(kind, p, TARGET, elapsed, 0.016, &mut Rand::seeded(1));
    assert!(shots(&p, 0, 0.).is_empty());
    p.clothing[CHEST] = 4590;
    assert_eq!(kinds(&shots(&p, 0, 0.)), [0x5e]);
    assert!(shots(&p, 0, 0.05).is_empty());
    assert_eq!(shots(&p, 0, 0.105)[0].at, [1004., 460.]);
    assert!(shots(&p, 18, 0.).is_empty());
    p.clothing[CHEST] = 6260;
    let shot = shots(&p, 3, 0.);
    assert_eq!((shot[0].kind, shot[0].at), (0xf2, [1004., 488.]));
    p.pose.interact(TARGET, false);
    assert_eq!(kinds(&plain_shots(&p, &mut Rand::seeded(1), 0.016)), [0xf2]);
}

#[test]
fn clothes_replace_the_punch_type() {
    let mut p = player();
    assert_eq!(punch_type(&p, 17), 17);
    p.clothing[SHOES] = 9136;
    p.clothing[HAND] = 10288;
    assert_eq!(punch_type(&p, 17), 139);
    assert_eq!(punch_type(&p, 3), 3);
    p.clothing[SHOES] = 9138;
    assert_eq!(punch_type(&p, 17), 140);
    p.clothing[HAT] = 10232;
    assert_eq!(punch_type(&p, 17), 41);
    p.extra.seat.sitting = true;
    p.clothing[HAT] = 0;
    assert_eq!(punch_type(&p, 139), 0);
}

#[test]
fn flags_have_the_last_word() {
    let mut p = player();
    p.clothing[HAND] = 0x2acc;
    assert_eq!(late_type(&p, 5), 5);
    p.body.may_2019 = 1 << 18;
    assert_eq!(late_type(&p, 5), 213);
    p.body.may_2019 |= 1 << 19;
    assert_eq!(late_type(&p, 5), 245);
    p.body.may_2019 = 1 << 7;
    assert_eq!(late_type(&p, 5), 0);
}

#[test]
fn arms_hold_a_spear_and_eyes_lower_the_arm() {
    let mut arm = [270., 145.];
    assert!(arms(&mut arm, 47, &[0; 9], 0.1));
    assert_eq!(arm, [270., 145.]);
    assert!(!arms(&mut arm, 87, &[0; 9], 0.1));
    let mut looks = [0; 9];
    looks[FACE] = 8354;
    let mut arm = [0., 60.];
    assert!(arms(&mut arm, 87, &looks, 1.));
    assert_eq!(arm[1].rem_euclid(360.), 0.);
}

#[test]
fn missiles_press_the_feet_down_and_let_go() {
    let (mut bob, mut targets) = ([0.; 2], [0.; 2]);
    assert!(!missile_feet(3, 0., &mut bob, &mut targets, 0.01));
    assert!(missile_feet(98, 0., &mut bob, &mut targets, 0.01));
    assert_eq!((bob, targets), ([1.; 2], [2.; 2]));
    missile_feet(98, 0.21, &mut bob, &mut targets, 0.001);
    assert!((bob[0] - 0.4).abs() < 0.001);
    missile_feet(98, 0.26, &mut bob, &mut targets, 0.001);
    assert_eq!((bob, targets), ([0.; 2], [0.; 2]));
}

#[test]
fn stones_float_beside_the_hand_and_pulse() {
    let mut p = player();
    p.pose.angles = [0.; 2];
    let db = crate::hazards::tests::database(crate::hazards::LASER_GRID as u32 + 1);
    let mut item = db.records[0].clone();
    assert!(stones(&p, &item, [0.; 2], [255; 4], 0).is_none());
    (item.id, item.visual_effect, item.audio_volume) = (9356, 19, 1000);
    (item.texture_x, item.texture_y) = (0, 18);
    let right = stones(&p, &item, [0.; 2], [255; 4], 0).unwrap();
    assert_eq!((right.len(), right[0].cell, right[1].cell), (2, [0, 18], [1, 18]));
    // The arm hangs down: 6 and 8 px below, 4 px to the front, 14 px aside.
    assert!(close(right[0].anchor, [18., 13.]), "{:?}", right[0].anchor);
    p.facing_left = true;
    let left = stones(&p, &item, [0.; 2], [255; 4], 0).unwrap();
    assert!(close(left[0].anchor, [-24., 13.]), "{:?}", left[0].anchor);
    item.id = 3124;
    item.visual_effect = 0;
    assert_eq!(stones(&p, &item, [0.; 2], [255; 4], 0).unwrap().len(), 1);
}

#[test]
fn riders_sit_above_their_vehicle() {
    let mut p = player();
    for (shoes, up, down) in [(0, 0., 0.), (6376, -3., 0.), (8958, 0., 2.), (8898, -2., 0.), (7384, -6., 0.)] {
        p.clothing[SHOES] = shoes;
        assert_eq!((rider_lift(&p), rider_shoes(&p)), (up, down), "{shoes}");
    }
    p.clothing[PANTS] = 0xd88;
    assert_eq!(rider_lift(&p), 0.);
    p.clothing[SHOES] = 6376;
    p.state[0] |= 1 << 16;
    assert_eq!(rider_lift(&p), 0.);
}
