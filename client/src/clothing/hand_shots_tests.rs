// SPDX-License-Identifier: MIT
use super::*;

const TARGET: [f32; 2] = [1064., 485.];

/// A player with its feet at (1000, 500), 30 pixels high.
fn wearing(slot: usize, item: u16) -> Player {
    let mut p = crate::avatar::tests::scene().2;
    (p.size, p.position, p.facing_left) = ([20., 30.], [990., 470.], false);
    p.clothing = [0; 9];
    p.clothing[slot] = item;
    p.pose.angles = [0., -90.];
    p
}

#[test]
fn every_emitter_has_a_look() {
    let text = include_str!("../particle_v2/kinds.txt");
    let known =
        |kind: u32| text.lines().any(|l| l.starts_with(&format!("{kind} ")) && !l.trim_end().ends_with('|'));
    for item in [10952, 10954, PIG, 10960, HARP, PHASERS, STREET_RABBIT, MIGHTY_GAUNTLETS, DAGGER_OF_TIME, JELLYFISH] {
        let held = lasting(&wearing(HAND, item), item, TARGET);
        assert!(!held.is_empty(), "{item}");
        for (_, emit) in held {
            assert!(known(emit.kind), "{item} {:#x}", emit.kind);
            assert!(emit.at[0].is_finite() && (emit.at[0] - 1000.).abs() < 100., "{item} {emit:?}");
        }
    }
    for item in [ROSE_RIFLE, SPIDER_SNIPER] {
        let (held, once) = from_hand(&mut wearing(HAND, item), TARGET);
        let all: Vec<_> = held.into_iter().map(|(_, emit)| emit).chain(once).collect();
        assert!(!all.is_empty() && all.iter().all(|e| known(e.kind) && e.at[0] > 1010.), "{all:?}");
    }
    assert!(known(0x518) && known(0x546) && known(0x547));
}

#[test]
fn the_rose_rifle_fires_four_times_a_second() {
    let mut p = wearing(HAND, ROSE_RIFLE);
    let mut salvos = 0;
    for frame in 0..60 {
        p.pose.clock = 5000 + frame * 1000 / 60;
        salvos += usize::from(!from_hand(&mut p, TARGET).1.is_empty());
    }
    assert_eq!(salvos, 4);
}

#[test]
fn a_tonfa_shoots_along_the_line_to_the_target() {
    let p = wearing(HAND, 10952);
    let (kind, at) = tonfa(&p, &Stand::of(&p), 10952, TARGET).unwrap();
    assert_eq!(kind, 1005);
    // From eight pixels behind the chest, twenty towards a target at its height; the arm is not past 180.
    let from = [992., 493.];
    assert!((length(from, at) - 20.).abs() < 0.01 && (bearing(from, at) - bearing(from, TARGET)).abs() < 0.01);
    assert!(tonfa(&p, &Stand::of(&p), 10956, TARGET).is_none());
}
fn length(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

#[test]
fn master_magic_throws_three_symbols_in_turn() {
    let p = wearing(HAND, 0);
    for count in 1..5 {
        let mut out = Sent::default();
        assert!(start(&p, 12434, TARGET, count, &mut out));
        assert_eq!(crate::punch_emitters::finish(&p, out.0[0].1).net_id, count % 3);
        assert_eq!((out.0[0].1.variant, out.0[1].1.at), (12434, [1000., 508.]));
    }
}
