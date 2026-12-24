// SPDX-License-Identifier: MIT
use super::*;

fn player() -> Player {
    crate::avatar::tests::scene().2
}
/// The emitters held in one frame.
fn frame(p: &mut Player, dt: f32) -> Vec<Emit> {
    p.v2 = Default::default();
    update(p, dt);
    p.v2.held.iter().map(|(_, emit)| *emit).collect()
}

#[test]
fn weapons_leave_their_mark() {
    for (by, other, kind, seconds) in [
        (10442, 0, 599, 3.),
        (10578, 0, 619, 8.),
        (10800, 0, 732, 3.),
        (11312, 0, 955, 3.),
        (14154, 0, 1798, 3.),
        (2, 77, 77, 3.),
        (2, 0, 0, 3.),
        (2, -1, 0, 3.),
    ] {
        assert_eq!(HitMark::new(by, other), HitMark { kind, left: seconds }, "weapon {by}");
    }
}

#[test]
fn a_mark_follows_the_avatar_and_ends() {
    let mut p = player();
    assert!(frame(&mut p, 0.1).is_empty());
    p.extra.hit_mark = HitMark::new(10442, 0);
    let first = frame(&mut p, 1.);
    assert_eq!((first.len(), first[0].kind), (1, 599));
    p.position[0] += 32.;
    let second = frame(&mut p, 1.);
    assert_eq!(second[0].at, [first[0].at[0] + 32., first[0].at[1]]);
    assert!(frame(&mut p, 1.5).is_empty() && frame(&mut p, 0.1).is_empty());
}

#[test]
fn a_dash_puffs_backwards() {
    let mut p = player();
    for (left, angle) in [(false, -1.), (true, 1.)] {
        p.v2 = Default::default();
        p.facing_left = left;
        dash(&mut p);
        let sent: Vec<_> = p.v2.once.iter().map(|e| (e.kind, e.angle)).collect();
        assert_eq!(sent, [(0x1dd, angle), (0x1c8, angle)]);
    }
}
