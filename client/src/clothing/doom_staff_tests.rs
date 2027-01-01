// SPDX-License-Identifier: MIT
use super::*;

fn bearer() -> Player {
    let mut p = crate::avatar::tests::scene().2;
    (p.size, p.position, p.facing_left) = ([20., 30.], [990., 470.], false);
    (p.velocity, p.grounded, p.clothing) = ([0.; 2], true, [0; 9]);
    p.clothing[5] = STAFF;
    p
}
fn run(p: &mut Player, frames: usize) -> Vec<Emit> {
    let mut held = Vec::new();
    for _ in 0..frames {
        held.clear();
        update(p, &Seen::of(p), 1. / 60., &mut held);
    }
    held.into_iter().map(|(_, emit, _)| emit).collect()
}

#[test]
fn the_staff_trails_behind_and_comes_forward_for_a_punch() {
    let mut p = bearer();
    // It starts at the feet and leaves flames while it drifts.
    let kinds: Vec<_> = run(&mut p, 2).iter().map(|e| e.kind).collect();
    assert_eq!(kinds, [TRAIL, SPARKS]);
    let sparks = run(&mut p, 300);
    assert_eq!(sparks.iter().map(|e| e.kind).collect::<Vec<_>>(), [SPARKS]);
    let [x, y] = p.clothing_punches.staff.at.unwrap();
    assert!((x - 970.).abs() < 0.1 && (479.5..=495.5).contains(&y), "{x} {y}");
    assert!((sparks[0].at[0] - 954.).abs() < 5. && (sparks[0].at[1] - y + 34.).abs() < 0.5, "{sparks:?}");
    p.pose.interact([1064., 486.], false);
    run(&mut p, 60);
    assert!((p.clothing_punches.staff.at.unwrap()[0] - 1055.).abs() < 0.1);
    p.dead = true;
    assert!(run(&mut p, 1).is_empty() && p.clothing_punches.staff.at.is_none());
}
