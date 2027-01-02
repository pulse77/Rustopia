// SPDX-License-Identifier: MIT
use super::*;

/// A player with its feet at (1000, 500).
fn wearing(slot: usize, item: u16, kind: u8, left: bool) -> Player {
    let mut p = crate::avatar::tests::scene().2;
    (p.size, p.position, p.facing_left) = ([20., 30.], [990., 470.], left);
    p.clothing = [0; 9];
    p.clothing[slot] = item;
    p.extra.punch_type = kind;
    p.pose.angles = [0.; 2];
    p.pose.interaction = None;
    (p.dead, p.invisible, p.grounded) = (false, false, true);
    p
}
fn punch(p: &mut Player) {
    p.pose.interact([if p.facing_left { 936. } else { 1064. }, 484.], false);
}
fn frame(p: &mut Player) -> (Vec<Emit>, Vec<Emit>) {
    update(p, 0.05);
    let held = std::mem::take(&mut p.v2.held).into_iter().map(|(_, emit)| emit).collect();
    (std::mem::take(&mut p.v2.once), held)
}
fn close(a: [f32; 2], b: [f32; 2]) -> bool {
    (a[0] - b[0]).abs() < 0.05 && (a[1] - b[1]).abs() < 0.05
}

#[test]
fn a_torch_burns_until_it_is_taken_off() {
    for (left, at) in [(false, [993., 460.]), (true, [1007., 460.])] {
        let mut p = wearing(HAND, TORCH, 0, left);
        let (once, held) = frame(&mut p);
        assert!(once.is_empty() && held.len() == 1);
        assert_eq!((held[0].kind, held[0].at, held[0].target, held[0].angle), (0x21c, [1000., 500.], at, 1.));
        punch(&mut p);
        assert_eq!(frame(&mut p).1[0].angle, 1.5);
        p.clothing[HAND] = 0;
        assert!(frame(&mut p).1.is_empty());
        p.clothing[HAND] = TORCH;
        p.invisible = true;
        assert!(frame(&mut p).1.is_empty());
    }
}

#[test]
fn trails_run_only_while_walking() {
    for (item, kinds, x) in [(WARHAMMER, vec![0x158], -34.), (SCORPION_STAFF, vec![0x1c4], 0.)] {
        for left in [false, true] {
            let mut p = wearing(HAND, item, 0, left);
            p.pose.state = AnimationState::Idle;
            assert!(frame(&mut p).1.is_empty());
            (p.pose.state, p.velocity) = (AnimationState::Walk, [if left { -100. } else { 100. }, 0.]);
            let (once, held) = frame(&mut p);
            assert_eq!(held.iter().map(|e| e.kind).collect::<Vec<_>>(), kinds);
            // The Warhammer's sparks start anew on every frame.
            assert_eq!(once.iter().map(|e| e.kind).collect::<Vec<_>>(), [0x159; 1][..usize::from(item == WARHAMMER)]);
            assert_eq!(held[0].at[0], 1000. + if left { -x } else { x });
            p.grounded = false;
            assert!(frame(&mut p).1.is_empty());
        }
    }
}

#[test]
fn spears_strike_by_their_timers() {
    // Twice fifty milliseconds to fill the timer and one update more; the trident's counts twice.
    for (item, kind, frames, count) in [(TRIDENT, 0x18d, [2, 7], 13), (LANCE, 0x269, [15, 9], 6)] {
        for left in [false, true] {
            let mut p = wearing(HAND, item, CUSTOMIZED, left);
            assert!(frame(&mut p).0.is_empty(), "nothing without a punch");
            punch(&mut p);
            let sent: Vec<_> = (0..20).flat_map(|_| frame(&mut p).0).collect();
            assert_eq!(sent.len(), count);
            for e in sent {
                assert_eq!((e.kind, e.frames), (kind, Some(frames)));
                assert!(e.angle.abs() < 0.01, "level: {}", e.angle);
                assert!((e.at[0] - if left { 988.7 } else { 1011.3 }).abs() < 0.1);
                assert!((e.at[1] - 484.).abs() <= 8.01);
            }
        }
    }
}

