// SPDX-License-Identifier: MIT
use super::*;
use crate::particle_v2::{Birth, EmitterVars};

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
fn sent(p: &mut Player, kind: u8, count: i32) -> Vec<(Option<Arc<Recipe>>, Emit)> {
    begin(p, kind, TARGET, count, &mut Rand::seeded(1)).0
}
/// The first particle of a recipe, as the system would start it.
fn particle(recipe: &Recipe, emit: &Emit) -> ParticleSettings {
    let mut vars = EmitterVars {
        pos: emit.at,
        particle_target: emit.target,
        particles_frames: emit.frames.unwrap_or_default(),
        variant_id: emit.variant,
        ..EmitterVars::default()
    };
    let rand = &mut Rand::seeded(1);
    (recipe.emitter)(&mut vars, rand);
    let mut p = ParticleSettings { world_pos: emit.at, ..ParticleSettings::default() };
    (recipe.particle)(&mut p, &Birth::default(), rand);
    p
}

#[test]
fn a_punch_type_belongs_to_one_slot() {
    let slots = [(237, 5), (241, 0), (242, 1), (243, 2), (244, 3), (245, 4), (246, 6), (247, 7), (248, 8)];
    for (kind, at) in slots {
        assert_eq!(slot(kind), Some(at));
    }
    assert_eq!((puncher(&wearing(5, 10952), 207), puncher(&wearing(5, 10626), 207)), (10952, 0));
    assert_eq!((slot(111), slot(240), slot(249)), (None, None, None));
    assert!(sent(&mut wearing(8, 12646), 237, 1).is_empty());
}

#[test]
fn a_transformed_avatar_throws_from_farther_out() {
    let mut p = wearing(8, 12646);
    for (word, x) in [(0, 1000.), (1 << 23, 1016.)] {
        p.body.may_2019 = word;
        let all = sent(&mut p, 248, 3);
        let emit = &all[0].1;
        assert_eq!((all.len(), emit.kind, emit.frames, emit.angle), (1, 0x56b, Some([1, 0]), 1.));
        // The target is straight ahead, so only the height varies.
        assert!((emit.at[0] - x).abs() < 0.01 && (emit.at[1] - 485.).abs() <= 6.);
        assert_eq!(emit.target, TARGET);
    }
}

#[test]
fn bayek_throws_two_things_only_when_transformed() {
    let mut p = wearing(8, 12650);
    assert!(sent(&mut p, 248, 1).is_empty());
    p.body.may_2019 = 1 << 23;
    let kinds: Vec<_> = sent(&mut p, 248, 1).iter().map(|s| s.1.kind).collect();
    assert_eq!(kinds, [0x572, 0x573]);
}

#[test]
fn the_snakes_strike_in_turn() {
    let mut p = wearing(8, 11876);
    let sides: Vec<_> = (1..4).map(|n| sent(&mut p, 248, n)[0].1.offset[0]).collect();
    assert!(sides[0] > 0. && sides[1] == -sides[0] && sides[2] == sides[0]);
}

#[test]
fn a_bow_is_drawn_with_both_arms() {
    let mut p = wearing(5, LOCKSLEY);
    let all = sent(&mut p, 237, 1);
    assert_eq!(all[0].1.kind, 0x4da);
    assert_eq!(p.pose.angles[0], p.pose.angles[1]);
    assert_eq!(voice(237, &p.clothing), Some(Voice::File("audio/arrow_thwip.wav")));
}

#[test]
fn fruit_and_school_things_arrive_at_the_target() {
    for (slot, item, kind) in [(5, 13494, 237), (6, 13688, 246), (5, ROCKET_LANCE, 237)] {
        let all = sent(&mut wearing(slot, item), kind, 4);
        let (Some(recipe), emit) = &all[0] else { panic!("{item} shapes its particles") };
        let p = particle(recipe, emit);
        for i in [0, 1] {
            let end = p.world_pos[i] + p.initial_velocity[i] * p.life_time;
            assert!((end - emit.target[i]).abs() < 0.01, "{item}");
        }
    }
    let all = sent(&mut wearing(5, 13494), 237, 1);
    let p = particle(all[0].0.as_ref().unwrap(), &all[0].1);
    assert_eq!(p.anim_frames, [[0, 24], [1, 24]]);
    let all = sent(&mut wearing(6, 13688), 246, 4);
    let p = particle(all[0].0.as_ref().unwrap(), &all[0].1);
    assert_eq!(p.anim_frames, [[28, 29]]);
}

#[test]
fn sounds_come_from_the_item_of_the_slot() {
    let mut worn = [0; 9];
    worn[4] = 11720;
    assert_eq!(voice(245, &worn), Some(Voice::Item(11720)));
    assert_eq!(voice(237, &worn), None);
}

