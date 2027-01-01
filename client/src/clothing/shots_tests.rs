// SPDX-License-Identifier: MIT
use super::*;
use crate::clothing::own_punches::begin;

const TARGET: [f32; 2] = [1064., 485.];

/// A player with its feet at (1000, 500), 30 pixels high.
fn wearing(slot: usize, item: u16) -> Player {
    let mut p = crate::avatar::tests::scene().2;
    (p.size, p.position, p.facing_left) = ([20., 30.], [990., 470.], false);
    p.clothing = [0; 9];
    p.clothing[slot] = item;
    p.pose.angles = [0.; 2];
    p
}
fn sent(p: &mut Player, slot: usize, count: i32) -> Vec<Emit> {
    let kind = [241, 242, 243, 244, 245, 237, 246, 247, 248][slot];
    begin(p, kind, TARGET, count, &mut Rand::seeded(1)).0.into_iter().map(|(_, emit)| emit).collect()
}
fn kinds(of: &[Emit]) -> Vec<u32> {
    of.iter().map(|e| e.kind).collect()
}

#[test]
fn every_shot_has_a_look() {
    let text = include_str!("../particle_v2/kinds.txt");
    let known = |kind: u32| {
        text.lines().any(|l| l.starts_with(&format!("{kind} ")) && !l.trim_end().ends_with('|'))
    };
    let slots = [
        (ARM_BLADES, 5), (COMIDA_CRUSHER, 5), (CELESTIUS, 5), (GARUDA_AXE, 5), (HALO, 0), (ROYAL_HALO, 0),
        (BOILED_SCEPTER, 5), (DIGITAL_BOW, 5), (12344, 3), (OILLIPHEIST, 3), (WAAY_CANNON, 5), (13396, 8),
        (DISCO_FEVER, 5), (ICICLE_LANCE, 5), (CARING_BEAR, 5), (12246, 5), (SCIMITAR, 5), (ICE_SCYTHE, 5),
        (13114, 5),
    ];
    for (item, slot) in slots {
        let out = sent(&mut wearing(slot, item), slot, 1);
        assert!(!out.is_empty(), "{item}");
        for emit in out {
            assert!(known(emit.kind), "{item} {:#x}", emit.kind);
        }
    }
    for item in [11506, NIAN, OILLIPHEIST, WAAY_CANNON, FREEZE_RAY, 12246, LASER_DRILL, GUITAR, VENGEANCE] {
        let held = lasting(&wearing(5, item), item, TARGET);
        assert!(!held.is_empty(), "{item}");
        for (_, emit) in held {
            assert!(known(emit.kind), "{item} {:#x}", emit.kind);
        }
    }
}

#[test]
fn a_shot_starts_where_its_class_says() {
    let level = |item| sent(&mut wearing(5, item), 5, 1)[0];
    let celestius = level(CELESTIUS);
    // Sixteen pixels from the chest towards a target one pixel lower.
    assert!((celestius.at[0] - 1016.).abs() < 0.1 && (celestius.at[1] - 484.25).abs() < 0.1, "{celestius:?}");
    assert!((celestius.angle - 0.9).abs() < 0.1);
    assert_eq!(level(GARUDA_AXE).angle, 1.);
    assert_eq!(sent(&mut wearing(8, 13398), 8, 1)[0].at, [1000., 492.]);
    assert_eq!(sent(&mut wearing(8, 13398), 8, 1)[0].variant, 13398);
    let halo = sent(&mut wearing(0, ROYAL_HALO), 0, 1)[0];
    assert_eq!((halo.at, halo.offset, halo.frames), ([1000., 500.], [0., -36.], Some([1, 11])));
}

#[test]
fn the_scimitar_and_the_bear_take_turns() {
    for item in [SCIMITAR, CARING_BEAR] {
        let mut p = wearing(5, item);
        assert_ne!(sent(&mut p, 5, 1)[0].toggle, sent(&mut p, 5, 2)[0].toggle);
    }
}

#[test]
fn only_the_first_blow_of_the_staff_stirs_the_wind() {
    let mut p = wearing(5, 12246);
    assert_eq!(kinds(&sent(&mut p, 5, 1)), [0x508, 0x507]);
    assert!(sent(&mut p, 5, 2).is_empty());
    rest(&mut p);
    assert_eq!(sent(&mut p, 5, 3).len(), 2);
}

#[test]
fn the_gate_of_the_bats_stays_and_closes() {
    let mut p = wearing(5, VENGEANCE);
    sent(&mut p, 5, 1);
    let gate = lasting(&p, VENGEANCE, [0.; 2]);
    assert_eq!(gate[0].1.at, TARGET);
    assert_eq!(gate[2].1.target, TARGET);
    rest(&mut p);
    assert_eq!(p.clothing_punches.shots.portal, None);
}

#[test]
fn pets_shoot_only_when_they_are_there() {
    let mut p = wearing(5, GROWBY);
    assert!(lasting(&p, GROWBY, TARGET).is_empty());
    (p.pet.item, p.pet.pos) = (GROWBY, [900., 400.]);
    assert_eq!(lasting(&p, GROWBY, TARGET)[0].1.at, [900., 392.]);
}

#[test]
fn the_ray_of_the_drill_ends_in_sparks_in_the_air() {
    let mut p = wearing(5, LASER_DRILL);
    assert!(point(&p, 237).is_none());
    p.pose.interact([1064., 486.], false);
    let spark = point(&p, 237).expect("a spark");
    assert_eq!((spark.kind, spark.at), (0x4de, [1064., 486.]));
    assert!(point(&p, 248).is_none());
}
