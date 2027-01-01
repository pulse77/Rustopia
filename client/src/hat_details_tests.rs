// SPDX-License-Identifier: MIT
use super::*;

fn wearer(hat: u16) -> Player {
    let (_, _, mut player) = crate::avatar::tests::scene();
    player.clothing = [0; 9];
    player.clothing[HAT] = hat;
    player.velocity = [0.; 2];
    player
}
const FIG: Figure = Figure { center: 100., bottom: 200., tint: [255; 4], shadow: false, ms: 750 };

#[test]
fn pom_poms_trail_behind_the_movement() {
    let mut p = wearer(0xa22);
    for (velocity, pom) in [([250., 0.], 9.), ([0.; 2], 3.), ([-250., 0.], 359.), ([0., 300.], 329.)] {
        p.velocity = velocity;
        update(&mut p, 0.02);
        assert!((p.hanging.pom - pom).abs() < 0.01, "{velocity:?}: {}", p.hanging.pom);
    }
    let item = crate::hazards::tests::database(6000).records.remove(0);
    let poms = over_hat(&p, &item, FIG, [0.; 2]);
    assert_eq!(poms.iter().map(|s| (s.cell[0], s.anchor[0])).collect::<Vec<_>>(), [
        (0, 88.), (1, 93.), (2, 98.), (3, 103.), (4, 108.), (0, 113.)
    ]);
    assert!(poms.iter().all(|s| s.anchor[1] == 170. && s.angle == p.hanging.pom && s.size == [4, 8]));
    p.facing_left = true;
    assert_eq!(over_hat(&p, &item, FIG, [0.; 2])[0].anchor[0], 113.);
}

#[test]
fn a_carrot_swings_while_its_wearer_walks() {
    let mut p = wearer(CARROT_ON_A_STICK);
    p.pose.state = AnimationState::Walk;
    p.velocity[0] = 100.;
    p.pose.clock = 5000;
    update(&mut p, 0.02);
    assert!(p.hanging.carrot.abs() < 0.01);
    p.pose.clock = 5250;
    update(&mut p, 0.02);
    assert!((p.hanging.carrot + 20.).abs() < 0.01, "{}", p.hanging.carrot);
    let carrot = behind_hat(&p, FIG).unwrap();
    assert_eq!((carrot.anchor, carrot.cell, carrot.angle), ([123., 160.], [10, 14], p.hanging.carrot));
    assert_eq!(hat(&p), (8., 0));
    p.pose.state = AnimationState::Idle;
    p.velocity = [0.; 2];
    update(&mut p, 0.02);
    assert_eq!((p.hanging.carrot, p.hanging.swings_since), (0., None));
}

#[test]
fn three_hats_change_and_a_comet_swings() {
    let mut p = wearer(7126);
    assert_eq!(hat(&p).1, 1);
    p.facing_left = true;
    assert_eq!(hat(&p).1, 0);
    p.clothing[HAT] = 2418;
    (p.pose.body_frame, p.pose.blink) = (0, 0.);
    assert_eq!(hat(&p).1, 0);
    p.pose.blink = 1.;
    assert_eq!(hat(&p).1, 1);
    p.clothing[HAT] = COMET_BEANIE;
    let mut item = crate::hazards::tests::database(6000).records.remove(0);
    (item.texture, item.texture_x, item.texture_y) = (b"player_hair.rttex".to_vec(), 6, 5);
    let tail = over_hat(&p, &item, FIG, [100., 184.]);
    assert_eq!((tail[0].cell, tail[0].pivot, tail[0].angle), ([7, 5], [0., -24.], 30.));
}

#[test]
fn some_items_are_held_out_in_front() {
    let mut p = wearer(0);
    p.pose.angles = [0.; 2];
    before_pose(&mut p);
    assert_eq!(p.pose.angles, [0.; 2]);
    p.clothing[HAND] = 9238;
    before_pose(&mut p);
    assert_eq!(p.pose.angles, [0., 270.]);
}

#[test]
fn instruments_hang_at_the_hand() {
    let mut p = wearer(0);
    p.clothing[HAND] = 1710;
    let close = |a: Option<([f32; 2], f32)>, at: [f32; 2], angle: f32| {
        let (point, turned) = a.unwrap();
        assert!((point[0] - at[0]).abs() < 0.01 && (point[1] - at[1]).abs() < 0.01, "{point:?}");
        assert_eq!(turned, angle);
    };
    close(instrument(&p, [93., 186.], 200., 0.), [99., 188.], 0.);
    close(instrument(&p, [93., 186.], 200., 90.), [93., 194.], 90.);
    p.facing_left = true;
    close(instrument(&p, [107., 186.], 200., 0.), [101., 188.], 0.);
    // The same turn, mirrored.
    close(instrument(&p, [107., 186.], 200., -90.), [107., 194.], -90.);
    p.clothing[HAND] = BAGPIPES;
    close(instrument(&p, [107., 186.], 200., 45.), [103., 180.], 0.);
    p.clothing[HAND] = 4644;
    assert!(instrument(&p, [107., 186.], 200., 0.).is_none());
    p.clothing[HAND] = 1712;
    p.extra.seat.sitting = true;
    before_pose(&mut p);
    assert_eq!(p.pose.angles[1], 330.);
}
