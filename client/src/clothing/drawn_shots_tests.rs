// SPDX-License-Identifier: MIT
use super::*;
use crate::{clothing::own_punches::begin, particle_v2::Birth, particle_v2::EmitterVars};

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
fn sent(slot: usize, item: u16, count: i32) -> Vec<(Option<Arc<Recipe>>, Emit)> {
    let kind = [241, 242, 243, 244, 245, 237, 246, 247, 248][slot];
    begin(&mut wearing(slot, item), kind, TARGET, count, &mut Rand::seeded(1)).0
}
/// The first particle of an emitter, as its class draws it.
fn first(recipe: &Recipe, emit: Emit) -> ParticleSettings {
    let mut rand = Rand::seeded(2);
    let mut vars = EmitterVars {
        particle_target: emit.target,
        particles_frames: emit.frames.unwrap_or_default(),
        variant_id: emit.variant,
        player_facing_left: emit.facing_left,
        ..EmitterVars::default()
    };
    (recipe.emitter)(&mut vars, &mut rand);
    let mut p = ParticleSettings { world_pos: emit.at, ..ParticleSettings::default() };
    (recipe.particle)(&mut p, &Birth { index: 0, counter: 0, emitter: emit.at, ..Birth::default() }, &mut rand);
    p
}

#[test]
fn every_particle_has_a_picture_and_a_life() {
    let things = [
        (CHOCOLATIER, 5, 4, 0), (RIDING_LEMBUSWANA, 3, 1, 0), (EGG_GRENADES, 5, 1, 0), (FRUIT_BRIGADE, 3, 1, 1),
        (TRIDENT, 5, 1, 0), (SOARING_BEAST, 5, 0, 2), (SPOOKY_SCEPTER, 5, 0, 3), (CORNED_BEEF, 5, 1, 1),
        (CARROT_LANCE, 5, 1, 1), (CONFETTI_POPPER, 5, 2, 0), (CRAB_CLAW, 5, 0, 1),
    ];
    for (item, slot, starts, holds) in things {
        let out = sent(slot, item, 1);
        assert_eq!(out.len(), starts, "{item}");
        let held = lasting(&wearing(slot, item), item, TARGET);
        assert_eq!(held.len(), holds, "{item}");
        if item == CORNED_BEEF {
            continue; // its looks are in the kinds' own table
        }
        let all = out.into_iter().filter_map(|(r, e)| Some((r?, e))).chain(held.into_iter().map(|(_, r, e)| (r, e)));
        for (recipe, emit) in all {
            let p = first(&recipe, emit);
            assert!(p.life_time > 0. && p.texture.is_some() && !p.anim_frames.is_empty(), "{item} {:#x}", emit.kind);
        }
    }
}

#[test]
fn candies_come_in_turn_and_burst_in_their_colour() {
    for (count, cell, colour) in [(0, [8, 7], 0), (1, [11, 7], 0), (2, [10, 7], 1), (5, [12, 7], 2), (6, [8, 7], 0)] {
        let out = sent(5, CHOCOLATIER, count);
        assert_eq!(out[0].1.frames, Some(cell));
        assert!(out[1..].iter().all(|(_, e)| e.variant == colour && e.at == [1072., 496.]));
    }
}

#[test]
fn a_thrown_egg_rises_and_then_falls() {
    let out = sent(5, EGG_GRENADES, 1);
    let p = first(out[0].0.as_ref().unwrap(), out[0].1);
    let keys = &p.curves[0].keys;
    assert!(keys[0].1[1] < 0. && keys[1].1[1] > 0., "{keys:?}");
    assert_eq!(out[0].1.at, [1016., 477.]);
}

#[test]
fn fruit_flies_in_an_arc_that_ends_at_the_target() {
    let out = sent(3, FRUIT_BRIGADE, 7);
    let (recipe, emit) = (out[0].0.as_ref().unwrap(), out[0].1);
    assert_eq!(emit.frames, Some([15, 26]));
    let p = first(recipe, emit);
    let end = |i: usize| emit.at[i] + p.initial_velocity[i] * 0.5 + p.gravity_vector[i] * 0.125;
    assert!((end(0) - TARGET[0]).abs() < 0.01 && (end(1) - TARGET[1]).abs() < 0.01);
}

#[test]
fn a_claw_and_its_trail_have_one_colour_and_papers_land_on_the_tile() {
    let p = wearing(5, CRAB_CLAW);
    let (_, recipe, emit) = lasting(&p, CRAB_CLAW, TARGET).remove(0);
    let claw = first(&recipe, emit);
    let end = [0, 1].map(|i| claw.world_pos[i] + claw.initial_velocity[i] * claw.life_time);
    assert!((end[0] - TARGET[0]).abs() < 3.01 && (end[1] - TARGET[1]).abs() < 3.01);
    let trail = recipe.secondary.as_ref().unwrap();
    let after = first(trail, Emit { variant: claw.anim_frames[0][0], ..emit });
    assert_eq!((after.anim_frames[0], after.life_time), ([claw.anim_frames[0][0], 15], 0.3));

    let out = sent(5, CONFETTI_POPPER, 1);
    assert_eq!((out[0].1.at, out[0].1.target, out[1].1.at), ([1018., 481.], [1072., 496.], [1072., 496.]));
    let mut vars = EmitterVars::default();
    (out[1].0.as_ref().unwrap().emitter)(&mut vars, &mut Rand::seeded(1));
    assert_eq!((vars.particles_per_emission, vars.particles_to_emit, vars.life_time), (8, 4, 0.3));
}
