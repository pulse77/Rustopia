// SPDX-License-Identifier: MIT
use super::*;
use Step::{BareFeet, Shoes, Trousers as Legs};
use Trousers::{Astride, Deep, Seated, Worn};

fn rider(shoes: u16) -> Player {
    let mut p = crate::avatar::tests::scene().2;
    (p.clothing, p.velocity, p.state) = ([0; 9], [0.; 2], [0; 2]);
    (p.clothing[SHOES], p.grounded, p.facing_left) = (shoes, true, false);
    p.pose.bob = [0.; 2];
    p
}
fn places(shoes: u16, feet: [f32; 2]) -> [[f32; 2]; 2] {
    let mut p = rider(shoes);
    p.pose.bob = feet;
    super::shoes(&p, 200, feet, 0).map(|half| half.at)
}

#[test]
fn ordinary_shoes_follow_the_feet() {
    let half = |y| Half { column: 0, at: [0., y] };
    assert_eq!(super::shoes(&rider(48), 200, [-2., 1.], 0), [half(-2.), half(1.)]);
    assert_eq!(steps(&rider(48), false), None);
    assert_eq!((lift(&rider(48)), legless(&rider(48)), no_legs(&rider(48))), (0., false, false));
}

#[test]
fn boards_and_cars_do_not_follow_the_feet() {
    for feet in [[0., 0.], [-2., 1.]] {
        assert_eq!(places(1740, feet), [[0., 3.]; 2], "hoverboard");
        assert_eq!(places(4990, feet), [[0., 4.]; 2], "skateboard");
        assert_eq!(places(766, feet), [[0., -1.]; 2], "car");
        assert_eq!(places(2048, feet), [[0., 3.]; 2], "comet");
    }
}

#[test]
fn wide_mounts_lie_half_ahead_and_half_behind() {
    assert_eq!(places(4960, [0.; 2]), [[16., 7.], [-16., 7.]]);
    assert_eq!(places(7384, [0.; 2]), [[16., 6.], [-16., 6.]]);
    assert_eq!(places(6194, [0.; 2]), [[16., 6.], [-16., 6.]]);
    assert_eq!(places(8952, [0.; 2]), [[16., 4.], [-16., 4.]]);
}

#[test]
fn horses_gallop_and_carry_the_rider_along() {
    let mut p = rider(592);
    p.pose.bob = [-2., 0.];
    assert_eq!(lift(&p), -2.5);
    let [near, far] = super::shoes(&p, 200, p.pose.bob, 0);
    // Half the foot, and back down by what `lift` took away and half a pixel.
    assert_eq!((near.column, near.at, far.column, far.at), (1, [0., 2.], 1, [0., 3.]));
    p.state[0] |= 1 << 16;
    assert_eq!((lift(&p), steps(&p, false)), (0., None));
}

#[test]
fn riders_sit_above_their_vehicle() {
    for (shoes, up) in [(0, 0.), (6376, -3.), (8958, 0.), (8898, -2.), (GROWFORMER, -6.), (8952, -4.), (766, 1.)] {
        assert_eq!(lift(&rider(shoes)), up, "{shoes}");
    }
    let mut p = rider(GROWFORMER);
    p.clothing[PANTS] = TAIL;
    assert_eq!(lift(&p), 0.);
}

#[test]
fn trousers_and_mount_are_drawn_in_the_order_of_the_mount() {
    let order = |shoes, front| steps(&rider(shoes), front).unwrap();
    assert_eq!(order(592, false), [vec![], vec![Shoes, Legs(Astride(0), 0.)]]);
    assert_eq!(order(592, true), [vec![], vec![Legs(Astride(0), 0.), Shoes]]);
    assert_eq!(order(766, false), [vec![], vec![Shoes]]);
    assert_eq!(order(1740, false), [vec![Shoes, Legs(Worn, 0.)], vec![]]);
    assert_eq!(order(3230, false), [vec![Shoes], vec![]]);
    assert_eq!(order(9650, false)[0], [Shoes, BareFeet, Legs(Worn, 0.)]);
    assert_eq!(order(2048, false)[1], [Legs(Seated([2, 1]), 0.), Shoes, Legs(Astride(1), 1.)]);
    assert_eq!(order(3788, false)[1], [Legs(Seated([3, 1]), 1.), Shoes]);
    assert_eq!(order(10248, false)[1], [Shoes, Legs(Deep([2, 0]), 0.)]);
    // Motorcycles are in `look_changes`.
    assert_eq!(steps(&rider(1950), false), None);
}

#[test]
fn legs_vanish_inside_cars_but_not_on_boards() {
    let legs = |shoes| (legless(&rider(shoes)), no_legs(&rider(shoes)));
    assert_eq!(legs(766), (true, true));
    assert_eq!(legs(592), (true, true));
    assert_eq!(legs(1740), (false, false));
    assert_eq!(legs(2574), (false, true));
    assert_eq!(leg_stretch(&rider(1740)), 1.);
}

