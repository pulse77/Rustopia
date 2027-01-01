// SPDX-License-Identifier: MIT
//! Run through `Particles`, so they also cover the hooks there.
use super::*;
use crate::particles::{Hold, Particles};

const AT: [f32; 2] = [100., 200.];

fn run(p: &mut Particles, seconds: f32) {
    let player = |id: i32| (id == 7).then_some(([50., 60.], true));
    let hold = |id: i32| (id == 7).then_some(Hold { spot: [50., 60.], ..Hold::default() });
    let scene = Scene {
        player: &player,
        hold: &hold,
        offset: &|_| [0.; 2],
        solid: &|_| false,
        ..crate::particles::QUIET
    };
    for _ in 0..(seconds * 100.).round() as usize {
        p.tick(0.01, &scene);
    }
}
fn add(kind: i32, angle: f32, value: f32) -> Particles {
    let mut p = Particles::default();
    assert!(p.add(kind, AT, Add { angle, value, value2: 1., hit: 7 }), "{kind:#x}");
    p
}
fn only(p: &Particles) -> Particle {
    let mut all = p.iter();
    let one = all.next().expect("one particle").clone();
    assert!(all.next().is_none());
    one
}
fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.1
}

#[test]
fn every_type_is_drawn_and_ends() {
    let all = (0..0x200).filter(|&k| known(k) || beam_and_flash(k).is_some());
    assert_eq!(all.clone().count(), 24);
    for kind in all {
        let mut p = add(kind, 30., 4.);
        run(&mut p, 0.05);
        assert!(p.iter().count() > 0, "{kind:#x}");
        for one in p.iter().filter(|p| known(p.kind)) {
            let shown = parts(one)[0].expect("a picture");
            assert!(shown.opacity > 0. && shown.size.iter().all(|s| *s > 0.), "{kind:#x}");
        }
        run(&mut p, 2.);
        assert_eq!(p.iter().count(), 0, "{kind:#x} never ends");
    }
}

#[test]
fn meta_types_are_a_beam_and_a_flash() {
    for (kind, children) in [(0x11d, [0x11b, 0x11c]), (0x134, [0x132, 0x133]), (0x166, [0xa, 0xb])] {
        let p = add(kind, 90., 64.);
        let made: Vec<_> = p.iter().map(|p| p.kind).collect();
        assert_eq!(made, children);
        let beam = p.iter().next().unwrap();
        assert_eq!((beam.angle, beam.value), (90., 2.));
        assert_eq!(p.iter().nth(1).unwrap().value, 1.);
    }
}

#[test]
fn a_beam_reaches_its_target() {
    // 64 px to the right: two cells wide, centred half way.
    let beam = parts(&only(&add(0xf8, 0., 64.)))[0].unwrap();
    assert_eq!((beam.at, beam.size, beam.cell), ([132., 200.], [2., 1.], [11, 1]));
    assert!(beam.additive);
    let tail = parts(&only(&add(0x183, 0., 64.)))[0].unwrap();
    assert_eq!((tail.size, tail.additive), ([2., 2.], false));
}

#[test]
fn the_shades_have_four_colours() {
    for i in 0..4 {
        let cell = |kind| parts(&only(&add(kind, 0., 1.)))[0].unwrap().cell;
        assert_eq!(cell(0x136 + i), [i as u32 * 3 + 1, 3]);
        assert_eq!(cell(0x13a + i), [i as u32 * 3, 3]);
    }
}

#[test]
fn slime_splats_at_the_target() {
    let mut p = add(0x130, 0., 40.);
    run(&mut p, 0.27);
    let splat = only(&p);
    assert_eq!(splat.kind, 0x131);
    assert!((splat.pos[0] - 140.).abs() < 3., "{:?}", splat.pos);
    assert_eq!(p.sounds.len(), 1);
    assert_eq!(p.sounds[0].0, "audio/splat.wav");
}

#[test]
fn the_rose_alternates_and_flies_past_the_target() {
    let mut p = add(0x168, 0., 80.);
    let rose = parts(&only(&p))[0].unwrap();
    assert!(rose.upside_down);
    run(&mut p, 0.3);
    let gone = only(&p).pos;
    // 300 px a second, up to five degrees off.
    assert!(near((gone[0] - AT[0]).hypot(gone[1] - AT[1]), 80. * 0.75 / 0.2 * 0.3));
    run(&mut p, 0.05);
    assert_eq!(p.iter().count(), 0);
}

#[test]
fn the_spring_fist_stays_in_the_hand_and_grows() {
    let mut p = add(0x149, 0., 96.);
    run(&mut p, 0.01);
    let first = only(&p);
    assert_eq!(first.pos, [50., 63.]);
    let [spring, fist] = parts(&first).map(Option::unwrap);
    assert!(fist.upside_down && !spring.upside_down, "its owner faces left");
    assert!(near(fist.at[0] - 16., spring.at[0] + spring.size[0] * 16.), "the fist sits on the end");
    run(&mut p, 0.1);
    assert!(only(&p).value2 > first.value2);
    // Nobody holds it.
    let mut p = Particles::default();
    p.add(0x149, AT, Add { value: 96., hit: 8, ..Add::default() });
    run(&mut p, 0.01);
    assert_eq!(p.iter().count(), 0);
}