#[test]
fn bows_and_shirts_wait_for_their_own_punch() {
    let mut p = wearing(HAND, RAINBOW_BOW, CUSTOMIZED, false);
    punch(&mut p);
    let sent: Vec<_> = (0..20).flat_map(|_| frame(&mut p).0).collect();
    assert!((3..=4).contains(&sent.len()), "{}", sent.len());
    // The arm hangs down.
    assert!(sent[0].single && close(sent[0].at, [993., 504.]), "{:?}", sent[0].at);
    let mut p = wearing(SHIRT, STEALTH_DEVICE, STEALTH, true);
    punch(&mut p);
    let sent: Vec<_> = (0..20).flat_map(|_| frame(&mut p).0).collect();
    assert!((4..=5).contains(&sent.len()), "{}", sent.len());
    assert_eq!((sent[0].kind, sent[0].at), (0x1d2, [1004., 484.]));
    for (slot, item) in [(HAND, RAINBOW_BOW), (HAND, LANCE), (SHIRT, STEALTH_DEVICE)] {
        let mut p = wearing(slot, item, 0, false);
        punch(&mut p);
        assert!((0..20).all(|_| frame(&mut p).0.is_empty()));
    }
}

#[test]
fn mekleth_slashes_beside_the_line() {
    let mut rand = Rand::seeded(1);
    for (left, target) in [(false, [1064., 485.]), (true, [936., 485.])] {
        let p = wearing(HAND, MEKLETH, OWN_CLASS, left);
        for count in 0..4 {
            let e = mekleth(&p, target, count, &mut rand);
            assert_eq!((e.kind, e.target, e.angle), (0x4dc, target, if left { -1. } else { 1. }));
            assert_eq!(e.frames, Some([count % 2, 0]));
            assert!((e.at[0] - 1000.).abs() < 0.01 && (e.at[1] - 485.).abs() <= 6.01);
        }
    }
}

#[test]
fn hits_leave_the_marks_of_the_item() {
    let at = [16., 48.];
    let kinds = |p: &Player| hit(p, at).iter().map(|e| (e.kind, e.at)).collect::<Vec<_>>();
    assert_eq!(kinds(&wearing(HAND, LANCE, CUSTOMIZED, false)), [(0x26a, at)]);
    assert_eq!(kinds(&wearing(HAND, WINTER_STAFF, 0, false)), [(0x23c, at), (0x23d, at)]);
    assert!(kinds(&wearing(HAND, LANCE, 0, false)).is_empty());
    assert!(kinds(&wearing(HAND, 2, 0, false)).is_empty());
    // No ordinary effect follows, whatever the punch.
    assert!(hits_alone(&wearing(HAND, LANCE, 0, false)) && hits_alone(&wearing(HAND, WINTER_STAFF, STEALTH, false)));
    assert!(!hits_alone(&wearing(HAND, 2, 0, false)));
    let mut p = wearing(HAND, WINTER_STAFF, 0, false);
    p.invisible = true;
    assert!(kinds(&p).is_empty());
}

#[test]
fn camera_flashes_light_up_around_the_avatar() {
    let p = wearing(HAND, 0, 0, false);
    let mut rand = Rand::seeded(1);
    for _ in 0..50 {
        let [on, beside] = flash(&p, &mut rand);
        assert_eq!((on.kind, on.at, on.angle), (0x138, [1000., 492.], 180.));
        assert_eq!(beside.kind, 0x139);
        assert!((968. ..=1032.).contains(&beside.at[0]) && (468. ..=500.).contains(&beside.at[1]));
    }
}
#[test]
fn the_winter_staff_snows_and_a_punch_sends_two_more() {
    let mut p = wearing(HAND, WINTER_STAFF, 0, false);
    let mut sent = Vec::new();
    for _ in 0..24 {
        update(&mut p, 0.017);
        sent.append(&mut p.v2.once);
    }
    // Three frames fill the timer, and the fourth sends.
    assert_eq!(sent.iter().map(|e| e.kind).collect::<Vec<_>>(), [0x239; 6]);
    p.pose.interact([1064., 480.], false);
    (0..3).for_each(|_| update(&mut p, 0.017));
    let kinds: Vec<_> = p.v2.once.iter().map(|e| e.kind).collect();
    assert_eq!(kinds, [0x23a, 0x23b]);
}
