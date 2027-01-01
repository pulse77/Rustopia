// SPDX-License-Identifier: MIT
//! What the particles of worn items look like whose classes describe them themselves, in the
//! callbacks they hand to `UpdateEmitterCallback`. `clothing::emitters` says when and where.
//!
//! Evidence: 5.43 only, unverified in 5.63; each function names the 5.43 one it was read from.

use crate::{
    clothing::emitters::{burst, paint},
    emotes::Rand,
    particle_v2::{
        Curve, Field, ParticleSettings,
        settings::{ADDITIVE, CENTER, LEFT_CENTER, PREMULTIPLIED, ParticleFn, RIGHT_CENTER},
    },
};

/// `eAlignment`: the picture hangs below its place, or stands on it.
const UPPER_CENTER: i32 = 5;
const DOWN_CENTER: i32 = 2;
const PARTICLES_10: &str = "game/particles10.rttex";
const PARTICLES_11: &str = "game/particles11.rttex";
const LARGE_9: &str = "game/particles_large9.rttex";
const LARGE_10: &str = "game/particles_large10.rttex";
const LARGE_11: &str = "game/particles_large11.rttex";
const LARGE_12: &str = "game/particles_large12.rttex";
const LARGE_13: &str = "game/particles_large13.rttex";

pub(super) fn alpha(p: &mut ParticleSettings, keys: &[(f32, f32)]) {
    p.curves.push(Curve { field: Field::Alpha, keys: keys.iter().map(|&(at, v)| (at, [v; 4])).collect() });
}
pub(super) fn scale(p: &mut ParticleSettings, keys: &[(f32, f32)]) {
    p.curves.push(Curve { field: Field::Scale, keys: keys.iter().map(|&(at, v)| (at, [v; 4])).collect() });
}
pub(super) fn pair(p: &mut ParticleSettings, field: Field, keys: &[(f32, [f32; 2])]) {
    p.curves.push(Curve { field, keys: keys.iter().map(|&(at, [x, y])| (at, [x, y, 0., 0.])).collect() });
}
pub(super) fn one(p: &mut ParticleSettings, sheet: &str, cell: f32, frame: [i32; 2]) {
    paint(p, sheet, cell, [frame]);
}
/// Straight down, turned by so many degrees.
fn thrown(degrees: f32, speed: f32) -> [f32; 2] {
    let (sin, cos) = degrees.to_radians().sin_cos();
    [-sin * speed, cos * speed]
}
/// 1 for the first particle of an emission, -1 for the second, and so on.
fn side(index: i32) -> f32 {
    if index % 2 == 0 { 1. } else { -1. }
}
fn fall(p: &mut ParticleSettings, by: f32) {
    (p.gravity_vector, p.use_gravity) = ([0., by], true);
}
fn fade(p: &mut ParticleSettings, from: f32, to: f32) {
    (p.initial_alpha, p.final_alpha, p.interpolate_alpha) = (from, to, true);
}
fn widen(p: &mut ParticleSettings, from: [f32; 2], to: [f32; 2]) {
    (p.initial_scale, p.final_scale, p.interpolate_scale) = (from, to, true);
}

/// `TheEnfieldRenderObject`, 5.63 14007d170.
pub fn enfield_trail() -> ParticleFn {
    Box::new(|p, _, rand| {
        one(p, PARTICLES_11, 32., [30, 17]);
        let size = rand.float(0.1, 0.4);
        scale(p, &[(0., 0.5), (1., size)]);
        alpha(p, &[(0., 1.), (1., 0.)]);
        for (field, from, to) in
            [(Field::RotationRate, 15., 5.), (Field::Angle, rand.float(0., 360.), rand.float(0., 360.))]
        {
            p.curves.push(Curve { field, keys: vec![(0., [from; 4]), (1., [to; 4])] });
        }
        p.world_pos = [p.world_pos[0] + rand.float(-8., 8.), p.world_pos[1] + rand.float(-8., 8.)];
        (p.life_time, p.blending_mode, p.anim_frame_interval, p.in_specific_order) = (1., PREMULTIPLIED, 0.1, true);
    })
}

