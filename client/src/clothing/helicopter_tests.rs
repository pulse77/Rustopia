// SPDX-License-Identifier: MIT
use super::*;
use crate::clothing::own_punches::begin;

const TARGET: [f32; 2] = [1064., 485.];

fn wearing(item: u16, solid: bool) -> Player {
    let mut p = crate::avatar::tests::scene().2;
    (p.size, p.position, p.facing_left, p.grounded) = ([20., 30.], [990., 470.], false, true);
    (p.clothing, p.velocity) = ([0; 9], [0.; 2]);
    p.clothing[5] = item;
    p.pose.angles = [0., 270.];
    p.clothing_punches.weapons.set_solid(solid);
    p
}
fn first(recipe: &Recipe, emit: &Emit, index: i32) -> ParticleSettings {
    let mut p = ParticleSettings { world_pos: emit.at, ..ParticleSettings::default() };
    let birth = Birth { index, counter: index, emitter: emit.at, scale: [1.; 2], parent: None };
    (recipe.particle)(&mut p, &birth, &mut Rand::seeded(2));
    p
}
fn punch(item: u16, solid: bool) -> Vec<(Option<Arc<Recipe>>, Emit)> {
    begin(&mut wearing(item, solid), 237, TARGET, 1, &mut Rand::seeded(1)).0
}

#[test]
fn only_the_royal_one_sends_a_missile_and_only_at_a_block() {
    assert_eq!([punch(PLAIN, true).len(), punch(ROYAL, false).len(), punch(ROYAL, true).len()], [1, 1, 2]);
    let out = punch(ROYAL, true);
    let (Some(bullet), at) = (&out[0].0, &out[0].1) else { panic!() };
    let p = first(bullet, at, 0);
    let end = [0, 1].map(|i| p.world_pos[i] + p.initial_velocity[i] * p.life_time);
    assert!((end[0] - TARGET[0]).abs() < 0.01 && (end[1] - TARGET[1]).abs() < 0.01);
    let (Some(missile), at) = (&out[1].0, &out[1].1) else { panic!() };
    let p = first(missile, at, 0);
    assert!(p.is_homing_missile && p.life_time == 0.25 && missile.secondary.is_some());
}

#[test]
fn the_rotor_raises_dust_on_the_ground_and_a_jump_more_of_it() {
    let mut p = wearing(PLAIN, false);
    let run = |p: &Player, jumped: bool| {
        let mut held = Vec::new();
        update(p, &Seen::of(p), jumped, &mut Rand::seeded(3), &mut held);
        held
    };
    let held = run(&p, false);
    assert_eq!(held.iter().map(|h| h.1.runs_on).collect::<Vec<_>>(), [false, true, true]);
    let sides = [0, 1].map(|i| first(held[0].2.as_ref().unwrap(), &held[0].1, i).initial_velocity[0]);
    assert_eq!(sides, [20., -20.]);
    p.grounded = false;
    let held = run(&p, true);
    assert_eq!(held.iter().map(|h| h.1.runs_on).collect::<Vec<_>>(), [false, false]);
    p.clothing[5] = 0;
    assert!(run(&p, true).is_empty());
}
