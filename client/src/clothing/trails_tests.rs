// SPDX-License-Identifier: MIT
use super::*;
use crate::{avatar::Input, clothing::surfing::tests::pool};
use std::time::Duration;

/// The kinds that run, and the older particles of half a second.
fn seen(p: &Player, state: &mut State) -> (Vec<Emit>, Vec<(i32, [f32; 2], f32)>) {
    let (mut out, mut puts) = (Outbox::default(), Vec::new());
    for _ in 0..32 {
        out = Outbox::default();
        update(p, state, 1. / 64., &mut out, |kind, at, angle| puts.push((kind, at, angle)));
    }
    (out.held.iter().map(|h| h.1).chain(out.once.iter().copied()).collect(), puts)
}
fn moving(wear: &[(usize, u16)]) -> Player {
    let mut p = pool(wear, false).2;
    (p.velocity, p.grounded, p.facing_left) = ([100., 0.], true, false);
    p
}
fn kinds(emits: &[Emit]) -> Vec<u32> {
    emits.iter().map(|e| e.kind).collect()
}

#[test]
fn a_surfer_leaves_a_wake() {
    let (world, items, mut p) = pool(&[(HAND, 4822)], true);
    for n in 0..20 {
        let input = Input { right: true, ..Input::default() };
        p.step(input, &world, &items, 0.016, Duration::from_millis(16 * n)).unwrap();
    }
    let [x, y] = Wearer::of(&p).feet;
    let (_, puts) = seen(&p, &mut State::default());
    assert!((4..=5).contains(&puts.len()), "{}", puts.len());
    assert!(puts.iter().all(|&put| put == (WATER, [x - 15., y], 180.)));
}

#[test]
fn mud_splashes_every_frame() {
    let mut state = State { floor: Floor::Mud, ..State::default() };
    let mut p = moving(&[]);
    let (_, puts) = seen(&p, &mut state);
    assert_eq!((puts.len(), puts[0].0, puts[0].2), (32, MUD, 180.));
    p.velocity = [0.; 2];
    assert!(seen(&p, &mut state).1.is_empty());
}

#[test]
fn skates_need_ice_and_take_its_colour() {
    let p = moving(&[(SHOES, FIGURE_SKATES)]);
    assert!(seen(&p, &mut State::default()).0.is_empty());
    let (emits, _) = seen(&p, &mut State { floor: Floor::Ice([255, 0, 51, 255]), ..State::default() });
    assert_eq!((kinds(&emits), emits[0].tint, emits[0].angle), (vec![0x30], [1., 0., 0.2], 0.));
}

#[test]
fn jet_skis_and_star_fighters_burn() {
    let state = State { jet: [255, 0, 0, 255], ..State::default() };
    for (shoes, kind, angle, tint) in [
        (JET_SKI, 0x96, 80., [1., 0., 0.]),
        (GOLDEN_JET_SKI, 0x96, 77., [1., 0., 0.]),
        (SLEDDING_PENGUIN, 0x238, 80., [1.; 3]),
    ] {
        let mut p = moving(&[(SHOES, shoes)]);
        let (emits, _) = seen(&p, &mut state.clone());
        assert_eq!((kinds(&emits), emits[0].angle, emits[0].tint), (vec![kind], angle, tint));
        // Not in the air, unless it floats.
        p.grounded = false;
        assert!(seen(&p, &mut state.clone()).0.is_empty());
    }
    for (shoes, both) in [(REBEL, [0x123, 0x124]), (IMPERIAL, [0x11f, 0x120])] {
        assert_eq!(kinds(&seen(&moving(&[(SHOES, shoes)]), &mut state.clone()).0), both);
    }
}

#[test]
fn the_go_anywhere_board_splashes_where_it_lands() {
    let mut p = moving(&[(SHOES, GO_ANYWHERE)]);
    let mut state = State::default();
    assert!(seen(&p, &mut state).1.is_empty());
    p.velocity = [0., -50.];
    assert!(seen(&p, &mut state).1.is_empty());
    p.velocity = [0.; 2];
    let [x, y] = Wearer::of(&p).feet;
    assert_eq!(seen(&p, &mut state).1, [(SPLASH, [x, y - 8.], 0.)]);
}