/// `PhoenixSicklesRenderObject::EmitBladeFlames`, 5.43 140776180.
pub fn blade_flame(leaps: bool, back: bool, side: f32) -> ParticleFn {
    Box::new(move |p, _, rand| {
        p.life_time = 0.6;
        alpha(p, &[(0., 1.), (1., 0.)]);
        p.initial_velocity = if leaps { [rand.float(30., 40.) * side, 80. / 0.6] } else { [0., -42. / 0.6] };
        p.world_pos[0] += rand.float(-9., 9.);
        p.world_pos[1] += rand.float(-4., 4.);
        if leaps {
            let keys = [(0., 0.), (0.5, 150. * side), (1., 200. * side)];
            p.curves.push(Curve { field: Field::Angle, keys: keys.iter().map(|&(at, v)| (at, [v; 4])).collect() });
        }
        p.blending_mode = PREMULTIPLIED;
        let cells = if back { [22, 23, 20, 21] } else { [20, 21, 22, 23] };
        paint(p, PARTICLES_10, 32., cells.map(|x| [x, 27]));
        (p.anim_frame_interval, p.anim_loop) = (0.1, true);
    })
}
/// A puff blown behind the wearer.
fn puff(p: &mut ParticleSettings, dir: f32, rand: &mut Rand) {
    p.life_time = 1.;
    let [x, y] = [-3. * dir, rand.float(-0.5, 0.5)];
    let speed = (rand.float(0., 10.) + 20.) * 2. / x.hypot(y);
    p.initial_velocity = [x * speed, y * speed];
    p.curves.push(Curve { field: Field::Angle, keys: vec![(0., [0.; 4]), (1., [90.; 4])] });
    scale(p, &[(0., 0.5), (1., 1.25)]);
    alpha(p, &[(0., 1.), (1., 0.)]);
    p.world_pos[1] += rand.float(-1., 1.) * 4.;
}
/// `FabulousRideRenderObject::UpdateSmokeParticle`, 140984740.
pub fn fabulous_puff(dir: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(move |p, _, rand| {
        puff(p, dir, rand);
        one(p, PARTICLES_10, 32., [12, 9]);
    })
}
/// `MonsterKoachRenderObject::UpdateSmokeParticle`, 14081dee0.
pub fn koach_puff(dir: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(move |p, _, rand| {
        puff(p, dir, rand);
        one(p, PARTICLES_11, 32., [rand.int(17, 20), 4]);
    })
}
/// `RidingLembuswanaRenderObject::EmitTrail`, 140777bd0.
pub fn lembuswana_puff(dir: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(move |p, _, rand| {
        puff(p, dir, rand);
        one(p, PARTICLES_10, 32., [26, 28]);
    })
}
/// `FabulousRideRenderObject::UpdateRaysParticle`, 140984520.
pub fn fabulous_rays(_: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(|p, _, rand| {
        p.life_time = 1.;
        p.render_alignment = DOWN_CENTER;
        one(p, LARGE_10, 64., [rand.int(10, 12), 1]);
        p.is_background_particle = true;
        p.vel_relative_to_emitter = true;
        scale(p, &[(0., 1.), (0.7, 1.75), (1., 1.75)]);
        alpha(p, &[(0., 1.), (0.7, 1.), (1., 0.)]);
    })
}
/// `SynthwaveShoesRenderObject::EmitWaves`, 1406ff640: two rings, then waves that run off.
pub fn waves(_: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(|p, birth, rand| {
        let side = side(birth.index);
        p.life_time = 1.;
        alpha(p, &[(0., 1.), (0.5, 1.), (1., 0.)]);
        p.world_pos[0] += 30. * side;
        p.world_pos[1] += 4.;
        p.flip_x = side < 0.;
        if birth.index > 1 {
            p.initial_velocity = [(rand.float(15., 30.) + rand.float(20., 40.)) * side, 0.];
        }
        p.render_alignment = DOWN_CENTER;
        let first = rand.int(0, 4);
        paint(p, LARGE_11, 64., (0..4).map(|i| [(first + i) % 4, 14]));
        (p.anim_frame_interval, p.anim_loop) = (0.1, true);
    })
}
/// The trail of the Fruit Brigade, in `AddClothingParticles` 1408576a0.
pub fn fruit_trail(dir: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(move |p, _, rand| {
        p.life_time = 0.2;
        p.flip_x = dir < 0.;
        p.initial_scale = [rand.float(0.7, 1.); 2];
        alpha(p, &[(0., 1.), (1., 0.)]);
        p.render_alignment = if dir > 0. { RIGHT_CENTER } else { LEFT_CENTER };
        one(p, PARTICLES_10, 32., [rand.int(16, 18), 29]);
        p.is_background_particle = true;
        p.blending_mode = PREMULTIPLIED;
    })
}
fn drop_of_water(p: &mut ParticleSettings, velocity: [f32; 2], gravity: f32, rand: &mut Rand) {
    p.life_time = 0.5;
    one(p, PARTICLES_10, 32., [13, 9]);
    p.initial_velocity = velocity;
    p.rotate_with_velocity = true;
    fall(p, gravity);
    widen(p, [1.; 2], [rand.float(0.1, 0.4); 2]);
}
/// `WindSurferRenderObject::EmitMovingSplash`, 1406b2050.
pub fn wake(dir: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(move |p, _, rand| {
        let degrees = if dir > 0. { rand.float(70., 180.) } else { rand.float(0., 110.) };
        let [x, y] = thrown(degrees, rand.float(80., 150.));
        drop_of_water(p, [x * dir, y * dir], 100., rand);
    })
}
/// `WindSurferRenderObject::EmitLandingSplash`, 1406b1de0, to the right or to the left.
pub fn splash<const RIGHT: bool>(_: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(|p, _, rand| {
        let degrees = if RIGHT { rand.float(190., 240.) } else { rand.float(120., 170.) };
        let velocity = thrown(degrees, rand.float(80., 150.));
        drop_of_water(p, velocity, 200., rand);
    })
}
/// Rays behind the wearer that grow and turn with each emission.
fn rays(p: &mut ParticleSettings, sheet: &str, frame: [i32; 2], size: f32, rand: &mut Rand) {
    p.vel_relative_to_emitter = true;
    p.life_time = 0.75;
    one(p, sheet, 64., frame);
    p.initial_angle = rand.float(-75., 75.);
    scale(p, &[(0., 0.75), (1., size)]);
    alpha(p, &[(0., 1.), (0.5, 1.), (1., 0.)]);
}
/// `EmitLightRays` 140777380 of the Lembuswana, `UpdateFlashParticles` 1406c42e0 of the Wings of
/// Dune and `EmitFlashParticle` 1407766c0 of the Petals of Purity.
pub fn back_rays<const SHEET: u8, const X: i32, const Y: i32>(_: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(|p, _, rand| {
        rays(p, if SHEET == 10 { LARGE_10 } else { LARGE_11 }, [X, Y], 1.75, rand);
        p.is_background_particle = true;
    })
}
/// `CelestialTendrilsRenderObject::GodRaysCallback`, 1409bb660.
pub fn tendril_rays<const Y: i32>(_: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(|p, _, rand| {
        rays(p, LARGE_13, [15, Y], 2.75, rand);
        p.in_specific_order = true;
        p.blending_mode = ADDITIVE;
    })
}
/// `CelestialTendrilsRenderObject::IdleAuraCallback`, 1409bc300.
pub fn tendril_aura<const Y: i32>(_: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(|p, _, rand| {
        p.vel_relative_to_emitter = true;
        p.in_specific_order = true;
        p.life_time = rand.float(2.3, 2.9);
        p.initial_angle = rand.float(0., 360.);
        scale(p, &[(0., 1.), (0.7, 1.45), (1., 1.45)]);
        alpha(p, &[(0., 0.), (0.3, 1.), (0.7, 1.), (1., 0.)]);
        one(p, LARGE_13, 64., [15, Y]);
        p.blending_mode = ADDITIVE;
    })
}
/// The smoke in `AddClothingParticles` 14085c290 of the Hype Train.
pub fn train_smoke(dir: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(move |p, _, rand| {
        p.life_time = 1.;
        scale(p, &[(0., 0.5), (1., 2.)]);
        alpha(p, &[(0., 1.), (0.4, 1.), (1., 0.)]);
        pair(p, Field::Velocity, &[(0., [0., -50.]), (0.2, [0., -50.]), (1., [-80. * dir, -40.])]);
        p.initial_velocity = [-30. * dir, -60.];
        p.vel_relative_to_emitter = true;
        p.initial_angle = rand.float(0., 360.);
        one(p, "game/particles6.rttex", 32., [15, 0]);
        p.is_background_particle = true;
    })
}
/// `BansheeHairRenderObject::UpdateSmokeParticle` 1409f3430 and
/// `AngelicAuraRenderObject::UpdateGodRaysParticle` 1409f04e0.
pub fn slow_rays<const X: i32, const Y: i32>(_: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(|p, _, rand| {
        p.vel_relative_to_emitter = true;
        p.is_background_particle = true;
        p.life_time = 2.5;
        p.blending_mode = PREMULTIPLIED;
        one(p, LARGE_9, 64., [X, Y]);
        p.initial_angle = rand.float(-360., 360.);
        alpha(p, &[(0., 1.), (0.75, 0.)]);
        scale(p, &[(0., 0.65), (1., 2.5)]);
    })
}
/// `HyperlightWingsRenderObject::TrailParticleCallback`, 1408a9df0: four streaks along the way
/// the wearer goes, and a spark on each.
pub fn light_trail(_: f32, velocity: [f32; 2]) -> ParticleFn {
    Box::new(move |p, birth, rand| {
        p.life_time = 0.5;
        alpha(p, &[(0., 1.), (0.3, 1.), (1., 0.)]);
        p.in_specific_order = true;
        p.world_pos[0] += (birth.index % 4) as f32 * 16. - 24.;
        if birth.index < 4 {
            one(p, PARTICLES_10, 32., [29, 31]);
            p.initial_angle = velocity[1].atan2(velocity[0]).to_degrees();
            p.flip_y = velocity[0] < 0.;
        } else {
            p.world_pos[0] += rand.float(-5., 5.);
            p.world_pos[1] += rand.float(-5., 5.);
            one(p, PARTICLES_10, 32., [30, 31]);
        }
    })
}
/// `FloatingThroneRenderObject::TrailParticleCallback`, 14097b4d0.
pub fn throne_sparkles(dir: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(move |p, birth, rand| {
        let side = side(birth.index);
        p.life_time = 1.2;
        scale(p, &[(0., 0.3), (1., 0.5)]);
        alpha(p, &[(0., 1.), (1., 0.)]);
        turn(p, rand);
        p.blending_mode = PREMULTIPLIED;
        p.initial_velocity = [-(rand.int(3, 5) as f32) * dir * side, 10.];
        p.world_pos[0] += rand.float(-4., 4.) - dir * side * 12.;
        p.world_pos[1] += rand.float(-7., -5.) - 6.;
        p.flip_x = dir < 0.;
        one(p, PARTICLES_11, 32., [26, 8]);
    })
}
/// `FloatingThroneRenderObject::EmberParticleCallback`, 140947e50.
pub fn throne_embers(dir: f32, velocity: [f32; 2]) -> ParticleFn {
    Box::new(move |p, birth, rand| {
        p.life_time = 0.5;
        scale(p, &[(0., 0.9), (1., 1.5)]);
        alpha(p, &[(0., 1.), (1., 0.)]);
        turn(p, rand);
        p.blending_mode = PREMULTIPLIED;
        let [x, y] = thrown(rand.float(-15., 15.), rand.float(80., 200.));
        p.initial_velocity = [x - velocity[0], y];
        fall(p, 100.);
        p.flip_x = dir < 0.;
        p.world_pos[0] -= side(birth.index) * dir * 12.;
        one(p, PARTICLES_11, 32., [24 + rand.int(0, 2), 8]);
    })
}
fn turn(p: &mut ParticleSettings, rand: &mut Rand) {
    let ends = [rand.float(-90., 90.), rand.float(-90., 90.)];
    p.curves.push(Curve { field: Field::Angle, keys: vec![(0., [ends[0]; 4]), (1., [ends[1]; 4])] });
}
/// `WingsDuneRenderObject::UpdateSparklesParticles`, 1406c5280, with the place that the emitter
/// takes beside either wing.
pub fn dune_sparkles(_: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(|p, _, rand| {
        p.life_time = 1.;
        p.world_pos[0] += if rand.int(0, 2) == 0 { rand.float(-26., -12.) } else { rand.float(6., 20.) };
        p.world_pos[1] += rand.float(-24., -16.) + 8.;
        fall(p, 35.);
        p.initial_scale = [rand.float(1.6, 2.); 2];
        p.initial_angle = rand.float(-360., 360.);
        alpha(p, &[(0., 1.), (0.3, 1.), (1., 0.)]);
        one(p, PARTICLES_10, 32., [28 + rand.int(0, 2), 27]);
    })
}
/// `PetalsOfPurityRenderObject::EmitJumpStampParticle`, 140777240.
pub fn petal_stamp<const X: i32>(_: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(|p, _, _| {
        p.life_time = 1.5;
        p.is_background_particle = true;
        fade(p, 1., 0.2);
        widen(p, [0.5; 2], [1.2; 2]);
        one(p, LARGE_11, 64., [X, 7]);
        p.blending_mode = PREMULTIPLIED;
    })
}
/// `PetalsOfPurityRenderObject::EmitTrailParticle`, 140778030.
pub fn petals<const Y: i32>(_: f32, velocity: [f32; 2]) -> ParticleFn {
    Box::new(move |p, _, rand| {
        p.life_time = 0.8;
        p.in_specific_order = true;
        fall(p, 50.);
        p.initial_scale = [rand.float(0.4, 0.8); 2];
        let spin = rand.float(75., 150.);
        p.initial_rotation_rate = if rand.int(0, 2) == 1 { -spin } else { spin };
        fade(p, 1., 0.1);
        let speed = rand.float(50., 80.);
        let length = velocity[0].hypot(velocity[1]).max(1e-3);
        p.initial_velocity = velocity.map(|v| rand.float(-10., 10.) - v / length * speed);
        p.initial_angle = rand.float(0., 360.);
        one(p, PARTICLES_11, 32., [rand.int(17, 20), Y]);
        p.blending_mode = PREMULTIPLIED;
    })
}
fn forged(p: &mut ParticleSettings, life: f32, from: [f32; 2], to: [f32; 2]) {
    p.vel_relative_to_emitter = true;
    p.is_background_particle = true;
    p.life_time = life;
    fade(p, 1., 0.);
    widen(p, from, to);
    p.render_alignment = UPPER_CENTER;
}
/// `SoulForgeWingsRenderObject::UpdateSpeedLineParticle`, 140744af0.
pub fn forge_line(_: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(|p, _, _| {
        forged(p, 0.3, [1., 1.], [1., 4.]);
        one(p, PARTICLES_11, 32., [20, 2]);
    })
}
/// `SoulForgeWingsRenderObject::UpdateThrustParticle`, 140745980.
pub fn forge_thrust(_: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(|p, _, _| {
        forged(p, 0.5, [1., 1.], [1., 1.5]);
        one(p, PARTICLES_11, 32., [21, 2]);
    })
}
/// `SoulForgeWingsRenderObject::UpdateTrailParticle`, 140745a70.
pub fn forge_trail(_: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(|p, _, rand| {
        forged(p, 0.5, [1., 1.], [0.8, 1.2]);
        p.initial_velocity = [0., 40.];
        p.parent_offset[0] += rand.float(-6., 6.);
        one(p, PARTICLES_11, 32., [rand.int(22, 24), 2]);
    })
}
/// `SoulForgeWingsRenderObject::UpdateCircleParticle`, 140741ba0.
pub fn forge_circle(_: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(|p, _, _| {
        forged(p, 0.4, [0.8; 2], [1.2; 2]);
        p.render_alignment = CENTER;
        one(p, LARGE_11, 64., [14, 7]);
    })
}
/// `EldritchFlameAuraRenderObject::UpdateAuraParticle`, 140981730.
pub fn eldritch_flame(_: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(|p, _, rand| {
        p.life_time = 1.5;
        p.in_specific_order = true;
        p.vel_relative_to_emitter = true;
        p.render_alignment = DOWN_CENTER;
        p.blending_mode = PREMULTIPLIED;
        alpha(p, &[(0., 0.), (0.1, 1.), (0.6, 1.), (1., 0.)]);
        scale(p, &[(0., 0.6), (1., 1.2)]);
        one(p, LARGE_10, 64., [rand.int(12, 16), 15]);
    })
}
/// `SoaringBeastRenderObject::AuraParticleCallback`, 1406fa130.
pub fn beast_aura(_: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(|p, _, _| {
        p.life_time = 1.;
        p.in_specific_order = true;
        alpha(p, &[(0., 1.), (1., 0.)]);
        scale(p, &[(0., 1.), (1., 2.)]);
        one(p, LARGE_11, 64., [8, 10]);
    })
}
/// `SoaringBeastRenderObject::TrailParticleCallback`, 14073ae20.
pub fn beast_trail(_: f32, velocity: [f32; 2]) -> ParticleFn {
    let angle = (-velocity[1]).atan2(-velocity[0]).to_degrees();
    Box::new(move |p, _, rand| {
        p.life_time = 0.5;
        p.in_specific_order = true;
        fall(p, 25.);
        p.initial_angle = angle;
        p.initial_scale = [rand.float(0.5, 1.), 0.5];
        alpha(p, &[(0., 1.), (1., 0.)]);
        p.world_pos[0] += rand.float(-12., 12.);
        p.world_pos[1] += rand.float(-20., 20.);
        one(p, PARTICLES_11, 32., [17, 3]);
    })
}
/// `SpiritWingsRenderObject::FlashParticleUpdate`, 140700800. The right wing is the mirrored one.
pub fn spirit_flash<const RIGHT: bool, const Y: i32>(_: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(|p, _, _| {
        p.life_time = 0.5;
        p.vel_relative_to_emitter = true;
        p.blending_mode = ADDITIVE;
        p.flip_x = RIGHT;
        one(p, LARGE_10, 64., [4, Y]);
        scale(p, &[(0., 0.5), (1., 1.5)]);
        alpha(p, &[(0., 1.), (1., 0.)]);
    })
}
fn wisp(p: &mut ParticleSettings, life: f32, row: i32) {
    p.life_time = life;
    p.blending_mode = ADDITIVE;
    paint(p, PARTICLES_10, 32., (7..15).map(|x| [x, row]));
    p.anim_frame_interval = 0.125;
    alpha(p, &[(0., 1.), (1., 0.)]);
}
/// `SpiritWingsRenderObject::FlashSmokeParticleUpdate`, 1407009f0.
pub fn spirit_smoke<const RIGHT: bool, const Y: i32>(_: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(|p, _, _| {
        wisp(p, 0.5, Y);
        p.vel_relative_to_emitter = true;
        p.render_alignment = if RIGHT { LEFT_CENTER } else { RIGHT_CENTER };
        p.flip_y = RIGHT;
        scale(p, &[(0., 0.5), (1., 3.)]);
    })
}
/// `SpiritWingsRenderObject::GroundSmokeParticleUpdate`, 140705cd0.
pub fn spirit_ground<const RIGHT: bool, const Y: i32>(_: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(|p, _, _| {
        wisp(p, 0.3, Y);
        p.render_alignment = DOWN_CENTER;
        p.flip_x = RIGHT;
        p.initial_velocity = [if RIGHT { 80. } else { -80. }, 0.];
        scale(p, &[(0., 1.), (1., 2.)]);
    })
}
/// `BloodmoonWings::TrailParticleCallback`, 1409e7fa0.
pub fn bat_feathers<const X: i32>(dir: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(move |p, _, rand| {
        p.life_time = 1.2;
        alpha(p, &[(0., 1.), (1., 0.)]);
        p.initial_scale = [rand.float(0.4, 0.6); 2];
        p.initial_velocity = [-20. * dir, 10.];
        p.initial_angle = rand.float(0., 360.);
        p.initial_rotation_rate = rand.float(70., 90.);
        p.world_pos[0] += rand.float(-6., 6.) - 24. * dir;
        p.world_pos[1] += rand.float(-12., 16.);
        p.is_background_particle = true;
        p.flip_x = dir < 0.;
        one(p, PARTICLES_11, 32., [rand.int(X, X + 2), 7]);
    })
}
/// `SoundwaveHelmRenderObject::EmitFlashFx`, 1406fd660.
pub fn sound_flash<const X: i32>(_: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(|p, _, _| {
        p.vel_relative_to_emitter = true;
        p.life_time = 0.4;
        p.in_specific_order = true;
        one(p, LARGE_10, 64., [X, 11]);
        pair(p, Field::Scale, &[(0., [1., 0.3]), (1., [1., 2.5])]);
        alpha(p, &[(0., 1.), (0.9, 1.), (1., 0.)]);
    })
}
/// `AztecCrownRenderObject::EmitOrbitLeaves`, 1409b3230.
pub fn orbit_leaves(_: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(|p, _, rand| {
        p.vel_relative_to_emitter = true;
        (p.apply_orbit, p.orbit_period, p.orbit_scale_variation) = (true, 3., 0.);
        p.initial_scale = [rand.float(0.3, 0.5); 2];
        p.life_time = 3.;
        let (up, down) = (rand.float(8., 13.), -rand.float(8., 13.));
        circle(p, -24., up, down);
        p.parent_offset[1] -= 9.;
        p.initial_angle = rand.float(0., 360.);
        p.initial_rotation_rate = rand.float(150., 300.);
        alpha(p, &[(0., 0.5), (0.35, 1.), (0.5, 1.), (0.75, 1.), (1., 0.5)]);
        one(p, PARTICLES_10, 32., [rand.int(18, 22), 21]);
    })
}
/// The height of an orbit over its life.
fn circle(p: &mut ParticleSettings, x: f32, first: f32, second: f32) {
    p.orbit = [x, 0.];
    let heights =
        [(0., 0.), (0.125, first), (0.375, second), (0.5, 0.), (0.625, second), (0.875, first), (1., 0.)];
    pair(p, Field::Orbit, &heights.map(|(at, y)| (at, [x, y])));
}
/// `GhastlyCrownRenderObject::EmitOrbitGhosts`, 140863cc0.
pub fn orbit_ghosts(dir: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(move |p, birth, _| {
        p.initial_scale = [0.1; 2];
        p.vel_relative_to_emitter = true;
        (p.apply_orbit, p.orbit_period, p.orbit_scale_variation) = (true, 4., 0.45);
        p.life_time = 1.5;
        p.orbit_start = 0.47 - birth.index as f32 * 0.25;
        let height = 2.5 * side(birth.index);
        circle(p, -21., height, -height);
        p.flip_x = dir < 0.;
        p.initial_alpha = 0.8;
        p.parent_offset[1] -= 9.;
        let first = 8 + birth.index % 2 * 4;
        paint(p, PARTICLES_11, 32., (first..first + 4).map(|x| [x, 6]));
        (p.anim_frame_interval, p.anim_loop) = (0.2, true);
    })
}
fn azure(p: &mut ParticleSettings, frame: i32, life: f32) {
    p.vel_relative_to_emitter = true;
    p.life_time = life;
    p.blending_mode = PREMULTIPLIED;
    one(p, LARGE_12, 64., [frame, 8]);
}
/// `MythicAzureCrownRenderObject::AuraCallback`, 1407dd0b0.
pub fn azure_aura(dir: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(move |p, _, _| {
        azure(p, 6, 1.);
        p.flip_x = dir < 0.;
        alpha(p, &[(0., 0.2), (0.5, 1.), (1., 0.)]);
        scale(p, &[(0., 0.5), (0.5, 0.65), (1., 0.8)]);
    })
}
/// `MythicAzureCrownRenderObject::AuraBehindCallback`, 1407dceb0.
pub fn azure_behind(dir: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(move |p, _, _| {
        azure(p, 6, 1.);
        p.flip_x = dir < 0.;
        p.in_specific_order = true;
        alpha(p, &[(0., 0.2), (0.5, 0.6), (1., 0.)]);
        scale(p, &[(0., 0.5), (0.5, 1.), (1., 1.2)]);
    })
}
/// `MythicAzureCrownRenderObject::PunchBoomCallback`, 1407f59c0.
pub fn azure_boom(_: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(|p, _, _| {
        azure(p, 7, 0.25);
        alpha(p, &[(0., 0.), (0.2, 1.), (1., 0.)]);
        scale(p, &[(0., 0.8), (1., 1.6)]);
    })
}
/// The dust in `AddClothingParticles` 1409ab160 of the Giga-Ears.
pub fn ear_dust(_: f32, velocity: [f32; 2]) -> ParticleFn {
    Box::new(move |p, birth, rand| {
        p.life_time = 0.8;
        scale(p, &[(0., 0.5), (1., 1.)]);
        alpha(p, &[(0., 1.), (1., 0.)]);
        let mut speed = velocity[0];
        if speed.abs() < 170. {
            speed *= 0.3 * rand.float(1., 1.3);
        }
        (p.initial_velocity, p.interpolate_velocity) = ([speed, -70.], true);
        fall(p, 140.);
        p.world_pos[0] -= side(birth.index) * rand.float(11., 19.);
        p.initial_angle = rand.float(0., 360.);
        p.initial_rotation_rate = if rand.int(0, 2) == 0 { 120. } else { -120. };
        one(p, "game/particles9.rttex", 32., [rand.int(15, 18), 0]);
    })
}
/// `NeptuneArmorRenderObject::AuraParticleCallback`, 1407dd2b0, twice as fast in a punch.
pub fn whirl<const TIMES: i32>(_: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(|p, _, rand| {
        p.life_time = 0.75;
        p.is_background_particle = true;
        p.vel_relative_to_emitter = true;
        scale(p, &[(0., 0.5), (1., 1.5)]);
        alpha(p, &[(0., 1.), (1., 0.)]);
        p.initial_rotation_rate = TIMES as f32 * rand.float(150., 200.);
        paint(p, LARGE_10, 64., (11..14).map(|x| [x, 4]));
        p.anim_frame_interval = 0.1;
    })
}
/// `NeptuneArmorRenderObject::BubblesParticleCallback`, 1407dd650.
pub fn bubbles(_: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(|p, birth, rand| {
        p.life_time = 0.75;
        p.is_background_particle = true;
        let side = side(birth.index);
        p.world_pos[0] += side * 14.;
        p.world_pos[1] -= rand.float(2., 10.);
        p.initial_velocity = thrown(180. + side * rand.float(-15., 45.), rand.float(30., 90.));
        fall(p, 200.);
        p.initial_scale = [rand.float(0.15, 0.5); 2];
        let row = 23 + rand.int(0, 2);
        paint(p, PARTICLES_10, 32., (23..32).map(|x| [x, row]));
        (p.anim_frame_interval, p.anim_loop) = (0.1, false);
    })
}
/// `BridalDressWithTrainRenderObject::TrailPetalsCallback`, 1409e8400.
pub fn bridal_petals(_: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(|p, _, rand| {
        p.life_time = 1.5;
        p.initial_scale = [rand.float(0.3, 0.4); 2];
        p.initial_rotation_rate = rand.float(-90., 90.);
        alpha(p, &[(0., 1.), (0.3, 1.), (1., 0.)]);
        let x = rand.float(-50., 50.);
        let sway = [(0., x), (0.3, x), (0.65, -1.5 * x), (1., 1.5 * x)];
        pair(p, Field::Velocity, &sway.map(|(at, x)| (at, [x, -30.])));
        fall(p, 50.);
        p.initial_angle = rand.float(0., 360.);
        p.world_pos[0] += rand.float(-8., 8.);
        p.world_pos[1] += rand.float(-4., 0.);
        one(p, PARTICLES_11, 32., [rand.int(14, 18), 15]);
        p.blending_mode = PREMULTIPLIED;
    })
}
/// `BridalDressWithTrainRenderObject::TrailSparklesCallback`, 1409e8720.
pub fn bridal_sparkles(_: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(|p, _, rand| {
        p.life_time = 1.;
        p.initial_rotation_rate = rand.float(-90., 90.);
        alpha(p, &[(0., 1.), (0.2, 0.4), (0.4, 0.8), (0.6, 0.2), (0.8, 0.6), (1., 0.)]);
        p.world_pos[0] += rand.float(-8., 8.);
        p.world_pos[1] += rand.float(-16., 0.);
        one(p, PARTICLES_11, 32., [rand.int(18, 21), 15]);
        p.blending_mode = PREMULTIPLIED;
    })
}
/// The feathers of the Feathered Scarf, 140935e80. The original names two pictures and leaves
/// the second out.
pub fn scarf_feathers(dir: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(move |p, birth, rand| {
        p.life_time = 1.;
        let speed = rand.float(20., 25.);
        p.initial_velocity = [-speed * dir, rand.float(-0.5, 0.5) * speed];
        p.initial_angle = rand.float(-45., 0.);
        p.world_pos[0] += rand.float(-12., 12.) * birth.scale[0];
        p.world_pos[1] += rand.float(-8., 8.) * birth.scale[1];
        scale(p, &[(0., 0.5), (0.5, 1.), (1., 1.)]);
        alpha(p, &[(0., 1.), (0.5, 1.), (1., 0.)]);
        p.initial_rotation_rate = rand.float(-200., 200.);
        one(p, PARTICLES_10, 32., [10, 6]);
        p.is_background_particle = true;
    })
}
/// The trail in `AddClothingParticles` 1409aee70 of Chili Con Charme.
pub fn chili_trail(_: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(|p, _, rand| {
        p.life_time = 0.3;
        widen(p, [0.5; 2], [0.7; 2]);
        alpha(p, &[(0., 1.), (1., 0.)]);
        p.render_alignment = DOWN_CENTER;
        p.is_background_particle = true;
        one(p, PARTICLES_10, 32., [rand.int(22, 24), 22]);
        p.blending_mode = PREMULTIPLIED;
    })
}
/// The fire of Chili Con Charme, 1409a0fb0.
pub fn chili_fire(dir: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(move |p, birth, rand| {
        let [sx, sy] = birth.scale;
        p.vel_relative_to_emitter = true;
        p.life_time = 0.85;
        p.initial_velocity = [0., -20. * sy];
        let (tall, wide) = (rand.float(0.5, 0.9) * sy, rand.float(0.4, 0.7) * sx);
        pair(p, Field::Scale, &[(0., [wide, tall]), (1., [wide * 1.2, tall * 1.2])]);
        p.parent_offset[0] += rand.float(-12., 12.) * sx;
        p.parent_offset[1] -= 12. * sy;
        p.initial_angle = dir;
        alpha(p, &[(0., 0.6), (0.8, 0.6), (1., 0.)]);
        p.render_alignment = DOWN_CENTER;
        p.is_background_particle = true;
        p.blending_mode = PREMULTIPLIED;
        p.flip_x = dir < 0.;
        one(p, PARTICLES_10, 32., [rand.int(22, 24), 22]);
    })
}
/// The trails of the Mantle of Deepest Winter (140812730) and the Cosmic Force (14097b2e0).
pub fn streak<const SHEET: u8, const X: i32, const Y: i32>(dir: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(move |p, _, rand| {
        p.life_time = 0.6;
        p.in_specific_order = true;
        p.flip_x = dir < 0.;
        p.initial_velocity = [-50. * dir, 0.];
        pair(p, Field::Scale, &[(0., [1., 1.3]), (1., [4., 1.3])]);
        alpha(p, &[(0., 1.), (1., 0.)]);
        one(p, if SHEET == 12 { LARGE_12 } else { LARGE_11 }, 64., [X + rand.int(0, 2), Y]);
        p.blending_mode = ADDITIVE;
    })
}
/// `MantleOfDeepestWinter::EmitHandAuraParticles`, 1407df5d0.
pub fn winter_aura(_: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(|p, _, rand| {
        p.flip_x = rand.int(0, 2) != 0;
        p.life_time = 4.;
        p.vel_relative_to_emitter = true;
        p.in_specific_order = true;
        fade(p, 1., 0.);
        scale(p, &[(0., 0.65), (0.7, 1.2), (1., 1.2)]);
        one(p, LARGE_12, 64., [11 + rand.int(0, 3), 0]);
        p.render_alignment = DOWN_CENTER;
        p.blending_mode = ADDITIVE;
    })
}
/// `CosmicForceRenderObject::AuraParticleCallback`, 1409442c0.
pub fn cosmic_aura(_: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(|p, _, _| {
        p.life_time = 1.;
        p.vel_relative_to_emitter = true;
        p.in_specific_order = true;
        alpha(p, &[(0., 1.), (0.7, 1.), (1., 0.)]);
        scale(p, &[(0., 0.75), (0.7, 1.2), (1., 1.2)]);
        paint(p, LARGE_11, 64., (5..8).map(|x| [x, 7]));
        p.anim_frame_interval = 0.1;
        p.render_alignment = DOWN_CENTER;
        p.blending_mode = ADDITIVE;
    })
}
/// `DragonFruitDragonRenderObject::DoubleJumpParticleCallback`, 140946820.
pub fn seeds(_: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(|p, birth, rand| {
        burst(p, birth, 8, rand);
        p.life_time = 0.75;
        p.vel_relative_to_emitter = true;
        p.rotate_with_velocity = true;
        p.is_background_particle = true;
        alpha(p, &[(0., 1.), (1., 0.)]);
        one(p, PARTICLES_10, 32., [rand.int(20, 23), 23]);
    })
}
/// `VolcanicPauldronsRenderObject::VolcanicPauldronsSmokeParticleCallback`, 1406c5990: a puff that
/// leaves at `TURN` degrees, and the first of its four frames.
pub fn volcano_smoke<const TURN: i32, const FRAME: i32>(dir: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(move |p, _, _| {
        let turn = TURN as f32 * dir;
        p.life_time = 1.;
        p.initial_velocity = thrown(turn, -18.);
        p.flip_x = turn > 0.;
        scale(p, &[(0., 0.5), (1., 1.5)]);
        alpha(p, &[(0., 1.), (1., 0.)]);
        paint(p, PARTICLES_10, 32., (FRAME..FRAME + 4).map(|x| [x, 23]));
        p.anim_frame_interval = 0.25;
    })
}
/// `VolcanicPauldronsSparksParticleCallback`, 1406c5c80.
pub fn volcano_sparks<const SIDE: i32, const X: i32, const Y: i32>(dir: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(move |p, _, rand| {
        let way = SIDE as f32 * dir;
        p.world_pos[0] += rand.float(-2., 6.) * way;
        p.world_pos[1] += rand.float(-4., 4.);
        p.life_time = 1.;
        p.initial_velocity = [rand.float(-5., 20.) * way, rand.float(-50., -20.)];
        fall(p, 100.);
        p.initial_angle = rand.float(0., 360.);
        scale(p, &[(0., 1.), (0.8, 0.8), (1., 0.)]);
        one(p, PARTICLES_10, 32., [rand.int(X, X + 2), Y]);
    })
}
/// `VolcanicPauldronsPunchFXParticleCallback`, 1406c5780.
pub fn volcano_burst<const X: i32>(_: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(|p, _, rand| {
        p.is_background_particle = true;
        p.life_time = 0.75;
        let speed = rand.int(50, 250) as f32;
        p.initial_velocity = thrown(rand.float(0., 360.), speed);
        p.initial_scale = [rand.float(0.5, 1.); 2];
        alpha(p, &[(0., 1.), (1., 0.)]);
        let x = [X, X + 1, X + 2, 21][rand.int(0, 4) as usize];
        one(p, PARTICLES_10, 32., [x, 22]);
    })
}
/// `PearlMoyaimorphRenderObject::UpdateSparkleParticle`: one of three glints that flicker.
pub fn pearl_glint<const X: i32, const Y: i32>(_: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(|p, _, rand| {
        p.vel_relative_to_emitter = true;
        p.render_alignment = CENTER;
        p.blending_mode = ADDITIVE;
        p.life_time = 2.;
        p.initial_rotation_rate = 840.;
        pair(p, Field::Velocity, &[(0., [0.; 2]), (0.1, [0.; 2]), (0.6, [0., -20.]), (1., [0., -40.])]);
        let mut sizes = vec![(0., 1.)];
        sizes.extend((1..10).map(|n| {
            let at = n as f32 * 0.1;
            (at, rand.float(0.01, (1. - at) * 2.))
        }));
        scale(p, &sizes);
        p.parent_offset = [rand.int(-10, 10) as f32, -10.];
        alpha(p, &[(0., 0.), (0.3, 1.), (0.8, 1.), (1., 0.)]);
        one(p, if X == 5 { PARTICLES_11 } else { PARTICLES_10 }, 32., [rand.int(X, X + 3), Y]);
    })
}
/// `MantleOfChangERenderObject::EmitSparkles`, 1407dfdf0.
pub fn moon_sparkle(dir: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(move |p, _, rand| {
        p.life_time = 2.;
        p.initial_angle = rand.float(-75., 75.);
        p.initial_rotation_rate = rand.float(150., 180.) * -dir;
        p.initial_velocity = [rand.float(15., 30.) * -dir, -rand.float(10., 20.)];
        p.world_pos[0] += rand.float(-5., 5.);
        p.world_pos[1] += rand.float(-5., 5.);
        alpha(p, &[(0., 1.), (1., 0.)]);
        let sizes = [1.5, 0.25, 1.25, 0.25, 1.25, 0.25, 1.25, 0.25, 1.25];
        scale(p, &std::array::from_fn::<_, 9, _>(|n| (n as f32 * 0.125, sizes[n])));
        one(p, PARTICLES_11, 32., [16 + rand.int(0, 2), 0]);
        p.render_alignment = CENTER;
        p.blending_mode = PREMULTIPLIED;
    })
}
/// `MantleOfChangERenderObject::EmitClouds`, 1407df1a0.
pub fn moon_cloud(dir: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(move |p, _, rand| {
        p.life_time = 2.;
        let speed = [rand.float(25., 30.) * -dir, -rand.float(5., 10.)];
        p.world_pos[0] += rand.float(-48., 0.) * -dir;
        p.world_pos[1] += rand.float(0., 10.);
        pair(p, Field::Velocity, &[(0., speed), (1., speed.map(|v| v * 1.5))]);
        scale(p, &[(0., 1.), (1., 1.75)]);
        alpha(p, &[(0., 1.), (0.75, 1.), (1., 0.)]);
        p.flip_x = dir < 0.;
        one(p, PARTICLES_11, 32., [18 + rand.int(0, 2), 0]);
        p.render_alignment = CENTER;
        p.blending_mode = PREMULTIPLIED;
    })
}

#[cfg(test)]
#[path = "emitter_callbacks_tests.rs"]
mod tests;
