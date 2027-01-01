// SPDX-License-Identifier: MIT
use super::*;
use crate::particle_v2::{Birth, EmitterVars};

const TARGET: [f32; 2] = [1064., 485.];

/// A player with its feet at (1000, 500).
fn wearing(item: u16) -> Player {
    let mut p = crate::avatar::tests::scene().2;
    (p.size, p.position, p.facing_left) = ([20., 30.], [990., 470.], false);
    p.clothing = [0; 9];
    p.clothing[HAND] = item;
    (p.pose.angles, p.pose.interaction) = ([0.; 2], None);
    p
}
fn sent(p: &Player, count: i32) -> Vec<(Option<Arc<Recipe>>, Emit)> {
    let mut out = Sent::default();
    assert!(start(p, p.looks()[HAND], TARGET, count, &mut Rand::seeded(1), &mut out));
    out.0
}
fn particle(recipe: &Recipe, emit: &Emit) -> ParticleSettings {
    let mut vars = EmitterVars {
        pos: emit.at,
        particle_target: emit.target,
        particles_frames: emit.frames.unwrap_or_default(),
        ..EmitterVars::default()
    };
    let rand = &mut Rand::seeded(1);
    (recipe.emitter)(&mut vars, rand);
    let mut p = ParticleSettings { world_pos: emit.at, ..ParticleSettings::default() };
    (recipe.particle)(&mut p, &Birth::default(), rand);
    p
}
fn holds(p: &mut Player, dt: f32) -> Vec<Emit> {
    let mut held = Vec::new();
    hold(p, dt, &mut held);
    held.into_iter().map(|h| h.1).collect()
}

#[test]
fn every_weapon_starts_its_own_kinds() {
    let kinds: [(u16, &[u32]); 12] = [
        (KATANA, &[0x69c]),
        (VEINS, &[0x541]),
        (SCEPTER, &[0x69f]),
        (POLEARM, &[0x6e5]),
        (MONKEY, &[0x45c]),
        (DRUM, &[0x5f6]),
        (MIDAS, &[0x639, 0x639]),
        (ULTRAVIOLET, &[0x687]),
        (ULTRAVIOLET_BLACK, &[0x687]),
        (CLAWS, &[0x53d]),
        (FLUTE, &[0x466]),
        (SCEPTER, &[0x69f]),
    ];
    for (item, kinds) in kinds {
        let p = wearing(item);
        assert_eq!(sent(&p, 1).iter().map(|s| s.1.kind).collect::<Vec<_>>(), kinds, "{item}");
        // The kinds without a look of their own bring one.
        for (recipe, emit) in sent(&p, 1) {
            assert!(recipe.is_some() || crate::particle_v2::System::seeded(1).add(emit), "{item}");
            if let Some(recipe) = recipe {
                assert!(particle(&recipe, &emit).texture.is_some());
            }
        }
    }
    let mut out = Sent::default();
    assert!(!start(&wearing(18), 18, TARGET, 1, &mut Rand::seeded(1), &mut out));
}

#[test]
fn the_katana_throws_two_blades_in_turn_that_arrive_together() {
    let p = wearing(KATANA);
    for (count, x) in [(1, 7), (2, 8)] {
        let all = sent(&p, count);
        let (recipe, emit) = &all[0];
        assert_eq!(emit.at, [1000., 486.]);
        let p = particle(recipe.as_ref().unwrap(), emit);
        assert_eq!((p.anim_frames.clone(), p.life_time), (vec![[x, 29]], 0.4));
        assert!((p.initial_velocity[0] * 0.4 - 64.).abs() < 0.01);
    }
}

#[test]
fn the_mummy_hits_a_corner_for_each_quarter_of_health() {
    let corners = [None, Some(1.), Some(0.75), Some(0.6), Some(0.5), Some(0.25), Some(0.)].map(corner);
    assert_eq!(corners, [[0., 0.], [8., 8.], [8., 8.], [8., -8.], [-8., 8.], [-8., -8.], [-8., -8.]]);
    let mut p = wearing(MUMMY);
    assert_eq!(holds(&mut p, 0.016)[0].kind, 0x559);
    p.pose.interact(TARGET, false);
    for (elapsed, x) in [(0., 993.), (0.1, 1028.5), (1., 1064.)] {
        p.pose.interaction.as_mut().unwrap().elapsed = elapsed;
        let whip = holds(&mut p, 0.016)[1];
        assert_eq!((whip.kind, whip.target), (0x557, TARGET));
        assert!((whip.at[0] - x).abs() < 0.01, "{:?}", whip.at);
    }
}

