// SPDX-License-Identifier: MIT
use super::*;

fn punching(elapsed: f32) -> Player {
    let mut p = crate::avatar::tests::scene().2;
    (p.clothing[5], p.grounded, p.facing_left) = (MITT, true, false);
    let Body { middle, bottom, .. } = Body::of(&p);
    p.pose.interact([middle + 93., bottom - 12.], false);
    let action = p.pose.interaction.as_mut().unwrap();
    (action.elapsed, action.weapon.kind) = (elapsed, 237);
    p
}

#[test]
fn the_fist_runs_to_the_target_and_back() {
    let p = punching(0.1);
    let fig = |ms| Figure { center: 0., bottom: 0., tint: [255; 4], shadow: false, ms };
    // The pulse is at its top after a quarter of its period, and the fist then at home.
    let [home, away] = [125, 375].map(|ms| layers(&p, false, fig(ms)));
    assert_eq!((home[0].cell, home[1].cell), ([30, 19], [31, 19]));
    assert!((home[1].anchor[0] - 17.).abs() < 0.1, "{:?}", home[1]);
    assert!((away[1].anchor[0] - 93.).abs() < 0.1, "{:?}", away[1]);
    assert!((away[0].scale[0] - 2.825).abs() < 0.01 && away[1].anchor[1] == -14.);
    // The changed wearer first raises an arm.
    assert!(layers(&p, true, fig(0)).is_empty());
    assert_eq!(layers(&punching(0.2), true, fig(0)).len(), 2);
}
