// SPDX-License-Identifier: MIT
use super::*;

fn player() -> Player {
    crate::avatar::tests::scene().2
}

#[test]
fn a_grip_sounds_once_until_it_has_been_gone_a_tenth_of_a_second() {
    let mut grip = WallGrip::default();
    assert!(grip.grab() && !grip.grab());
    grip.age(false, 0.05);
    assert!(!grip.grab());
    grip.age(true, 5.);
    assert!(!grip.grab());
    grip.age(false, 0.11);
    assert!(grip.grab());
}

#[test]
fn another_player_hangs_while_the_flag_is_sent() {
    let mut p = player();
    show_remote_hang(&mut p, 0x20_0020);
    assert_eq!(p.pose.state, HANGING);
    assert_eq!(p.pending_sounds.back().map(|s| s.as_ref()), Some("audio/rock_hit.wav"));
    let sounds = p.pending_sounds.len();
    show_remote_hang(&mut p, 0x20_0000);
    assert_eq!(p.pending_sounds.len(), sounds);
    show_remote_hang(&mut p, 0x20);
    assert_eq!(p.pose.state, AnimationState::Air);
    // The missing flag changes no other pose.
    p.pose.state = AnimationState::Walk;
    show_remote_hang(&mut p, 0);
    assert_eq!(p.pose.state, AnimationState::Walk);
    // The dead do not hang.
    p.dead = true;
    show_remote_hang(&mut p, 0x20_0000);
    assert_eq!(p.pose.state, AnimationState::Walk);
}

#[test]
fn shoes_7086_change_the_hanging_face() {
    let mut p = player();
    p.clothing[3] = GRIN_SHOES;
    p.pose.body_frame = 0;
    after_pose(&mut p, 0.017);
    assert_eq!(p.pose.body_frame, 0);
    on_wall_hang(&mut p);
    p.pose.body_frame = 3;
    after_pose(&mut p, 0.017);
    assert_eq!(p.pose.body_frame, 4);
}

#[test]
fn grey_wins_over_green() {
    assert_eq!(forced(0, 0), None);
    assert_eq!(forced(0x1000, 0), Some(0x8080_80ff));
    assert_eq!(forced(0, 1216), Some(0x8080_80ff));
    assert_eq!(forced(0x1_0000, 0), Some(0x2dd9_6fff));
    assert_eq!(forced(0x1_1000, 0), Some(0x8080_80ff));
}
