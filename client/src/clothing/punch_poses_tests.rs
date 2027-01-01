// SPDX-License-Identifier: MIT
use super::*;

/// A player with its feet at (1000, 500) whose punch with this item has just begun.
fn punching(slot: usize, item: u16, kind: u8) -> Player {
    let mut p = crate::avatar::tests::scene().2;
    (p.size, p.position, p.facing_left) = ([20., 30.], [990., 470.], false);
    p.clothing = [0; 9];
    p.clothing[slot] = item;
    p.pose.angles = [0.; 2];
    p.pose.interact([1064., 486.], false);
    p.pose.interaction.as_mut().unwrap().weapon.kind = pose_type(&p, kind, kind);
    p
}
fn after(p: &mut Player, frames: usize) -> [f32; 2] {
    for _ in 0..frames {
        assert!(pose(p, 0.01));
    }
    p.pose.angles
}

#[test]
fn an_item_has_one_pose_at_most() {
    let mut all: Vec<u16> = POSES.iter().flat_map(|p| p.items).copied().collect();
    all.extend([HARP, WAND, DRUM, OSSORY, BEAT_BOX]);
    let count = all.len();
    all.sort_unstable();
    all.dedup();
    assert_eq!(all.len(), count);
}

#[test]
fn a_class_without_a_pose_stretches_the_fist() {
    // No item at all, and an item of another slot.
    for (slot, item, kind) in [(5, 0, 237), (5, 11384, 239), (0, 0, 236), (5, 12018, 244)] {
        let p = punching(slot, item, kind);
        assert!(p.pose.stretched().is_some(), "{item}");
    }
    // Types without a class keep theirs.
    let p = punching(5, 0, 3);
    assert_eq!(p.pose.interaction.as_ref().unwrap().weapon.kind, 3);
    assert!(!pose(&mut punching(5, 0, 3), 0.01));
}

#[test]
fn each_class_moves_its_own_arms() {
    for (slot, item, kind, frames, arms) in [
        // 1500 and 1600 degrees a second.
        (5, 16308, 237, 10, [0., 150.]),
        (5, 13368, 237, 10, [160., 0.]),
        (1, 11548, 242, 1, [50., 50.]),
        (4, 11384, 239, 1, [0., 195.]),
        (8, 12000, 248, 1, [257.7, 20.]),
        (5, 14092, 237, 3, [0., 0.]),
        (5, 12014, 237, 1, [270., 270.]),
        (5, 12866, 237, 1, [0., 12.]),
    ] {
        let mut p = punching(slot, item, kind);
        let now = after(&mut p, frames);
        for (arm, to) in now.iter().zip(arms) {
            assert!((arm - to).abs() < 0.1, "{item}: {now:?}");
        }
    }
}

#[test]
fn a_transformed_wearer_swings_no_arm() {
    let mut p = punching(5, 12016, 237);
    assert!((after(&mut p, 1)[1] - 12.5).abs() < 0.01);
    p.body.may_2019 = 1 << 21;
    assert!((after(&mut p, 1)[1] - 12.5).abs() < 0.01);
    // This one gives the punch back to the fist.
    p.clothing[5] = 12018;
    assert_eq!(pose_type(&p, 237, 237), 0);
}

#[test]
fn every_pose_keeps_finite_arms_on_both_sides() {
    let items = POSES.iter().flat_map(|p| p.items).copied();
    for item in items.chain([HARP, WAND, DRUM, OSSORY, BEAT_BOX]) {
        for (kind, slot) in (237..=248).filter_map(|k| crate::clothing::own_punches::slot(k).map(|s| (k, s))) {
            for left in [false, true] {
                let mut p = punching(slot, item, kind);
                p.facing_left = left;
                if p.pose.stretched().is_none() {
                    assert!(after(&mut p, 200).iter().all(|a| a.is_finite()), "{item}");
                }
            }
        }
    }
}

#[test]
fn clocks_drive_the_drum_and_the_hood() {
    let mut p = punching(5, DRUM, 237);
    let mut seen: Vec<_> = (0..30).map(|_| after(&mut p, 1)[0]).collect();
    seen.dedup();
    assert!([225., 270., 345.].iter().all(|a| seen.contains(a)), "{seen:?}");
    let mut p = punching(0, OSSORY, 241);
    let angles: Vec<_> = (0..60).map(|_| after(&mut p, 1)[0]).collect();
    assert!(angles.contains(&315.) && angles.contains(&225.), "{angles:?}");
}

#[test]
fn an_artifact_punches_with_the_type_of_the_back() {
    let mut p = punching(6, 11594, 246);
    assert_eq!(item(&p, 246), 11594);
    p.custom.other = 5134;
    assert_eq!(item(&p, 246), 11594);
    for id in [12432, 12434, 13268, 14028] {
        p.custom.other = id;
        assert_eq!((item(&p, 246), item(&p, 245)), (id, 0));
    }
}
