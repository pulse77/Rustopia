// SPDX-License-Identifier: MIT
use super::*;
use crate::clothing::hands::arm_angles;

fn wearing(items: &[(usize, u16)]) -> Player {
    let mut p = crate::avatar::tests::scene().2;
    (p.clothing, p.grounded, p.facing_left, p.velocity) = ([0; 9], true, false, [0.; 2]);
    (p.pose.interaction, p.pose.state) = (None, AnimationState::Idle);
    for &(slot, id) in items {
        p.clothing[slot] = id;
    }
    p.pose.angles = [20., 20.];
    (p.pose.bob, p.pose.targets) = ([-1.; 2], [-2., 1.]);
    p
}
fn held(items: &[(usize, u16)], change: impl Fn(&mut Player)) -> ([f32; 2], [f32; 2]) {
    let mut p = wearing(items);
    change(&mut p);
    update(&mut p, 0.016);
    (arm_angles(&p, p.pose.angles).map(|a| a.rem_euclid(360.)), p.pose.bob)
}
fn walk(p: &mut Player) {
    (p.pose.state, p.velocity) = (AnimationState::Walk, [200., 0.]);
}
fn rise(p: &mut Player) {
    (p.pose.state, p.velocity, p.grounded) = (AnimationState::Air, [0., -100.], false);
}
fn fall(p: &mut Player) {
    (p.pose.state, p.velocity, p.grounded) = (AnimationState::Air, [0., 100.], false);
}
fn punch(kind: u8) -> impl Fn(&mut Player) {
    move |p| {
        p.extra.punch_type = kind;
        p.pose.interact([200., 10.], false);
        p.pose.interaction.as_mut().unwrap().weapon.kind = kind;
    }
}
fn build(p: &mut Player) {
    p.pose.interact([200., 10.], true);
}
const FREE: [f32; 2] = [20.; 2];

#[test]
fn held_items_keep_the_arms_where_their_class_has_them() {
    for (id, arms) in [
        (11872, [20., 0.]),
        (11786, [20., 0.]),
        (13934, [20., 270.]),
        (11326, [0., 290.]),
        (10724, [20., 290.]),
        (12024, [330., 330.]),
        (11358, [20., 305.]),
        (10626, [330., 5.]),
        (11298, [20., 270.]),
        (14092, [270., 20.]),
        (12246, [270., 20.]),
        (13936, [270., 270.]),
        (14144, [315., 45.]),
        (11248, [20., 315.]),
        (13368, [20., 270.]),
        (14072, [287., 20.]),
        (13412, [210., 20.]),
        (13828, [200., 20.]),
        // At rest these three leave the arms to the pose.
        (14220, FREE),
        (12342, FREE),
        (13114, FREE),
        (9116, FREE),
    ] {
        assert_eq!(held(&[(HAND, id)], |_| ()).0, arms, "{id}");
    }
    assert_eq!(held(&[(HAND, 14220)], walk).0, [0., 340.]);
    for id in [14092, 12248] {
        assert_eq!(held(&[(HAND, id)], rise).0, [230., 20.]);
    }
    assert_eq!(held(&[(HAND, 10626)], rise).0, FREE);
    assert_eq!(held(&[(HAND, 13934)], rise).0, FREE);
}

#[test]
fn punching_and_building_free_the_arms_that_need_it() {
    for id in [10626, 14144, 14072] {
        assert_eq!(held(&[(HAND, id)], build).0, FREE, "{id}");
    }
    assert_eq!(held(&[(HAND, 12024)], build).0, [20., 330.]);
    assert_eq!(held(&[(HAND, 13936)], build).0, [20., 270.]);
    assert_eq!(held(&[(HAND, 13828)], build).0, [200., 20.]);
    assert_eq!(held(&[(HAND, 11326)], build).0, [20., 290.]);
    assert_eq!(held(&[(HAND, 11326)], punch(111)).0, [270., 290.]);
    assert_eq!(held(&[(HAND, 13114)], punch(237)).0, [20., 270.]);
    assert_eq!(held(&[(HAND, 10724)], punch(0)).0, [270., 250.]);
    assert_eq!(held(&[(HAND, 11298)], punch(111)).0, FREE);
    // The Mageblade turns by 1200 degrees in each of the two drawings a second.
    let (arms, _) = held(&[(HAND, 12342)], punch(0));
    assert_eq!(arms, [0., 20.]);
}

#[test]
fn a_bow_is_aimed_five_times_a_second_and_drawn_in_between() {
    let mut p = wearing(&[(HAND, 10670)]);
    update(&mut p, 0.016);
    punch(111)(&mut p);
    update(&mut p, 0.016);
    let aim = p.pose.angles;
    assert!(aim[0] == aim[1] && aim != FREE);
    update(&mut p, 0.1);
    assert!(p.pose.angles[0] != aim[0] && p.pose.angles[1] == aim[1]);
    update(&mut p, 0.1);
    update(&mut p, 0.016);
    assert_eq!(p.pose.angles[0], p.pose.angles[1]);
    // The Mystic Bow leaves the back arm where it was.
    let (arms, _) = held(&[(HAND, 11440)], |p| {
        p.clothing_punches.stance.aimed = 0.2;
        punch(111)(p);
    });
    assert!(arms[0] == 20. && arms[1] != 20.);
}

