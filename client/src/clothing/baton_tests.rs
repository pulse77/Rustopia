// SPDX-License-Identifier: MIT
use super::*;
use crate::avatar_animation::HandAction;

fn holder() -> Player {
    let mut p = crate::avatar::tests::scene().2;
    p.clothing = [0; 9];
    p.clothing[HAND] = ITEMS[0];
    p.pose.interaction = None;
    (p.velocity, p.grounded, p.facing_left) = ([0.; 2], true, false);
    p.pose.state = AnimationState::Idle;
    p
}
fn step(p: &mut Player, dt: f32) -> Vec<u32> {
    let (seen, mut held) = (Seen::of(p), Vec::new());
    update(p, &seen, dt, &mut held);
    held.iter().map(|h| h.1.kind).collect()
}
fn drawn(p: &Player) -> Option<f32> {
    let fig = crate::clothing::effects::Figure { center: 100., bottom: 100., ms: 0, tint: [255; 4], shadow: false };
    let arms = p.pose.angles;
    crate::clothing::hands::layers("HandUnderFrontArm", p, fig, &p.effects, arms, [255; 4]).first().map(|s| s.angle)
}

#[test]
fn it_turns_two_rounds_a_second_the_other_way_for_each_side() {
    let mut p = holder();
    step(&mut p, 0.125);
    assert_eq!(drawn(&p), Some(-90.));
    p.facing_left = true;
    step(&mut p, 0.25);
    assert_eq!(drawn(&p), Some(90.));
}
#[test]
fn a_walk_throws_it_and_it_comes_back() {
    let mut p = holder();
    for _ in 0..50 {
        assert!(step(&mut p, 0.1).is_empty(), "who stands does not throw");
    }
    p.pose.state = AnimationState::Walk;
    let mut first = None;
    for n in 0..45 {
        if step(&mut p, 0.1) == [THROW] {
            first = Some(n);
            break;
        }
    }
    assert!((19..41).contains(&first.unwrap()), "{first:?}");
    assert_eq!(drawn(&p), None);
    // It comes down for who stands still by then, too.
    p.pose.state = AnimationState::Idle;
    assert_eq!(step(&mut p, 0.3), [THROW]);
    assert!(step(&mut p, 0.5).is_empty());
    assert!(drawn(&p).is_some());
}
#[test]
fn a_punch_sends_it_and_ends_with_a_flash() {
    let mut p = holder();
    step(&mut p, 0.02);
    let sent = start(&p, [300., 200.], [1.; 2]);
    assert_eq!(sent.iter().map(|s| (s.1.kind, s.1.delay)).collect::<Vec<_>>(), [(PROJECTILE, 0.), (HIT, 0.25)]);
    p.pose.interaction = Some(HandAction {
        build: false,
        target: [300., 200.],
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
    assert!(step(&mut p, 0.02).is_empty());
    assert_eq!(drawn(&p), None);
    p.pose.interaction = None;
    assert_eq!(step(&mut p, 0.02), [SPARKLES, FLASH]);
    assert_eq!(drawn(&p), None);
    step(&mut p, 0.3);
    assert!(step(&mut p, 0.2).is_empty());
    assert!(drawn(&p).is_some());
}
