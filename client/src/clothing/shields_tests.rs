// SPDX-License-Identifier: MIT
use super::*;
use crate::avatar_animation::HandAction;

fn wearing(item: u16) -> Player {
    let mut p = crate::avatar::tests::scene().2;
    p.clothing = [0; 9];
    p.clothing[HAND] = item;
    p.pose.interaction = None;
    p
}
fn punch(target: [f32; 2]) -> Option<HandAction> {
    Some(HandAction {
        build: false,
        target,
        elapsed: 0.,
        retracting: false,
        scale: [1.; 2],
        emit_clock: 0.,
        begun: true,
        follows: false,
        announced: true,
        aimed: false,
        weapon: Default::default(),
    })
}
fn kinds(out: &[(u32, Emit)]) -> Vec<u32> {
    out.iter().map(|e| e.1.kind).collect()
}

#[test]
fn a_shield_flies_to_the_target_and_back() {
    for (item, cell, empty) in [(STAR, [13, 4], [1, 25]), (PEARL, [8, 13], [20, 2])] {
        let mut p = wearing(item);
        assert!(update(&mut p, 0.01).is_empty());
        assert_eq!(empty_hand(&p), None);
        let from = p.clothing_punches.shield.at;
        let target = [from[0] + 100., from[1]];
        p.pose.interaction = punch(target);
        let out = update(&mut p, 0.01);
        assert_eq!(kinds(&out), [SHIELD, TRAIL, FLASH]);
        assert_eq!((out[0].1.at, out[0].1.frames), ([from[0] + 5., from[1]], Some(cell)));
        assert_eq!(empty_hand(&p), Some(empty));
        for _ in 0..30 {
            update(&mut p, 0.01);
        }
        let far = p.clothing_punches.shield.at;
        assert!(far[0] > from[0] + 70.);
        // It turns round when the punch is over, and is back after a fifth of a second.
        p.pose.interaction = None;
        update(&mut p, 0.01);
        assert!(p.clothing_punches.shield.at[0] > from[0] + 70.);
        assert_eq!(kinds(&update(&mut p, 0.1)), [SHIELD, TRAIL]);
        assert_eq!(kinds(&update(&mut p, 0.11)), [FLASH]);
        assert_eq!(empty_hand(&p), None);
        assert!(update(&mut p, 0.3).is_empty());
    }
}

#[test]
fn other_items_throw_nothing() {
    let mut p = wearing(12404);
    p.pose.interaction = punch([0.; 2]);
    assert!(update(&mut p, 0.01).is_empty());
    assert_eq!(empty_hand(&p), None);
}