#[test]
fn the_wand_and_the_bracelet_flash_and_shoot() {
    for (item, kinds) in [(12412, [0x55c, 0x55d]), (12184, [0x4f1, 0x4f2])] {
        let mut p = wearing(5, item);
        let all = sent(&mut p, 237, 5);
        // The flash has no end of its own, so it is held only while the punch lasts.
        let held = lasting(&p, item, TARGET);
        assert_eq!((all.len(), held.len()), (1, 1));
        assert_eq!([held[0].2.kind, all[0].1.kind], kinds);
        assert_eq!(held[0].2.at, all[0].1.at);
        assert_eq!((all[0].1.angle, all[0].1.target), (2., TARGET));
    }
}

#[test]
fn the_popsicle_and_the_sickle_are_thrown() {
    let all = sent(&mut wearing(5, 12176), 237, 1);
    assert_eq!((all.len(), all[0].1.kind, all[0].1.target), (1, 0x4e4, TARGET));
    let all = sent(&mut wearing(5, 13572), 237, 1);
    let (recipe, emit) = &all[0];
    // 16 pixels towards the target, which it reaches in 0.4 seconds.
    assert!((emit.at[0] - 1016.).abs() < 0.1 && emit.kind == 0x67e, "{emit:?}");
    let p = particle(recipe.as_ref().unwrap(), emit);
    assert!((p.world_pos[0] + p.initial_velocity[0] * 0.4 - TARGET[0]).abs() < 0.01);
    assert!((1600. ..=2000.).contains(&p.initial_rotation_rate) && !p.flip_y);
    let trail = recipe.as_ref().unwrap().secondary.as_ref().unwrap();
    assert_eq!((trail.kind, particle(trail, emit).anim_frames.len()), (0x680, 4));
}

#[test]
fn a_cloud_strikes_and_a_frog_spits() {
    let mut p = wearing(5, 12350);
    p.pet = crate::pets::Pet::worn(12350);
    let all = sent(&mut p, 237, 1);
    assert_eq!((all.len(), all[0].1.kind, all[0].1.at), (1, 0x52d, [1012., 439.]));
    let mut p = wearing(5, 14292);
    p.pet = crate::pets::Pet::worn(14292);
    p.pet.pos = [980., 500.];
    let all = sent(&mut p, 237, 1);
    let (recipe, emit) = &all[0];
    assert_eq!((emit.kind, emit.at), (0x716, [981., 486.]));
    let look = particle(recipe.as_ref().unwrap(), emit);
    assert_eq!((look.life_time, look.anim_frames), (0.2, vec![[12, 4]]));
}

#[test]
fn a_cape_booms_and_a_scepter_draws_speed_lines() {
    for (item, variant) in [(12834, 0), (12836, 1)] {
        let out = sent(&mut wearing(6, item), 246, 0);
        assert_eq!(out.iter().map(|o| (o.1.kind, o.1.variant)).collect::<Vec<_>>(), [(0x5b9, variant)]);
    }
    let out = sent(&mut wearing(HAND, 12862), 237, 0);
    assert_eq!((out.len(), out[0].1.kind, out[0].1.frames), (1, 0x59b, Some([30, 4])));
}
#[test]
fn stuffed_wings_sparkle_and_shoot() {
    let mut p = wearing(6, 12842);
    assert!(sent(&mut p, 246, 0).is_empty());
    let out = lasting(&p, 12842, TARGET);
    assert_eq!(out.iter().map(|o| o.2.kind).collect::<Vec<_>>(), [0x5ae, 0x5af]);
    assert!(out[0].2.at[1] > out[1].2.at[1]);
    let mut vars = EmitterVars::default();
    (out[0].1.emitter)(&mut vars, &mut Rand::default());
    assert_eq!(vars.particles_per_emission, 4);
}
#[test]
fn two_dogs_bark() {
    for item in [13168, 13402] {
        let mut worn = [0; 9];
        worn[HAND] = item;
        assert_eq!(voice(237, &worn), Some(Voice::File("audio/chorizobark.wav")));
    }
}
#[test]
fn what_the_replicator_throws_is_what_lands() {
    let meals: Vec<i32> = (0..5).map(dish).collect();
    assert_eq!(meals, [4, 5, 6, 7, 4]);
}

#[test]
fn a_shadow_soul_shoots_from_beyond_the_hand() {
    let mut p = crate::avatar::tests::scene().2;
    p.custom.other = 14028;
    let target = [p.position[0] + 300., p.position[1]];
    let out = begin(&mut p, 246, target, 1, &mut Rand::default()).0;
    assert_eq!(out.iter().map(|o| o.1.kind).collect::<Vec<_>>(), [0x6ea, 0x6eb]);
    let plain = out[0].1.at[0];
    p.body.may_2019 |= 1 << 27;
    let out = begin(&mut p, 246, target, 1, &mut Rand::default()).0;
    assert!((out[0].1.at[0] - plain - 16.).abs() < 1.5, "{plain} {:?}", out[0].1.at);
}