#[test]
fn the_cane_comes_down_when_its_swing_ends() {
    let mut p = wearing(&[(HAND, 13484)]);
    punch(237)(&mut p);
    update(&mut p, 0.016);
    p.pose.interaction = None;
    update(&mut p, 0.016);
    assert_eq!(p.pose.angles, [20., 270.]);
    p.pose.angles = FREE;
    update(&mut p, 0.016);
    assert_eq!(p.pose.angles, FREE);
}

#[test]
fn bikes_and_boards_hold_their_rider() {
    for id in [13162, 13644, 12636] {
        assert_eq!(held(&[(SHOES, id)], rise), ([270., 0.], [0.; 2]), "{id}");
        assert_eq!(held(&[(SHOES, id)], punch(0)).0, FREE, "{id}");
        assert_eq!(held(&[(SHOES, id), (PANTS, MERMAID_TAIL)], rise).0, FREE, "{id}");
        assert_eq!(held(&[(SHOES, id), (SHIRT, STEALTH_DEVICE)], rise).0, FREE, "{id}");
        assert_eq!(held(&[(SHOES, id)], |p| p.extra.seat.sitting = true).0, FREE, "{id}");
    }
    assert_eq!(held(&[(SHOES, 13644), (SHIRT, 5088)], rise).0, FREE);
    assert_eq!(held(&[(SHOES, 13942)], walk).0, [315., 45.]);
    assert_eq!(held(&[(SHOES, 13604)], |_| ()).0, [270., 0.]);
    assert_eq!(held(&[(SHOES, 13604)], walk).0, [245., 75.]);
    assert_eq!(held(&[(SHOES, 13604)], rise), ([235., 75.], [0.; 2]));
    assert_eq!(held(&[(SHOES, 13604)], fall).0, [225., 115.]);
    // Pedalling goes on, ten a second faster.
    assert_eq!(held(&[(SHOES, 13162)], walk).1, [-1.16, -0.84]);
}

#[test]
fn what_carries_the_wearer_keeps_the_feet_still() {
    for (slot, id) in [(SHOES, 11468), (SHOES, 11722), (4, 11882), (6, 12848), (6, 14004), (8, 12432)] {
        assert_eq!(held(&[(slot, id)], walk).1, [0.; 2], "{id}");
        assert_eq!(held(&[(slot, id)], rise).1, [-1.; 2], "{id}");
        assert_eq!(held(&[(slot, id)], |p| p.state[0] |= 1 << 16).1, [-1.; 2], "{id}");
    }
    for (slot, id) in [(6, 13458), (6, 14288)] {
        assert_eq!(held(&[(slot, id)], rise).1, [0.; 2], "{id}");
    }
    assert_eq!(held(&[(SHOES, 12042)], walk).1, [3.; 2]);
    assert_eq!(held(&[(SHOES, 12042), (PANTS, LEGLESS)], walk).1, [0.; 2]);
    // Boosted Boots stop the steps before they begin.
    let mut p = wearing(&[(SHOES, 13104)]);
    p.grounded = false;
    crate::clothing::late_emitters::update(&mut p, 0.016);
    update(&mut p, 0.016);
    assert_eq!((p.pose.bob, p.pose.targets), ([-1.; 2], [0.; 2]));
}

#[test]
fn what_is_worn_later_wins() {
    let bike = (SHOES, 12636);
    assert_eq!(held(&[bike, (HAND, 11248)], |_| ()).0, [270., 315.]);
    assert_eq!(held(&[bike, (HAND, 13694)], |_| ()).0, [270., 270.]);
    // The Crescent Charm comes after the hand, also after one of `hands`.
    for id in [11248, 13694, 13486] {
        assert_eq!(held(&[(HAND, id), (8, 11750)], walk).0, [270., 0.], "{id}");
    }
    assert_eq!(held(&[(HAND, 13694), (8, 11750)], |_| ()).0, [20., 270.]);
}

#[test]
fn the_rocket_sled_cheers_from_the_second_jump_on() {
    let mut p = wearing(&[(SHOES, 9470)]);
    rise(&mut p);
    update(&mut p, 0.016);
    assert_eq!((p.pose.shown_mood(), p.pose.angles), (0, FREE));
    p.set_jumps(2);
    update(&mut p, 0.016);
    assert_eq!(p.pose.shown_mood(), Mood::ECSTATIC);
    fall(&mut p);
    update(&mut p, 0.1);
    assert_eq!((p.pose.body_frame, p.pose.angles), (11, [180.; 2]));
}

#[test]
fn chili_con_charme_the_third_blade_and_a_firing_freeze_ray_look_angry() {
    let look = |items: &[(usize, u16)], fires: bool| {
        let mut p = wearing(items);
        if fires {
            p.pose.interact([200., 10.], false);
            p.pose.interaction.as_mut().unwrap().weapon.kind = hands::OWN;
        }
        update(&mut p, 0.016);
        p.pose.shown_mood()
    };
    assert_eq!(look(&[(CHEST, 13422)], false), Mood::ANGRY);
    assert_eq!(look(&[(FACE, 14010)], false), Mood::ANGRY);
    assert_eq!(look(&[(HAND, FREEZE_RAY)], true), Mood::ANGRY);
    assert_eq!(look(&[(HAND, FREEZE_RAY)], false), 0);
    assert_eq!(look(&[], true), 0);
}