#[test]
fn a_sleigh_has_six_reindeer_on_reins() {
    let mut db = crate::avatar::tests::scene().1;
    let blank = db.records[0].clone();
    db.records = (0..11500).map(|id| ItemInfo { id, texture: b"a.rttex".to_vec(), ..blank.clone() }).collect();
    let fig = Figure { center: 100., bottom: 200., tint: [255; 4], ms: 0, shadow: false };
    let parts = |p: &Player| carriage_parts(p, &db, fig, [255; 4], [0.; 2]);
    let mut p = rider(5422);
    let all = parts(&p).unwrap();
    let reins: Vec<_> = all.iter().filter_map(|part| match part { Part::Rein { from, to, .. } => Some((*from, *to)), _ => None }).collect();
    let pictures: Vec<_> = all.iter().filter_map(|part| match part { Part::Picture(s) => Some(s.anchor), _ => None }).collect();
    assert_eq!((reins.len(), pictures.len()), (6, 8));
    assert_eq!(pictures[..3], [[124., 200.], [130., 200.], [148., 200.]]);
    assert_eq!(pictures[6..], [[100., 200.]; 2]);
    assert_eq!(reins[0], ([132., 186.], [108., 186.]));
    assert_eq!(reins[1].1, reins[0].0);
    p.facing_left = true;
    let Part::Picture(first) = &parts(&p).unwrap()[0] else { panic!() };
    assert_eq!((first.anchor, first.flipped), ([76., 200.], true));
    assert_eq!(parts(&rider(592)), None);
    // Two sea horses ahead of both halves of the chariot and their glow; the reins start at the
    // wearer. The sledge has two dogs, two feet and itself.
    let count = |id| {
        let all = parts(&rider(id)).unwrap();
        let reins = all.iter().filter(|part| matches!(part, Part::Rein { .. })).count();
        (reins, all.len() - reins)
    };
    assert_eq!((count(11012), count(11456).0), ((2, 6), count(11456).0));
    let all = parts(&rider(11012)).unwrap();
    let first = all.iter().find_map(|part| match part { Part::Rein { to, .. } => Some(*to), _ => None });
    assert_eq!(first, Some([100., 191.]));
    assert_eq!(carriage_lift(&rider(7908)), -9.);
}

#[test]
fn steeds_pull_chariots() {
    let pair = steeds(&rider(4168), [0.; 2], 0);
    assert_eq!(pair.iter().map(|s| (s.item, s.dark)).collect::<Vec<_>>(), [(1178, true), (1178, false)]);
    assert!(pair[1].halves[0].at[0] > pair[0].halves[0].at[0]);
    assert_eq!(steeds(&rider(5022), [0.; 2], 0).len(), 1);
    assert!(steeds(&rider(592), [0.; 2], 0).is_empty());
}

#[test]
fn what_flies_is_lifted() {
    let up = |id| lift(&rider(id));
    assert_eq!([2048, 4960, 4990, 7518, 1740, 7100, 766].map(up), [-3., -3., -3., -3., -4., -7.5, 1.]);
    // The lamp has its own five as well.
    assert_eq!(up(8288), -8.);
    // These are lifted by `hover` or their class.
    assert_eq!([1496, 9134, 9648].map(up), [0.; 3]);
}

#[test]
fn a_jet_ski_pulls_its_wearer_on_a_rope() {
    let fig = Figure { center: 100., bottom: 200., tint: [255; 4], ms: 0, shadow: false };
    let mut p = rider(10390);
    (p.grounded, p.velocity) = (true, [0.; 2]);
    let [ski, rope] = towed(&p, fig).unwrap();
    assert_eq!((ski.anchor, ski.cell, rope.angle), ([148., 184.], [12, 5], 3.));
    assert!((rope.anchor[0] - 134.37).abs() < 0.1 && (rope.anchor[1] - 187.17).abs() < 0.1, "{:?}", rope.anchor);
    p.facing_left = true;
    assert_eq!(towed(&p, fig).unwrap().map(|s| s.flipped), [true; 2]);
    assert_eq!(towed(&p, fig).unwrap()[0].anchor[0], 52.);
    assert!(towed(&rider(592), fig).is_none());
}

#[test]
fn a_skateboard_is_in_the_hand_during_a_jump() {
    let mut p = rider(14024);
    p.pose.state = AnimationState::Idle;
    assert!(!holds_board(&p));
    assert_eq!(shoes(&p, 200, [0.; 2], 0)[0].at[1], 6.);
    p.pose.state = AnimationState::Air;
    assert!(holds_board(&p));
    assert_eq!(shoes(&p, 200, [0.; 2], 0)[0].column, 1);
}
