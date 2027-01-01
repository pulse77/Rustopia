// SPDX-License-Identifier: MIT
use super::*;

#[test]
fn the_ghosts_fly_out_and_come_back() {
    let mut state = State::default();
    let (home, tile) = ([100., 100.], [164., 100.]);
    let dt = 1. / 60.;
    state.step(home, None, dt, dt * 1000.);
    assert!(!state.out() && state.at == home);
    for _ in 0..14 {
        state.step(home, Some(tile), dt, dt * 1000.);
    }
    assert_eq!((state.phase, state.at), (Phase::Punching, tile));
    // Another tile: they follow.
    state.step(home, Some([164., 132.]), dt, dt * 1000.);
    assert!(state.phase == Phase::Going && state.follows);
    for _ in 0..14 {
        state.step(home, Some([164., 132.]), dt, dt * 1000.);
    }
    assert_eq!(state.phase, Phase::Punching);
    for _ in 0..15 {
        state.step(home, None, dt, dt * 1000.);
    }
    assert_eq!((state.phase, state.at), (Phase::Idle, home));
}

#[test]
fn the_crown_glows_slowly_at_rest_and_fully_in_a_punch() {
    let at = |glow: f32| State { glow, ..State::default() }.light();
    assert_eq!([at(0.), at(900.), at(3000.)], [0., 0., 1.]);
    assert!((at(1500.) - 0.5).abs() < 0.01 && (at(4500.) - 0.5).abs() < 0.01);
    assert_eq!(State { phase: Phase::Going, ..State::default() }.light(), 1.);
}
