// SPDX-License-Identifier: MIT
use super::*;

const TARGET: [f32; 2] = [1070., 480.];

/// A player with its feet at (1000, 500).
fn wearing(slot: usize, item: u16) -> Player {
    let mut p = crate::avatar::tests::scene().2;
    (p.size, p.position, p.facing_left) = ([20., 30.], [990., 470.], false);
    p.clothing = [0; 9];
    p.clothing[slot] = item;
    p
}
fn kinds(all: &[(u32, Emit)]) -> Vec<u32> {
    all.iter().map(|(_, e)| e.kind).collect()
}

#[test]
fn the_eye_shoots_over_the_head() {
    let mut p = wearing(4, EYE_OF_BALOR);
    let all = held(&p, EYE_OF_BALOR, TARGET);
    assert_eq!(kinds(&all), [0x474, 0x475]);
    assert_eq!((all[0].1.at, all[0].1.offset, all[1].1.offset), ([1000., 500.], [0., -24.], [4., -24.]));
    p.clothing[SHIRT] = 0x6f4;
    p.facing_left = true;
    assert_eq!(held(&p, EYE_OF_BALOR, TARGET)[0].1.at, [987., 474.]);
}

#[test]
fn five_drones_fire_from_the_side_of_the_target() {
    let p = wearing(4, NEUROVISION);
    let all = held(&p, NEUROVISION, TARGET);
    assert_eq!(kinds(&all), [0x4bf, 0x4bf, 0x4bf, 0x4bf, 0x4bf, 0x4c0]);
    assert_eq!((all[0].1.at, all[1].1.at), ([1003., 445.], [973., 465.]));
    assert_eq!(held(&p, NEUROVISION, [900., 480.])[0].1.at, [997., 445.]);
    assert_eq!((all[0].1.frames, held(&p, NEUROVISION_DARK, TARGET)[0].1.frames), (Some([5, 22]), Some([15, 22])));
    let mut p = p;
    for (solid, kind, row) in [(false, 0x4c2, 23), (true, 0x4c1, 22)] {
        p.clothing_punches.weapons.set_solid(solid);
        let hit = drones_hit(&p, NEUROVISION_DARK, TARGET);
        assert_eq!((hit.kind, hit.at, hit.frames), (kind, TARGET, Some([16, row])));
    }
}

#[test]
fn the_thief_fires_only_when_there() {
    let mut p = wearing(4, CRIMSON_MASK);
    assert!(held(&p, CRIMSON_MASK, TARGET).is_empty());
    (p.pet.item, p.pet.pos, p.pet.left) = (CRIMSON_MASK, [960., 450.], false);
    assert_eq!(held(&p, CRIMSON_MASK, TARGET)[0].1.at, [988., 427.]);
    p.pet.left = true;
    assert_eq!(thief(&p), [932., 427.]);
}

#[test]
fn the_wings_burn_only_for_their_own_punch() {
    let mut p = wearing(BACK, SCORCHED_WINGS);
    assert!(wings(&p, TARGET).is_none());
    p.extra.punch_type = FALL_WINGS;
    let (_, _, emit) = wings(&p, TARGET).unwrap();
    assert_eq!((emit.kind, emit.at, emit.offset), (0x6d3, [1000., 500.], [0., -24.]));
    let mut flying = ParticleSettings { world_pos: [1000., 476.], ..ParticleSettings::default() };
    flame(&mut flying, TARGET, [1.; 2], &mut Rand::seeded(1));
    let end = [0, 1].map(|i| flying.world_pos[i] + flying.initial_velocity[i] * flying.life_time);
    assert!((end[0] - TARGET[0]).abs() < 0.01 && (end[1] - TARGET[1]).abs() < 0.01);
    assert_eq!((flying.world_pos[0] - 1000.).abs(), 20.);
    assert_eq!((flying.secondary.kind, flying.secondary.at_end), (0x6d4, true));
    p.state[0] = 0x10000;
    assert!(wings(&p, TARGET).is_none(), "a ghost has no particles");
}

#[test]
fn the_wolf_leaps_and_comes_back() {
    let mut p = wearing(PANTS, 11706);
    (p.pet.item, p.pet.pos) = (11706, [970., 500.]);
    p.pose.interact(TARGET, false);
    p.pose.interaction.as_mut().unwrap().weapon.fired = WOLF;
    for _ in 0..25 {
        leap(&mut p, 0.01);
    }
    // From (970, 468) to 16 above the target.
    assert_eq!(p.clothing_punches.wolf.offset, [100., -4.]);
    let (_, sparkles) = p.v2.held.pop().unwrap();
    assert_eq!((sparkles.kind, sparkles.at, sparkles.variant), (0x485, [1070., 464.], 1));
    p.pose.interaction = None;
    for _ in 0..25 {
        leap(&mut p, 0.01);
    }
    assert_eq!(p.clothing_punches.wolf.offset, [0.; 2]);
    p.v2.held.clear();
    leap(&mut p, 0.01);
    assert!(p.v2.held.is_empty());
}
