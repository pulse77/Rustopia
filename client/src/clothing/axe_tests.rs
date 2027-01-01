// SPDX-License-Identifier: MIT
use super::*;
use crate::avatar_animation::HandAction;

const DT: f32 = 1. / 60.;

fn holder() -> Player {
    let mut p = crate::avatar::tests::scene().2;
    p.clothing = [0; 9];
    p.clothing[HAND] = ITEM;
    (p.velocity, p.grounded, p.facing_left) = ([0.; 2], true, false);
    p.pose.interaction = None;
    p
}
fn punch(p: &mut Player) {
    let at = Body::of(p).at(80., 0.);
    p.extra.punch_type = hands::OWN;
    p.pose.interaction = Some(HandAction {
        build: false,
        target: at,
        elapsed: 0.,
        retracting: false,
        scale: [1.; 2],
        emit_clock: 0.,
        begun: true,
        follows: false,
        announced: true,
        aimed: false,
        weapon: crate::weapon_punch::Weapon { kind: hands::OWN, ..Default::default() },
    });
}
fn run(p: &mut Player, seconds: f32, tile: Option<bool>) {
    let frames = (seconds / DT).round() as i32;
    for frame in 0..frames {
        let starts = frame == 0 && p.pose.interaction.is_some();
        update(p, starts, DT, |_| tile);
    }
}
fn phase(p: &Player) -> Phase {
    p.clothing_punches.axe.phase
}
fn drawn(p: &Player) -> Vec<Sprite<'static>> {
    let fig = Figure { center: 100., bottom: 100., ms: 0, tint: [255; 4], shadow: false };
    crate::clothing::hands::layers("HandUnderBackArm", p, fig, &p.effects, [REST, 0.], [255; 4])
}
fn emitted(p: &Player) -> Vec<u32> {
    let (seen, mut held) = (Seen::of(p), Vec::new());
    hold(p, &seen, &mut held);
    held.iter().map(|h| h.1.kind).collect()
}

#[test]
fn it_flies_out_and_comes_back_from_the_air() {
    let mut p = holder();
    run(&mut p, 0.1, None);
    assert_eq!((phase(&p), arm(&p)), (Phase::Held, None));
    let home = drawn(&p)[0].anchor[0];
    punch(&mut p);
    run(&mut p, 0.3, None);
    assert_eq!(phase(&p), Phase::Thrown);
    assert!(arm(&p).is_some());
    assert!(drawn(&p)[0].anchor[0] > home + 30.);
    assert_eq!(emitted(&p), [AURA, TRAIL]);
    p.pose.interaction = None;
    run(&mut p, 0.05, None);
    assert_eq!(phase(&p), Phase::Back);
    run(&mut p, 1., None);
    assert_eq!(phase(&p), Phase::Held);
    assert!(emitted(&p).is_empty());
    assert!((drawn(&p)[0].anchor[0] - home).abs() < 0.01);
}
#[test]
fn it_sticks_in_a_cracked_block_for_seven_seconds_at_most() {
    let mut p = holder();
    punch(&mut p);
    run(&mut p, 0.4, Some(true));
    p.pose.interaction = None;
    run(&mut p, 5., Some(true));
    assert_eq!(phase(&p), Phase::Stuck);
    assert_eq!(drawn(&p)[0].angle, 45.);
    // It stays where it is while its holder turns away.
    let at = drawn(&p)[0].anchor;
    p.facing_left = true;
    assert_eq!((drawn(&p)[0].anchor, drawn(&p)[0].angle), (at, 45.));
    run(&mut p, 2.8, Some(true));
    assert_eq!(phase(&p), Phase::Held);
}
#[test]
fn a_block_that_heals_or_breaks_lets_it_go() {
    for tile in [Some(false), None] {
        let mut p = holder();
        punch(&mut p);
        run(&mut p, 0.4, Some(true));
        p.pose.interaction = None;
        run(&mut p, 0.2, Some(true));
        assert_eq!(phase(&p), Phase::Stuck);
        run(&mut p, 0.05, tile);
        assert_eq!(phase(&p), Phase::Back);
    }
}
#[test]
fn a_ghost_keeps_it_in_the_hand() {
    let mut p = holder();
    punch(&mut p);
    p.state[0] |= 1 << 16;
    run(&mut p, 0.3, None);
    assert_eq!(phase(&p), Phase::Held);
}