#[test]
fn worn_lights_go_out_where_the_original_hides_them() {
    let mut p = wearing(VEINS);
    let kinds: Vec<_> = holds(&mut p, 0.016).iter().map(|e| e.kind).collect();
    assert_eq!(kinds, [0x53f, 0x540, 0x53f, 0x540]);
    p.clothing[1] = STEALTH_DEVICE;
    assert!(holds(&mut p, 0.016).is_empty());
    p.clothing[1] = 0;
    p.body.may_2019 = 1 << 23;
    assert!(holds(&mut p, 0.016).is_empty());
    assert!(holds(&mut wearing(MIDAS), 0.016).is_empty());
}

#[test]
fn the_blades_leave_the_spear_circle_the_target_and_come_back() {
    let mut p = wearing(SPEAR);
    assert!(holds(&mut p, 0.05).is_empty() && !bare_shaft(&p));
    p.pose.interact(TARGET, false);
    let kinds: Vec<_> = holds(&mut p, 0.05).iter().map(|e| e.kind).collect();
    assert_eq!(kinds, [0x564, 0x563, 0x563, 0x563, 0x563]);
    assert!(bare_shaft(&p));
    for _ in 0..8 {
        holds(&mut p, 0.05);
    }
    // All four are within 16 pixels of the target and the flash is over.
    let at = holds(&mut p, 0.05);
    assert_eq!(at.len(), 4);
    for e in at {
        assert!((e.at[0] - TARGET[0]).hypot(e.at[1] - TARGET[1]) < 16.1, "{:?}", e.at);
    }
    let fig = Figure { center: 1000., bottom: 500., tint: [255; 4], shadow: false, ms: 0 };
    assert_eq!(blades(&p, fig).iter().map(|b| b.cell).collect::<Vec<_>>(), [[10, 1], [11, 1], [12, 1], [13, 1]]);
    p.pose.interaction = None;
    for _ in 0..7 {
        holds(&mut p, 0.05);
    }
    assert!(!bare_shaft(&p) && blades(&p, fig).is_empty());
}

#[test]
fn the_clouds_of_the_claws_outlast_the_moon() {
    let mut p = wearing(CLAWS);
    p.pose.interact(TARGET, false);
    for _ in 0..60 {
        crate::clothing::timed::update(&mut p, 0.05);
    }
    assert_eq!((holds(&mut p, 0.05)[0].kind, holds(&mut p, 0.05)[0].variant), (0x53e, 1));
    p.pose.interaction = None;
    assert_eq!(holds(&mut p, 1.)[0].variant, 0);
    assert!(holds(&mut p, 1.).is_empty());
}

#[test]
fn a_tune_is_not_started_over() {
    let mut state = State::default();
    assert_eq!([1, 1000, 2002].map(|t| state.quiet(DRUM, t)), [false, true, false]);
    assert!(!state.quiet(KATANA, 2003));
}

#[test]
fn the_freeze_ray_aims_at_the_height_of_the_health_once() {
    let (mut world, db, mut p) = crate::avatar::tests::scene();
    (p.clothing, p.pose.interaction) = ([0; 9], None);
    p.clothing[HAND] = FREEZE_RAY;
    let index = crate::interaction::index(&world, [2, 1]).unwrap();
    (world.tiles[index].foreground, world.tiles[index].background) = (0, 0);
    p.pose.interact([80., 48.], false);
    look(&mut p, &world, &db);
    let height = |p: &Player| p.pose.interaction.as_ref().unwrap().target[1];
    // Nothing there counts as whole, which ends at nine tenths of the tile.
    assert!((height(&p) - 32. * 1.9).abs() < 0.01);
    p.pose.interaction.as_mut().unwrap().target[1] = 40.;
    look(&mut p, &world, &db);
    assert_eq!(height(&p), 40.);
}
