use super::*;
use crate::particle_v2::Birth;

/// The `index`th particle of an emission.
fn born(look: ParticleFn, index: i32) -> ParticleSettings {
    let mut p = ParticleSettings::default();
    let birth = Birth { index, counter: index, emitter: [0.; 2], ..Birth::default() };
    look(&mut p, &birth, &mut Rand::seeded(3));
    p
}
fn curve(p: &ParticleSettings, field: Field) -> Vec<(f32, f32)> {
    let curve = p.curves.iter().find(|c| c.field == field).unwrap();
    curve.keys.iter().map(|(at, v)| (*at, v[0])).collect()
}
const RIGHT: f32 = 1.;
const LEFT: f32 = -1.;
const STILL: [f32; 2] = [0.; 2];

#[test]
fn puffs_leave_behind_the_wearer() {
    for (dir, behind) in [(RIGHT, -1.), (LEFT, 1.)] {
        for look in [fabulous_puff, koach_puff, lembuswana_puff] {
            let p = born(look(dir, STILL), 0);
            let speed = p.initial_velocity[0].hypot(p.initial_velocity[1]);
            assert!((39.9..60.1).contains(&speed) && p.initial_velocity[0] * behind > 0.);
            assert_eq!(curve(&p, Field::Alpha), [(0., 1.), (1., 0.)]);
        }
    }
    let p = born(fabulous_puff(RIGHT, STILL), 0);
    assert_eq!((p.texture.as_deref(), p.anim_frames), (Some("game/particles10.rttex"), vec![[12, 9]]));
}

#[test]
fn water_flies_up_and_away() {
    let right = born(splash::<true>(RIGHT, STILL), 0).initial_velocity;
    let left = born(splash::<false>(RIGHT, STILL), 0).initial_velocity;
    assert!(right[0] > 0. && right[1] < 0. && left[0] < 0. && left[1] < 0.);
    assert!(born(wake(RIGHT, STILL), 0).initial_velocity[0] < 0.);
    assert!(born(wake(LEFT, STILL), 0).initial_velocity[0] > 0.);
    let bubble = |index| born(bubbles(RIGHT, STILL), index);
    assert_eq!([bubble(0).world_pos[0], bubble(1).world_pos[0]], [14., -14.]);
    assert!(bubble(0).initial_velocity[1] < 0. && !bubble(0).anim_loop);
}

#[test]
fn the_particles_of_one_emission_differ_by_their_number() {
    let wave = |index| born(waves(RIGHT, STILL), index);
    assert_eq!([wave(0).world_pos, wave(1).world_pos], [[30., 4.], [-30., 4.]]);
    assert_eq!(wave(1).initial_velocity, STILL);
    assert!(wave(2).initial_velocity[0] >= 35. && wave(3).initial_velocity[0] <= -35.);
    assert_eq!(wave(0).anim_frames.len(), 4);

    let streak = |index| born(light_trail(LEFT, [-50., 0.]), index);
    assert_eq!([0, 1, 2, 3].map(|i| streak(i).world_pos[0]), [-24., -8., 8., 24.]);
    assert!((streak(0).initial_angle.abs() - 180.).abs() < 1e-3 && streak(0).flip_y);
    assert_eq!([streak(0).anim_frames[0], streak(4).anim_frames[0]], [[29, 31], [30, 31]]);

    let ghost = |index| born(orbit_ghosts(RIGHT, STILL), index);
    assert_eq!([ghost(0).anim_frames[0], ghost(1).anim_frames[0]], [[8, 6], [12, 6]]);
    assert!((ghost(1).orbit_start - 0.22).abs() < 1e-5);
}

#[test]
fn petals_blow_against_the_movement() {
    let p = born(petals::<1>(RIGHT, [0., 90.]), 0);
    assert!(p.initial_velocity[0].abs() <= 10. && (-90. ..=-40.).contains(&p.initial_velocity[1]));
    assert_eq!(p.anim_frames[0][1], 1);
    assert!(born(petals::<2>(RIGHT, STILL), 0).initial_velocity.iter().all(|v| v.is_finite()));
}

#[test]
fn the_right_spirit_wing_mirrors_the_left() {
    let left = born(spirit_smoke::<false, 24>(RIGHT, STILL), 0);
    let right = born(spirit_smoke::<true, 24>(RIGHT, STILL), 0);
    assert_eq!([left.render_alignment, right.render_alignment], [RIGHT_CENTER, LEFT_CENTER]);
    assert_eq!((left.flip_y, right.flip_y, left.anim_frames.len()), (false, true, 8));
    assert_eq!(born(spirit_ground::<true, 25>(RIGHT, STILL), 0).initial_velocity, [80., 0.]);
}
