// SPDX-License-Identifier: MIT
use super::*;
use crate::{avatar_animation::HandAction, punch_effects::Body};

const AT: [f32; 2] = [400., 150.];

fn wearer() -> Player {
    let mut p = crate::avatar::tests::scene().2;
    p.clothing = [0; 9];
    p.clothing[CHEST] = ITEM;
    p.pose.interaction = None;
    (p.velocity, p.grounded, p.facing_left) = ([0.; 2], true, false);
    p.pose.state = Default::default();
    p
}
fn punch(p: &mut Player) {
    p.pose.interaction = Some(HandAction {
        build: false,
        target: AT,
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
    start(p);
}
fn step(p: &mut Player, dt: f32) -> Vec<u32> {
    let (seen, mut held) = (Seen::of(p), Vec::new());
    update(p, &seen, dt, &mut held);
    held.iter().map(|h| h.1.kind).collect()
}
fn drawn(p: &Player, behind: bool) -> Vec<Sprite<'static>> {
    let (body, mut out) = (Body::of(p), Vec::new());
    let fig = Figure { center: body.middle, bottom: body.bottom, tint: [255; 4], shadow: false, ms: 0 };
    draw(p, behind, Motion::of(p), fig, &mut out);
    out
}

#[test]
fn orbs_leave_trails_while_they_circle() {
    let mut p = wearer();
    assert_eq!(step(&mut p, 0.02), [TRAIL; 3]);
    assert_eq!(drawn(&p, true).len() + drawn(&p, false).len(), 4);
    p.clothing[SHIRT] = STEALTH_DEVICE;
    assert!(step(&mut p, 0.02).is_empty());
}
#[test]
fn a_punch_sends_the_orbs_and_they_come_back() {
    let mut p = wearer();
    step(&mut p, 0.02);
    punch(&mut p);
    // On the way they have no trail of sparks, but the book flashes and a streak follows each.
    assert_eq!(step(&mut p, 0.1), [FLASH; 2]);
    assert_eq!(drawn(&p, true).iter().chain(&drawn(&p, false)).filter(|s| s.additive).count(), 3);
    step(&mut p, 0.12);
    assert_eq!(step(&mut p, 0.1), [TRAIL; 3]);
    let orbs: Vec<_> = drawn(&p, false).into_iter().filter(|s| s.cell[1] != 5).collect();
    assert_eq!(orbs.len(), 3, "all in front");
    for orb in &orbs {
        let far = (orb.anchor[0] - AT[0]).hypot(orb.anchor[1] - AT[1]);
        assert!((far - 8.).abs() < 9., "{far}");
    }
    p.pose.interaction = None;
    assert!(step(&mut p, 0.05).is_empty());
    for _ in 0..8 {
        step(&mut p, 0.05);
    }
    assert_eq!(p.clothing_punches.soulbinder.phase, Phase::Home);
}
#[test]
fn the_book_opens_by_what_the_wearer_does() {
    let mut p = wearer();
    step(&mut p, 0.02);
    let book = |p: &Player| drawn(p, false)[0];
    assert_eq!((book(&p).cell[1], book(&p).flipped), (3, false));
    p.velocity = [-80., 0.];
    p.facing_left = true;
    assert_eq!((book(&p).cell[1], book(&p).flipped), (4, true));
    punch(&mut p);
    assert_eq!(book(&p).cell[1], 5);
}