#[test]
fn the_astral_crest_sends_three_trails_in_turn() {
    let mut p = wearing(8, 14148);
    let all: Vec<_> = (1..4).map(|n| sent(&mut p, 248, n)).collect();
    for one in &all {
        let (recipe, emit) = (one[0].0.as_ref().unwrap(), &one[0].1);
        assert_eq!((emit.kind, emit.at, recipe.secondary.is_some()), (0x6fd, [1000., 453.], true));
        // Half the way in the first half of its life, and past the target at the end.
        let shot = particle(recipe, emit);
        let keys = &shot.curves[0].keys;
        let end: Vec<f32> = [0, 1].iter().map(|&i| emit.at[i] + keys[0].1[i] * 0.175 + keys[1].1[i] * 0.2625).collect();
        assert!((end[0] - 1078.3).abs() < 0.1 && (end[1] - 492.2).abs() < 0.1, "{end:?}");
    }
    let up = all.iter().map(|one| particle(one[0].0.as_ref().unwrap(), &one[0].1).initial_velocity[1]);
    let up: Vec<_> = up.map(|v| v.signum()).collect();
    assert_eq!(up, [-1., 1., 1.]);
    p.state[0] |= 1 << 16;
    assert!(sent(&mut p, 248, 1).is_empty());
}

#[test]
fn a_cannon_a_staff_and_a_dinosaur_fire() {
    let kinds = |p: &mut Player, kind| sent(p, kind, 1).iter().map(|s| s.1.kind).collect::<Vec<_>>();
    assert_eq!(kinds(&mut wearing(5, 11622), 237), [0x460, 0x45f, 0x45e]);
    assert_eq!(voice(237, &wearing(5, 11622).clothing), Some(Voice::File("audio/fireball.wav")));
    let mut staff = wearing(5, 14092);
    assert_eq!(kinds(&mut staff, 237), [0x6f9]);
    assert_eq!(sent(&mut staff, 237, 1)[0].1.at, [1024., 466.]);
    let mut dinosaur = wearing(3, 13826);
    assert_eq!(kinds(&mut dinosaur, 244), [0x6a5]);
    dinosaur.extra.seat.sitting = true;
    assert!(kinds(&mut dinosaur, 244).is_empty());
}
/// A kind without an end, sent off like a shot, would stay on the player for good.
#[test]
fn no_punch_sends_off_an_endless_emitter() {
    let kinds = include_str!("../particle_v2/kinds.txt").lines().filter(|l| !l.starts_with('#'));
    let endless: Vec<u32> = kinds
        .map(|l| l.split('|').next().unwrap())
        .filter(|l| l.contains(" inf= 1") && l.contains(" inflife= 1"))
        .map(|l| l.split(' ').next().unwrap().parse().unwrap())
        .collect();
    assert!(endless.contains(&0x5af));
    for item in [12184u16, 12412, 12842, 11994, 12870, 12862, 13688, 12866, 14220] {
        for (slot, kind) in [(HAND, 237), (6, 246)] {
            for (recipe, emit) in sent(&mut wearing(slot, item), kind, 0) {
                if recipe.is_none() {
                    assert!(!endless.contains(&emit.kind), "{item}: {:#x}", emit.kind);
                }
            }
        }
    }
}
#[test]
fn what_burns_for_a_punch_outlasts_the_fist_and_runs_on_into_the_next_punch() {
    let mut p = wearing(6, 12842);
    (p.extra.punch_type, p.pose.clock) = (246, 1000);
    let mut system = crate::particle_v2::System::seeded(1);
    let mut counts = Vec::new();
    for frame in 0..60 {
        if matches!(frame, 2 | 16 | 30) {
            p.pose.interact(TARGET, false);
            let action = p.pose.interaction.as_mut().unwrap();
            (action.begun, action.weapon.fired) = (true, 246);
        }
        // The fist is back after twelve frames.
        if matches!(frame, 14 | 28 | 42) {
            p.pose.interaction = None;
        }
        p.pose.clock += 16;
        crate::clothing::punches::update(&mut p);
        let mut v2 = std::mem::take(&mut p.v2);
        system.collect(p.net_id, &mut v2);
        system.advance(0.016);
        counts.push(system.alive().filter(|a| a.0 == 0x5ae).count());
    }
    assert!(counts[3..26].iter().all(|n| *n == 4), "{counts:?}");
    assert!(counts[28..44].iter().all(|n| *n == 8), "{counts:?}");
    assert_eq!(counts[50], 0, "{counts:?}");
}
