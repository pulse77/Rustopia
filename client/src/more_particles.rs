// SPDX-License-Identifier: MIT
//! The remaining numbered particles of 5.63: tears, hearts, stink, haze, streams, team icons,
//! splashes, fireworks, card battle signs and the like.
//! Starts, moves and sheet cells were read in 5.63 (`Particle::Init` 1408416b0, `Update`
//! 140858220, `Render` 1408467a0); sizes, opacity and the groups were read in 5.43 and their
//! constants compared with 5.63. Copies of players are not here: 0x6f and
//! 0x12e are in `small_details.rs`, 0xea and 0x18b in `state_particles.rs`, and 0x10b belongs to
//! its tile (`tile_extras_view.rs`).
use crate::{
    assets::TextureData,
    avatar::Camera,
    avatar_animation::approach_angle,
    emotes::Rand,
    items::ItemDatabase,
    particles::{Add, Particle, Scene, toward},
    render::{Canvas, Rect},
};
use std::collections::HashMap;

type Sounds = Vec<(&'static str, [f32; 2])>;
type Children = Vec<(i32, [f32; 2], Add)>;

const TEAM_ICON: i32 = 0x45;
/// The launched shells: gold in front, then its colours. They all become the first.
const SHELL: i32 = 0x15c;
const DRAGON_SHELL: i32 = 0x162;
const SPARK: i32 = 0x160;
const SMOKE: i32 = 0x161;
const LEAF: i32 = 0x180;
const PUFF: i32 = 0x14;

#[rustfmt::skip]
const KNOWN: &[i32] = &[
    4, 5, 6, 0xe, 0x13, 0x20, 0x21, 0x33, 0x36, 0x38, 0x3a, TEAM_ICON, 0x4e, 0x50, 0x52, 0x53, 0x58, 0x5d, 0x5f, 0x62,
    0x65, 0x6b, 0x71, 0x74, 0x7e, 0x82, 0x98, 0x99, 0xa9, 0xde, 0xdf, 0xe7, 0xe9, 0xec, 0xee, 0xf5, 0xf7, 0xfd, 0xff,
    0x100, 0x101, 0x102, 0x105, 0x106, 0x10c, 0x10d, 0x10f, 0x110, 0x111, 0x112, 0x118, 0x11a, 0x11e, 0x11f, 0x120,
    0x123, 0x125, 0x127, 0x129, 0x12c, 0x12f, 0x13e, 0x13f, 0x140, 0x141, 0x142, 0x145, 0x14c, 0x14e, 0x14f, 0x150,
    0x151, 0x154, 0x156, SHELL, 0x15d, 0x15e, 0x15f, SPARK, SMOKE, DRAGON_SHELL, 0x163, 0x164, 0x165, 0x169, 0x16d,
    0x16e, 0x16f, 0x171, 0x175, 0x176, 0x177, 0x178, 0x179, 0x17a, 0x17e, LEAF, 0x181, 0x185, 0x186, 0x18a,
    // These two start and draw nothing at all.
    0x124, 0x146,
];
pub fn known(kind: i32) -> bool {
    KNOWN.contains(&kind)
}
/// These find their own place instead of flying with their speed.
pub fn waits(kind: i32) -> bool {
    matches!(kind, 0x36 | 0x74)
}

fn aim(degrees: f32, far: f32) -> [f32; 2] {
    let (sin, cos) = degrees.to_radians().sin_cos();
    [cos * far, sin * far]
}
fn heading([x, y]: [f32; 2]) -> f32 {
    y.atan2(x).to_degrees()
}
fn pulse(period: f32, ms: f32) -> f32 {
    ((ms % period) / period * std::f32::consts::TAU).sin()
}
/// The spray of flames: five degrees around the aim, 20 px/s around the speed.
fn thrown(rand: &mut Rand, arg: Add) -> [f32; 2] {
    let way = aim(arg.angle + rand.float(-5., 5.), if arg.value == -1. { 0. } else { arg.value / 0.2 });
    way.map(|v| v + rand.float(-20., 20.))
}
/// Haze that narrows while it rises.
fn haze(p: &mut Particle, rand: &mut Rand, life: f32, [wide, tall]: [f32; 2]) {
    p.life = life;
    p.value = rand.float(0.9, 1.5) * wide;
    p.value2 = rand.float(0.3, 0.6) * tall;
    p.vel = [0., -20.];
    p.angle = rand.int(0, 2) as f32;
}

// ---- Groups ----

/// A random point within these distances.
fn near(rand: &mut Rand, at: [f32; 2], x: f32, y: f32) -> [f32; 2] {
    let dy = rand.float(-y, y);
    [at[0] + rand.float(-x, x), at[1] + dy]
}
/// `ParticleSystem::Add` for the types that only add others. None when `kind` is not a group.
pub fn group(kind: i32, at: [f32; 2], arg: Add, rand: &mut Rand, sounds: &mut Sounds) -> Option<Children> {
    let mut all = Children::new();
    let plain = Add::default();
    let mut sound = |file| {
        if sounds.len() < 64 {
            sounds.push((file, at));
        }
    };
    let splash = |rand: &mut Rand| (arg.angle + rand.float(-80., 80.)).rem_euclid(360.);
    match kind {
        0x95 => {
            all.extend((0..4).map(|_| (0x11, near(rand, at, 16., 10.), plain)));
            sound("audio/burn.wav");
        }
        0xe8 => all.extend((0..5).map(|_| {
            let angle = splash(rand);
            (0xe9, near(rand, at, 8., 8.), Add { angle, hit: arg.hit, ..plain })
        })),
        0x10e => all.extend((0..3).map(|i| {
            let y = at[1] - 16. + rand.float(-5., 5.);
            (0x10f, [at[0] + (i - 1) as f32 * rand.float(4., 6.), y], plain)
        })),
        // One splash in four leaves a drop.
        0x119 | 0x126 | 0x128 | 0x174 => {
            if rand.int(0, 4) == 0 {
                let angle = splash(rand);
                let far = if kind == 0x174 { 1. } else { 8. };
                let child = match kind {
                    0x119 => 0x118,
                    0x128 => 0x127,
                    _ => 0x125,
                };
                all.push((child, near(rand, at, far, far), Add { angle, ..plain }));
            }
        }
        0x121 => {
            for i in 0..8 {
                let angle = (rand.float(-20., 20.) + i as f32 * 33.75 + 135.) % 360.;
                all.push((0x11f, near(rand, at, 16., 16.), Add { angle, value: arg.value, ..plain }));
            }
            all.push((0x120, at, Add { angle: arg.angle, value: arg.value, ..plain }));
            sound("audio/bigboom.wav");
        }
        0x155 | 0x157 => {
            if kind == 0x157 {
                sound("audio/secret.wav");
            }
            for star in 0..6 {
                let delay = rand.float(0., 2.);
                let value = if star == 0 { 0.1 } else { delay };
                let angle = rand.float(0., 360.);
                let p = [at[0] + rand.float(-16., 16.), at[1] + rand.float(-16., 16.)];
                let value2 = (rand.int(0, 3) + 1) as f32;
                all.extend((0..6).map(|i| {
                    let angle = (angle + i as f32 * 60.) % 360.;
                    (kind - 1, p, Add { angle, value, value2, hit: 0 })
                }));
            }
        }
        0x167 => {
            all.extend((0..4).map(|_| (0x169, near(rand, at, 16., 16.), Add { value: 1., value2: 1., ..plain })))
        }
        _ => return None,
    }
    Some(all)
}

// ---- Starts ----

/// `p` comes with the arguments in its fields, `value2` 0 and a life of 1.
/// `screen` is the size of the camera.
pub fn init(p: &mut Particle, arg: Add, rand: &mut Rand, sounds: &mut Sounds, screen: [f32; 2]) -> bool {
    if !known(p.kind) {
        return false;
    }
    let turn = |rand: &mut Rand| rand.float(0., 360.);
    let at = p.pos;
    let mut sound = |file| {
        if sounds.len() < 64 {
            sounds.push((file, at));
        }
    };
    match p.kind {
        4 => (p.value, p.angle, p.vel) = (1., 0., [0., 3.]),
        5 => {
            p.life = 3.;
            p.value = rand.float(0.8, 1.);
            p.angle = rand.float(-10., 10.);
            p.value2 = rand.float(-60., 60.);
            let side = if arg.angle != 0. { -1. } else { 1. };
            p.vel = [side * rand.float(6., 16.), rand.float(-25., -15.)];
        }
        6 => (p.life, p.angle, p.value, p.value2) = (0.3, 0., 1., 0.1),
        0xe | 0x10f | 0x186 => {
            (p.value, p.value2, p.vel) = (0.1, 0.4, [0., -30.]);
            p.life = 1.5 + rand.float(0., 1.);
        }
        0x13 => (p.life, p.value, p.value2) = (0.5, 1., arg.value),
        0x20 | 0x62 => haze(p, rand, 1., [1.; 2]),
        0xe7 | 0x102 | 0x110 | 0x145 | 0x112 => {
            haze(p, rand, 0.75, [0.6, 0.5]);
            if p.kind == 0x112 {
                p.frame = arg.value2 as i32;
            }
        }
        0x21 => {
            p.life = 2.5;
            p.angle = 0.;
            p.value = if arg.value == 1. { 0.2 } else { 0.05 };
            p.value2 = at[0];
            p.vel = [rand.float(-10., 10.), 0.];
        }
        0x33 => {
            p.value = rand.float(0., 1.);
            p.value2 = rand.float(0.8, 1.5);
            p.vel = aim(arg.angle, 120.);
            p.life = 5.;
            p.frame = arg.value as i32;
            p.angle = (arg.angle + rand.float(-30., 30.) + 90.).rem_euclid(360.);
        }
        0x36 => {
            (p.value, p.life) = (0.01, 5.);
            p.value2 = rand.float(0., 1.);
            p.angle = turn(rand);
        }
        0x38 => {
            p.value = 0.1;
            p.value2 = rand.float(-360., 360.);
            p.angle = turn(rand);
            p.frame = rand.int(0, 4);
            p.life = 1. + rand.float(0.25, 1.);
        }
        0x3a | 0x5d | 0x100 => {
            let speed = if p.kind == 0x3a {
                (p.value, p.value2) = (2.5, 1.);
                arg.value
            } else {
                p.value = if arg.value == 0. { rand.float(0.5, 0.8) } else { arg.value };
                p.value2 = if arg.value2 == 0. { 1. } else { arg.value2 };
                if arg.hit == 0 { arg.value } else { arg.hit as f32 }
            };
            p.angle = 0.;
            p.vel = aim(arg.angle + rand.float(-5., 5.), speed);
        }
        TEAM_ICON => {
            p.value2 = 1.;
            p.angle = 0.;
            if arg.angle == 1. {
                sound("audio/metal_destroy.wav");
            }
        }
        0x4e => {
            p.angle = turn(rand);
            p.value2 = rand.float(-720., 720.);
            p.value = rand.float(0.25, 0.75);
            p.vel = [0; 2].map(|_| rand.float(-10., 10.));
        }
        0x50 => {
            p.angle = turn(rand);
            (p.life, p.value, p.value2) = (0.5, 1., 0.25);
            p.vel = if arg.value == 0. { [rand.float(-30., 30.), 40.] } else { aim(arg.angle, arg.value) };
        }
        0x52 | 0x10c | 0x171 | 0xee | 0xfd => {
            // 250 px/s down, slanted against the wearer's own speed.
            p.angle = heading([arg.angle, -250.]);
            let back = aim(p.angle, -250.);
            let mut push = [arg.angle, arg.value];
            if matches!(p.kind, 0xee | 0xfd) {
                // 140d0f9c0: the sine of a random angle.
                push = push.map(|v| v + rand.float(0., std::f32::consts::TAU).sin());
                p.value2 = arg.value2;
            }
            p.vel = [back[0] + push[0], (back[1] + push[1]).max(0.)];
            (p.life, p.value) = (0.5, 1.);
        }
        0x53 => {
            (p.life, p.value, p.value2) = (2., 0.01, 1.);
            p.hit = arg.value as i32;
        }
        0x58 => (p.value, p.life) = (1.5, 0.5),
        0x5f | 0x98 => {
            let leaf = p.kind == 0x98;
            p.life = if leaf { 2. } else { 1. };
            p.angle = turn(rand);
            p.value = 1.;
            p.value2 = if leaf { 0. } else { 0.5 };
            if rand.int(0, 10) == 0 {
                p.hit = 0;
            }
            p.vel = aim(arg.angle, 10.);
            p.frame = rand.int(0, 8);
        }
        0x65 => (p.life, p.value, p.value2, p.vel) = (0.5, 0.5, 1., [0., 150.]),
        0x6b | 0x14c | 0x17e => {
            p.start[0] = rand.int(0, 2) as f32;
            p.angle = turn(rand);
            (p.life, p.value, p.frame) = (2., 1., arg.value as i32);
            if p.frame == 0 {
                p.vel = [0; 2].map(|_| rand.float(-10., 10.));
            }
        }
        0x71 => {
            p.angle = turn(rand);
            p.value = 2.;
            p.vel = aim(arg.angle, arg.value);
        }
        0x74 => {
            (p.life, p.value, p.value2) = (2., 60., 1.);
            p.vel = [at[0], 10.];
            p.angle = turn(rand);
        }
        0x7e => {
            p.value = 1.;
            p.frame = rand.int(0, 4);
            p.angle = turn(rand);
            p.value2 = rand.float(1., 1.5);
        }
        0x82 => {
            p.value2 = 0.3;
            let left = arg.angle > 90. && arg.angle < 270.;
            p.value = if left { rand.float(-720., 0.) } else { rand.float(0., 720.) };
            p.vel = aim(arg.angle, arg.value);
            p.vel[1] -= 50.;
            p.angle = turn(rand);
        }
        0x99 => {
            let gap = [arg.angle * 32. + 16. - at[0], arg.value * 32. + 16. - at[1]];
            p.angle = heading(gap);
            (p.value, p.value2) = (gap[0].hypot(gap[1]) * 0.03125, 1.);
        }
        0xa9 => (p.value, p.life) = (1., 0.5),
        0xde => {
            (p.life, p.value, p.value2) = (0.25, arg.value * 0.03125, 0.2);
            p.hit = arg.value2 as i32;
        }
        0xdf => {
            p.angle = turn(rand);
            (p.life, p.value, p.frame) = (0.5, 0.01, arg.value as i32);
        }
        0xe9 | 0x118 | 0x125 | 0x127 => {
            p.value2 = arg.value;
            p.vel = aim(arg.angle, if arg.value == 1. { 240. } else { 60. });
        }
        0xec | 0x101 => {
            (p.life, p.value, p.value2) = (0.5, 1., arg.value);
            let back = aim(arg.angle, arg.value * 20.);
            p.pos = [at[0] - back[0], at[1] - back[1]];
        }
        0xf5 | 0x18a => {
            p.life = rand.float(2.5, 3.5);
            p.value2 = arg.value2;
            p.vel = aim(arg.angle, arg.value2);
        }
        0xf7 => {
            p.life = 30.;
            p.value = arg.value / 0.2;
            p.vel = aim(arg.angle, p.value * 0.25);
            p.frame = (p.vel[0] < 0.).into();
            sound("audio/mlaunch.wav");
        }
        0xff => {
            (p.life, p.value, p.value2) = (0.5, 0.1, 1.);
            p.vel = aim(arg.angle, -2. * arg.value);
            p.pos = [0, 1].map(|i| at[i] - p.vel[i] * 0.5);
        }
        0x106 => {
            p.value = if arg.value == 1. { 0. } else { rand.float(-10., 0.) };
            p.life = 10.;
            p.angle = rand.int(0, 2) as f32 * 180.;
            p.vel = [rand.float(-8., 8.), rand.float(-30., 30.)];
        }
        0x10d | 0x11e | 0x11f => {
            p.life = 2.;
            // The first two get a new cell in every picture.
            p.frame = if p.kind == 0x11f { rand.int(2, 5) } else { rand.int(0, 3) };
            p.value = if p.kind == 0x11f { 1. } else { 2. };
            p.angle = turn(rand);
            p.vel = aim(arg.angle, rand.float(80., 200.));
        }
        0x111 => {
            p.angle = turn(rand);
            p.life = 0.5;
        }
        0x11a => {
            p.angle = turn(rand);
            p.life = if arg.value == 1. || arg.value == 2. { 1.75 } else { 2.5 };
            p.value2 = arg.value2;
            let side = if arg.value2 == 0. { -1. } else { 1. };
            p.vel = [side * (rand.float(2., 5.) + 8.5), rand.float(-3., -1.) - 1.5];
        }
        0x120 => {
            p.priority = 0;
            sound("audio/splat.wav");
            p.value = rand.float(0.5, 1.2);
            p.value2 = 1.;
            p.angle = turn(rand);
        }
        0x129 => (p.life, p.angle) = (15., 0.),
        // They have no start of their own; a projectile that lands gives them these values.
        0x105 | 0x123 | 0x12c => {
            (p.life, p.value, p.value2) = (0.5, 1., 1.);
            p.angle = turn(rand);
            p.vel = [0., 20.];
            sound("audio/splat.wav");
        }
        0x12f => (p.life, p.value, p.value2) = (0.2, arg.value * 0.03125, 1.),
        0x13e..=0x141 => {
            (p.life, p.value, p.value2) = (2., 0., 1.);
            p.vel = [rand.float(-2., 2.), -10.];
        }
        0x142 => p.life = 0.5,
        0x14e..=0x151 | 0x16f => {
            p.angle = if p.kind == 0x16f { turn(rand) } else { 0. };
            (p.life, p.value, p.value2) = (0.4, 0.1, 1.);
            p.vel = thrown(rand, arg);
        }
        0x154 | 0x156 => {
            (p.life, p.value) = (arg.value, 0.2);
            p.frame = -arg.value2 as i32;
            p.vel = aim(arg.angle, rand.float(30., 60.));
        }
        SHELL..=0x15f | DRAGON_SHELL..=0x165 => {
            let first = if p.kind < SPARK { SHELL } else { DRAGON_SHELL };
            (p.frame, p.kind) = (p.kind - first, first);
            (p.life, p.value, p.value2) = (10., 0.25, 1.);
            p.vel = aim(arg.angle, arg.value);
            sound("audio/launch.wav");
        }
        SPARK => {
            p.life = 2.;
            p.frame = arg.value.abs() as i32;
            let speed = if arg.value >= 0. { rand.float(170., 220.) } else { rand.float(40., 170.) };
            p.vel = aim(arg.angle, speed);
            p.value = rand.float(0.7, 1.2);
            p.value2 = 1.;
        }
        SMOKE => {
            p.angle = 0.;
            p.frame = rand.int(0, 2);
            (p.life, p.value, p.value2) = (1.5, 1., 1.);
        }
        0x169 | 0x16d | 0x16e => {
            p.life = arg.value;
            match p.kind {
                0x169 => {
                    p.frame = rand.float(6., 10.) as i32;
                    p.value = rand.float(0.4, 0.6);
                }
                0x16d => p.value = 0.6,
                _ => {
                    p.frame = rand.float(13., 16.) as i32;
                    p.value = 0.1;
                }
            }
            p.value2 = rand.float(-90., 90.);
            p.angle = rand.float(-90., 90.);
            p.vel[1] = match p.kind {
                0x169 => rand.float(-150., -100.),
                0x16d if arg.value > 3. => rand.float(-screen[1] * 0.5, 0.),
                _ => 0.,
            };
            p.vel[0] = arg.angle + rand.float(-20., 20.);
        }
        0x175 => {
            (p.life, p.value) = (0.25, 1.);
            p.vel = aim(arg.angle, arg.value * 4.);
            p.angle = turn(rand);
        }
        0x176 => {
            (p.life, p.value) = (0.6, 0.4);
            p.start = [at[0] - 4., at[1] - 14.];
        }
        0x177 | 0x179 | 0x17a => {
            (p.life, p.value) = (0.8, 1.);
            p.start = [at[0], at[1] - 14.];
        }
        0x178 => {
            (p.life, p.value, p.value2) = (0.8, 1., 0.2);
            p.start = [at[0], at[1] - 48.];
        }
        LEAF => {
            p.angle = turn(rand);
            p.life = 0.5;
            p.value = rand.float(0.5, 1.);
            p.value2 = 1.;
            p.start[0] = rand.float(0., 1.);
            p.vel = [0; 2].map(|_| {
                let speed = rand.float(0.5, 1.);
                if rand.float(0., 1.) < 0.5 { -speed } else { speed }
            });
        }
        0x181 => {
            (p.life, p.value2) = (0.25, 1.);
            p.vel = aim(arg.angle, arg.value * 4.);
            p.value = rand.float(0., 0.1);
        }
        0x185 => {
            p.angle = rand.float(if arg.value == 0. { 0. } else { 180. }, 360.);
            (p.life, p.value2) = (2., 1.);
            p.value = rand.float(-720., 720.);
            p.vel = aim(p.angle, rand.float(40., 160.));
            p.frame = rand.int(0, 4);
        }
        _ => {}
    }
    true
}

// ---- Movement ----

/// Before the first move: puffs and leaves start with the speed of their player.
pub fn launch(p: &mut Particle, scene: &Scene) {
    if matches!(p.kind, 0x5f | 0x98) && p.start[1].is_finite() {
        p.start[1] = f32::NAN;
        if let Some(speed) = (scene.speed)(p.hit) {
            p.vel = [p.vel[0] + speed[0], p.vel[1] + speed[1]];
        }
    }
}

/// A flying disc: like a paper airplane, but steadier (14085e9d0). It breaks on walls.
fn disc(p: &mut Particle, dt: f32, scene: &Scene, sounds: &mut Sounds) -> bool {
    if p.hit == 2 {
        for v in &mut p.vel {
            toward(v, 0., dt * 200.);
        }
        p.value -= dt * 0.25;
        return p.value > 0.;
    }
    if (scene.solid)(p.pos) {
        (p.hit, p.value, p.life) = (2, 1., 4.);
        p.vel = p.vel.map(|v| -v / 10.);
        if sounds.len() < 64 {
            sounds.push(("audio/wood_damage.wav", p.pos));
        }
        return true;
    }
    let before = p.angle;
    p.vel = aim(before, p.value * 0.25);
    p.angle = (before + dt * p.value2).rem_euclid(360.);
    let fell = before < 90. && p.angle > 90. && p.angle < 180.;
    if p.value < 400. && (fell || before > 90. && before < 180. && p.angle < 90.) {
        (p.angle, p.value2) = (90., 0.);
    }
    let angle = p.angle;
    p.value2 += if (90. ..=270.).contains(&angle) { -dt * 50. } else { dt * 50. };
    let steep = (1. - angle.to_radians().cos().abs()) * dt;
    p.value -= dt * 15.;
    if angle < 180. {
        p.value += steep * 350.;
    } else {
        p.value -= steep * 400.;
        let slow = (p.value - 400.) * 0.6;
        if slow < 0. && angle != 270. {
            p.value2 += slow * 3.5 * dt * if angle > 270. { -1. } else { 1. };
        }
    }
    if p.value < 0. {
        p.value = 0.;
        if angle == 270. && p.value2 == 0. {
            (p.angle, p.value2) = if p.frame == 0 { (89., -90.) } else { (91., 90.) };
        }
    }
    p.value = p.value.min(700.);
    if (40. ..150.).contains(&p.angle) {
        p.value2 *= 0.9;
    }
    p.value2 = p.value2.clamp(-216., 216.);
    true
}

/// Petals, shamrocks and money swing down through the air.
fn flutter(p: &mut Particle, dt: f32, rand: &mut Rand, screen: f32) {
    let [grow, side, down] = if p.kind == 0x16e { [0.25, 20., 12.] } else { [1. / 3., 30., 5.] };
    p.value = (p.value + dt * grow).min(1.);
    p.angle += p.value2 * dt;
    if p.angle < -90. {
        p.angle = -90.;
        p.value2 = p.value2.max(0.);
    } else if p.angle > 90. {
        p.angle = 90.;
        p.value2 = p.value2.min(0.);
    }
    p.value2 += if p.angle >= 0. { -dt * 160. } else { dt * 160. };
    p.value2 += rand.float(-20., 20.) * dt;
    if p.vel[0].abs() > 40. {
        toward(&mut p.vel[0], 0., dt * screen * 0.5);
    }
    if p.vel[1] < 0. {
        toward(&mut p.vel[1], 0., dt * screen * 0.5);
    }
    p.vel[0] += rand.float(-side, side) * dt;
    p.vel[1] += dt * down;
}

fn firework(p: &mut Particle, rand: &mut Rand, sounds: &mut Sounds, children: &mut Children) {
    if sounds.len() < 64 {
        sounds.push(("audio/fire_pop.wav", p.pos));
    }
    if p.kind == SHELL {
        children.push((SMOKE, p.pos, Add { value: 1., ..Add::default() }));
    }
    // The fast sparks, then the slow ones. The rainbow shell picks a colour for each.
    for i in 0..48 {
        let colour = if p.frame == 3 { rand.int(0, 3) } else { p.frame } as f32;
        let value = if i < 32 { colour } else { -colour };
        children.push((SPARK, p.pos, Add { angle: rand.float(0., 360.), value, ..Add::default() }));
    }
}

/// Runs after the speed moved the particle and its life went down. None when it is not ours.
#[allow(clippy::too_many_arguments)]
pub fn update(
    p: &mut Particle,
    dt: f32,
    clock: f64,
    scene: &Scene,
    rand: &mut Rand,
    sounds: &mut Sounds,
    children: &mut Children,
) -> Option<bool> {
    if !known(p.kind) {
        return None;
    }
    // A player's middle and how far its picture is from it.
    let body = |id: i32| {
        let (middle, left) = (scene.player)(id)?;
        let [ahead, y] = (scene.offset)(id);
        let side = if left { -1. } else { 1. };
        Some(([middle[0] + ahead * side, middle[1] + y], left))
    };
    let spin = |p: &mut Particle, speed: f32| p.angle = (p.angle + speed * dt).rem_euclid(360.);
    match p.kind {
        4 => {
            p.vel[1] += dt * 50.;
            p.value -= dt;
        }
        5 => {
            p.value -= dt / 3.;
            p.angle += p.value2 * dt;
            if p.value <= 0. {
                return Some(false);
            }
        }
        6 => {
            p.value = if p.life >= 0.1 { 1. } else { p.value - dt * 5. };
            p.value2 += dt * 5.;
        }
        0xe | 0x10f | 0x186 => {
            p.value = pulse(1500., (p.life * 1000.).trunc());
            if p.value == 0. {
                p.value = 0.01;
            }
            p.value2 += dt;
        }
        0x13 | 0xa9 => {
            p.value -= dt * 2.;
            if p.value <= 0. {
                return Some(false);
            }
        }
        0x20 | 0x62 => {
            p.value = (p.value - dt).max(0.);
            p.value2 += dt;
        }
        0xe7 | 0x102 | 0x110 | 0x112 | 0x145 => {
            p.value = (p.value - dt / 0.75).max(0.);
            p.value2 += dt / 0.75;
        }
        0x21 => {
            if !(scene.water)(p.pos) {
                return Some(false);
            }
            p.value += dt * 0.15;
            p.vel[1] -= dt * 20.;
            p.vel[0] += dt * if p.value2 <= p.pos[0] { -12. } else { 12. };
        }
        0x33 => {
            toward(&mut p.vel[0], 0., dt * 50.);
            p.vel[1] -= dt * 100.;
            approach_angle(&mut p.angle, 0., dt * 50.);
            p.value = (p.value + dt * 2.).fract();
            p.value2 -= dt * 0.2;
            if p.value2 <= 0. {
                return Some(false);
            }
        }
        // It circles the world ever faster, closing in on a point near the top.
        0x36 => {
            spin(p, (5. - p.life) * 30.);
            let far = if p.value2 < 0. {
                p.life = p.life.min(2.);
                0.
            } else {
                p.value2
            };
            let half = scene.world[0] * 0.5;
            let way = aim(p.angle, half * far);
            p.pos = [half + way[0], scene.world[1] * 0.25 + way[1]];
            p.value2 -= dt / 5.;
            p.value += dt / 3.;
        }
        0x38 => {
            p.angle += p.value2 * dt;
            p.value2 = (p.value2 + rand.float(-100., 100.) * dt).clamp(-360., 360.);
            p.value += if p.life > 1. { dt * 3. } else { -dt * 3. };
            if p.value < 0. {
                return Some(false);
            }
        }
        0x3a => {
            p.value -= dt * 3.;
            p.value2 -= dt * 1.5;
            if p.value < 0. || p.value2 < 0. {
                return Some(false);
            }
        }
        0x5d | 0x100 => {
            p.value -= dt;
            p.value2 -= dt * 1.5;
            if p.value < 0. || p.value2 < 0. {
                return Some(false);
            }
        }
        TEAM_ICON => p.value2 += dt * 4.,
        0x4e => {
            let speed = p.value2;
            spin(p, speed);
            p.value -= dt;
            if p.value < 0. {
                return Some(false);
            }
            for v in &mut p.vel {
                toward(v, 0., dt * 20.);
            }
        }
        0x50 => {
            p.angle += dt * 360.;
            p.value -= dt * 2.;
            p.value2 -= dt * 0.5;
            if p.value <= 0. || p.value2 <= 0. {
                return Some(false);
            }
        }
        0x52 | 0x10c | 0x171 | 0xee | 0xfd => {
            let pull = if matches!(p.kind, 0xee | 0xfd) { p.value2 } else { 1. };
            p.vel[1] += dt * 100. * pull;
            p.angle = heading([-p.vel[0], p.vel[1]]).clamp(45., 135.);
            p.value -= dt;
            if p.value <= 0. {
                return Some(false);
            }
        }
        0x53 => {
            let Some((mouth, left)) = body(p.hit) else { return Some(false) };
            p.pos = [mouth[0] + if left { -8. } else { 8. }, mouth[1] - 5.];
            if p.frame > 0 {
                p.frame = if left { 2 } else { 1 };
                p.value2 -= dt * 0.125;
            } else {
                p.value += dt * 0.5;
                if p.life <= 0. {
                    if sounds.len() < 64 {
                        sounds.push(("audio/pop.wav", p.pos));
                    }
                    (p.frame, p.life, p.value, p.value2) = (1, 8., 1., 1.);
                }
            }
        }
        0x58 => {
            p.value -= dt;
            p.value2 += dt * 2.;
        }
        0x5f | 0x98 => {
            let leaf = p.kind == 0x98;
            if p.life <= 0.5 {
                p.value -= dt * 2.;
                p.value2 -= dt;
                if p.value < 0. {
                    return Some(false);
                }
            } else {
                p.value = (p.value + dt).min(1.);
                p.value2 += dt * 1.5;
                if leaf {
                    p.value2 = p.value2.min(0.5);
                }
            }
            if !leaf && let Some(speed) = (scene.speed)(p.hit) {
                p.vel = speed.map(|v| v * 0.4);
            }
            p.angle += dt
                * match leaf {
                    true if p.vel[0] <= 0. => -480.,
                    true => 480.,
                    false => 180.,
                };
        }
        0x65 => {
            p.value -= dt;
            p.value2 -= dt * 2.;
            if p.value <= 0. || p.value2 <= 0. {
                return Some(false);
            }
        }
        0x6b | 0x14c | 0x17e => {
            p.start[0] = rand.int(0, 2) as f32;
            spin(p, -720.);
            if p.life > 0.02 {
                p.value = rand.float(0.01, p.life * 0.5);
            }
            toward(&mut p.vel[0], 0., dt * 20.);
            if p.frame == 0 {
                p.vel[1] -= dt * 30.;
            }
        }
        0x71 => {
            spin(p, -720.);
            if p.life > 0.01 {
                p.value = rand.float(0.01, p.life * 2.);
            }
        }
        0x74 => {
            p.value2 -= dt * 0.5;
            if p.value2 < 0.2 {
                return Some(false);
            }
            p.pos[1] += p.vel[1] * dt;
            let speed = p.value;
            spin(p, speed);
            p.value += dt * 360.;
            p.pos[0] = p.vel[0] + aim(p.angle, 1.)[0] * p.value2 * 16.;
        }
        0x7e => {
            p.value -= dt;
            let Some((middle, _)) = body(p.hit) else { return Some(false) };
            p.pos = middle;
        }
        0x82 => {
            p.value2 -= dt * 0.25;
            if p.value2 <= 0. {
                return Some(false);
            }
            p.vel[1] += dt * 200.;
            let speed = p.value;
            spin(p, speed);
        }
        0x99 => p.value2 -= dt,
        0xde => {
            let grown = if p.life > 0.125 { 0.25 - p.life } else { p.life };
            p.value2 = (grown * 8. * p.value).max(0.2);
            let (Some((middle, left)), Some(feet)) = ((scene.player)(p.hit), (scene.feet)(p.hit)) else {
                return Some(false);
            };
            p.pos = [middle[0] + if left { 2. } else { -2. }, feet - 42.];
        }
        0xdf => {
            spin(p, -720.);
            p.value += if p.life > 0.25 { dt * 3. } else { -dt * 3. };
            if p.value <= 0. {
                return Some(false);
            }
        }
        0xe9 | 0x118 | 0x125 | 0x127 => {
            p.vel[1] += dt * 120.;
            p.angle = heading(p.vel);
        }
        0xec | 0x101 => p.value -= dt * 2.,
        0xf5 | 0x18a => {
            if p.life >= 1.5 {
                p.value += dt * 0.15;
            } else {
                // Off course it sways along its old way.
                p.value -= dt * 0.15;
                let up = !(0. ..=180.).contains(&p.angle);
                p.vel = [
                    pulse(300., (clock % 300.) as f32) * p.value2 * 0.1,
                    p.value2 * if up { -0.1 } else { 0.1 },
                ];
            }
        }
        0xf7 => {
            if !disc(p, dt, scene, sounds) {
                return Some(false);
            }
        }
        0xff => {
            p.value += dt * 2.;
            p.value2 -= dt * 2.;
            if p.value2 <= 0. {
                return Some(false);
            }
        }
        0x106 => {
            p.value += dt * 8.;
            if p.value >= 5. {
                p.value2 -= dt * 2.;
                if p.value2 <= 0. {
                    return Some(false);
                }
            } else if p.value > 0. {
                p.value2 = (p.value2 + dt * 2.).min(1.);
            }
        }
        0x10d | 0x11e | 0x11f => {
            p.vel[1] += dt * 120.;
            p.value2 += dt;
            if p.value2 > 0.15 && p.life > 0.5 {
                children.push((PUFF, p.pos, Add::default()));
                p.value2 -= 0.15;
            }
            p.angle += dt * 360.;
            p.value -= dt;
            if p.value <= 0. {
                return Some(false);
            }
        }
        0x111 => {
            p.angle = (p.angle + dt * 360.) % 360.;
            p.frame = 8 - (p.life * 16.) as i32;
        }
        0x11a => spin(p, -720.),
        0x120 => {
            if p.life < 0.1 {
                p.value2 -= dt / 5.;
                p.value -= dt / 10.;
                if p.value <= 0. || p.value2 <= 0. {
                    return Some(false);
                }
            }
        }
        0x105 | 0x123 | 0x12c => {
            p.value2 -= dt * 2.;
            p.value -= dt;
            if p.value <= 0. || p.value2 <= 0. {
                return Some(false);
            }
        }
        0x12f => p.value2 -= dt * 5.,
        0x13e..=0x141 => {
            p.value2 -= dt / 1.5;
            if p.value2 < 0.2 {
                return Some(false);
            }
            p.vel[0] += p.value * dt;
            p.vel[1] -= dt * 10.;
            p.value = (p.value + rand.float(-20., 20.) * dt).clamp(-20., 20.);
        }
        0x14e..=0x151 | 0x16f => {
            if p.kind == 0x16f {
                p.angle += dt * 720.;
            }
            p.value += dt * 5.;
            p.value2 -= dt * 2.5;
            if p.value2 < 0. {
                return Some(false);
            }
            if p.life < 0.2 {
                p.vel = [0., -60.];
            }
        }
        0x154 | 0x156 => {
            if p.frame < 0 {
                // The hit has not landed yet, so the speed must not move it.
                p.pos = [0, 1].map(|i| p.pos[i] - p.vel[i] * dt);
                if p.life <= 0. {
                    (p.frame, p.life) = (-p.frame, 0.25);
                }
            } else {
                p.value = (p.value - dt * 0.8).max(0.);
            }
        }
        SHELL | DRAGON_SHELL => {
            p.angle = heading(p.vel);
            p.vel[1] += dt * 80.;
            if p.vel[1] > 0. {
                firework(p, rand, sounds, children);
                return Some(false);
            }
        }
        SPARK => {
            p.angle = heading(p.vel);
            p.vel[1] += dt * 80.;
            for v in &mut p.vel {
                toward(v, 0., dt * 50.);
            }
            p.value = (p.value - dt * 0.5).max(0.);
            p.value2 -= dt * 0.5;
            if p.value2 <= 0. {
                return Some(false);
            }
        }
        SMOKE => {
            p.value += dt * 0.5;
            p.value2 -= dt * 0.5;
        }
        0x169 | 0x16d | 0x16e => flutter(p, dt, rand, scene.camera[0]),
        0x175 => {
            if p.frame == 0 {
                spin(p, if p.vel[0] >= 0. { 1280. } else { -1280. });
                if p.life <= 0. {
                    (p.frame, p.life) = (1, 1.);
                    p.vel = p.vel.map(|v| v * 0.25);
                }
            }
            if p.frame == 1 {
                p.value -= dt * 2.;
                if p.value <= 0. {
                    return Some(false);
                }
            }
        }
        // A blow: it flashes up large and jumps aside.
        0x176 => {
            let life = p.life;
            let large = life <= 0.1 || life > 0.2 && life <= 0.3 || life > 0.4 && life <= 0.5;
            p.value = if large { 0.8 } else { 0.4 };
            if life >= 0.4 {
                p.pos = p.start;
            } else if life >= 0.2 {
                p.pos = [p.start[0] + 8., p.start[1] - 8.];
            } else {
                p.pos[0] = p.start[0];
            }
        }
        0x177 | 0x179 | 0x17a => p.pos = p.start,
        0x178 => {
            p.pos = p.start;
            if p.life <= 0.2 {
                p.value2 = 1. - (0.2 - p.life) / 0.2;
            } else if p.life <= 0.6 {
                p.value = 0.55;
            } else {
                let done = 1. - (p.life - 0.6) / 0.2;
                p.value = 1. - done * 0.45;
                p.value2 = done * 0.8 + 0.2;
            }
        }
        LEAF => {
            spin(p, -360.);
            p.value2 = p.life * 2.;
            p.pos = [0, 1].map(|i| p.pos[i] + p.vel[i]);
        }
        0x181 => {
            p.value += dt;
            if p.value >= 0.0125 {
                p.value -= rand.float(0.01, 0.1);
                children.push((LEAF, p.pos, Add { value: 1., ..Add::default() }));
            }
        }
        0x185 => {
            for v in &mut p.vel {
                toward(v, 0., dt * 10.);
            }
            p.vel[1] += dt * 60.;
            p.value += rand.float(-100., 100.);
            let speed = p.value;
            spin(p, speed);
            p.value2 -= dt * 0.5;
            if p.value2 <= 0. {
                return Some(false);
            }
        }
        _ => {}
    }
    Some(p.life > 0.)
}

// ---- Drawing ----

/// Where a particle's point is in its picture, in parts of the width and height.
const MIDDLE: [f32; 2] = [0.5, 0.5];
const LEFT: [f32; 2] = [0., 0.5];
const TOP: [f32; 2] = [0.5, 0.];
const BOTTOM: [f32; 2] = [0.5, 1.];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// `particlesN.rttex`; 0 is the main sheet and -1 the team icons.
    pub sheet: i32,
    pub cell: [i32; 2],
    pub at: [f32; 2],
    pub scale: [f32; 2],
    pub tint: [u8; 4],
    pub angle: f32,
    /// Mirrored left to right and top to bottom.
    pub flipped: [bool; 2],
    pub additive: bool,
    pub anchor: [f32; 2],
}

/// The original picks some cells and tints anew in every picture. This number from 0 to 1
/// changes whenever the particle moved.
fn chance(p: &Particle, salt: u32) -> f32 {
    let mut n = salt.wrapping_mul(0x9e37_79b9);
    for v in [p.life, p.pos[0], p.pos[1]] {
        n = (n ^ v.to_bits()).wrapping_mul(0x85eb_ca6b);
        n ^= n >> 13;
    }
    (n >> 8) as f32 / 16_777_216.
}
fn pick(p: &Particle, salt: u32, low: i32, high: i32) -> i32 {
    low + (chance(p, salt) * (high - low) as f32) as i32
}
fn bytes(v: f32) -> u8 {
    (v.clamp(0., 1.) * 255.) as u8
}

/// What is drawn of a particle, if anything. `seed` is the seed of the item a splash is of.
pub fn look(p: &Particle, clock: f64, seed: impl Fn(i32) -> Option<u32>) -> Option<Look> {
    let (v, v2, life) = (p.value, p.value2, p.life);
    let mut one = Look {
        sheet: 0,
        cell: [0; 2],
        at: p.pos,
        scale: [v; 2],
        tint: [255; 4],
        angle: p.angle,
        flipped: [false; 2],
        additive: false,
        anchor: MIDDLE,
    };
    let mut alpha = 1.;
    // Haze shows quickly and fades slowly.
    let hazy = if life <= 0.9 { life * 0.5 } else { (1. - life) * 5. };
    let flaming = if life <= 0.65 { life / 0.75 * 0.5 } else { (0.75 - life) * 5. };
    let along = |far: f32| {
        let way = aim(p.angle, far);
        [p.pos[0] + way[0], p.pos[1] + way[1]]
    };
    match p.kind {
        4 => (one.cell, one.angle, alpha) = ([13, 0], 0., v),
        5 => (one.cell, alpha) = ([14, 0], v),
        6 => (one.cell, one.scale, alpha) = ([15, 0], [v2; 2], v),
        0xe | 0x10f | 0x186 => {
            (one.cell, one.scale, one.angle) = ([4, 1], [v.abs(), v2], 0.);
            one.flipped[0] = v < 0.;
            alpha = life.min(0.7);
        }
        0x13 => {
            one.cell = [7 - v2 as i32, v2 as i32 + 1];
            (one.scale, one.flipped[0], alpha) = ([1.; 2], true, v);
        }
        0x20 | 0x62 => {
            one.cell = if p.kind == 0x20 { [5, 2] } else { [11, 5] };
            (one.scale, one.angle, one.additive) = ([v, v2], 0., true);
            one.flipped[0] = p.angle > 0.5;
            alpha = hazy;
        }
        0x21 | 0xf5 => {
            (one.cell, one.angle) = ([0, 1], 0.);
            alpha = if life < 0.3 { life * 0.33 } else { 1. };
        }
        0x33 => {
            let wing = if v * 4. >= 3. { 1 } else { (v * 4.) as i32 };
            one.cell = if p.frame == 0 { [3 + wing, 3] } else { [6 + wing, 8] };
            one.scale = [v2; 2];
        }
        0x36 => {
            one.cell = [8, 3];
            if v2 < 0. {
                one.scale = [v * 2.; 2];
                alpha = life * 0.25;
            }
        }
        0x38 => (one.cell, one.anchor) = ([11 + p.frame, 3], BOTTOM),
        0x3a | 0x5d => (one.cell, one.angle, one.additive, alpha) = ([0, 4], 0., true, v2),
        0x100 => {
            (one.sheet, one.cell, one.angle, one.additive, alpha) = (2, [7, 2], 0., true, v2);
        }
        TEAM_ICON => {
            (one.sheet, one.cell, one.scale, one.angle) = (-1, [v as i32, 0], [v2; 2], 0.);
            alpha = life * 2.;
        }
        0x4e => one.cell = [10, 4],
        0x50 => (one.cell, one.scale, one.additive, alpha) = ([15, 2], [v2; 2], true, v),
        0x52 => (one.cell, one.anchor, alpha) = ([12, 4], LEFT, v),
        0x10c => {
            (one.sheet, one.cell, one.anchor, alpha) = (2, [pick(p, 0, 14, 16), 9], LEFT, v);
        }
        0x171 => (one.sheet, one.cell, one.anchor, alpha) = (4, [15, 14], LEFT, v),
        0xee | 0xfd => {
            if p.kind == 0xee {
                one.cell = [9, 11];
            } else {
                (one.sheet, one.cell) = (2, [2, 2]);
            }
            let period = pick(p, 0, 1, 100) as f64;
            one.scale = [v2 + pulse(period as f32, (clock % period) as f32) * 0.25; 2];
            (one.anchor, one.flipped[0], alpha) = (LEFT, true, v * 150. / 255.);
        }
        0x53 => {
            (one.cell, one.angle, alpha) = ([14 - i32::from(p.frame != 0), 4], 0., v2);
            if p.frame > 0 {
                one.at = [p.pos[0] + if p.frame == 2 { 10. } else { -10. }, p.pos[1] - 4.];
                one.flipped[0] = p.frame == 2;
            }
        }
        0x58 => (one.cell, alpha) = ([0, 5], v2),
        0x5f => (one.cell, one.scale, one.flipped[0], alpha) = ([8, 1], [v2; 2], true, v),
        0x98 => {
            (one.cell, one.scale, one.anchor) = ([1 + (p.frame & 3), 5], [v2; 2], TOP);
            one.flipped[0] = p.frame > 3;
            alpha = life;
        }
        0x65 => (one.cell, one.scale, one.additive, alpha) = ([13, 5], [2. - v * 2., v], true, v2),
        0x6b => (one.cell, one.additive) = ([15, 5], true),
        0x14c => (one.sheet, one.cell) = (4, [12, 4]),
        0x17e => {
            (one.sheet, one.cell) = (4, [13, 15]);
            one.tint = if p.start[0] == 0. { [0, 128, 255, 255] } else { [255; 4] };
        }
        0x71 => (one.cell, one.additive) = ([3, 6], true),
        0x74 => {
            (one.cell, one.scale, one.angle) = ([4, 2], [v2; 2], 0.);
            (one.flipped[0], one.additive, alpha) = (true, true, (2.5 - life) * 0.5);
        }
        0x7e => {
            (one.cell, one.scale, one.additive) = ([12 + p.frame, 6], [v2; 2], true);
            alpha = chance(p, 0) * v * 0.5;
        }
        0x82 => (one.cell, one.scale, one.flipped[0]) = ([2, 2], [v2; 2], true),
        0x99 => {
            (one.cell, one.at, one.additive) = ([5, 8], along(v * 16.), true);
            (one.scale, alpha) = ([v, v2.max(0.01)], v2);
        }
        0xa9 => (one.cell, one.scale, one.angle, one.additive, alpha) = ([2, 6], [1.; 2], 0., true, v),
        0xde => (one.cell, one.scale, one.at) = ([9, 11], [v2; 2], along(v2 * 16.)),
        0xdf => (one.cell, one.additive) = ([1, 1], true),
        0xe7 | 0x102 | 0x112 => {
            (one.scale, one.angle, one.additive) = ([v, v2], 0., true);
            one.flipped[0] = p.angle > 0.5;
            one.tint[1] = pick(p, 0, 0xbf, 0xff) as u8;
            alpha = flaming * 0.5;
            match p.kind {
                0xe7 => one.cell = [13, 2],
                0x102 => (one.sheet, one.cell) = (2, [0, 5]),
                _ => {
                    let horns = match p.frame {
                        0x1f4a => 1,
                        0x1f48 => 2,
                        0x1f4c => 3,
                        _ => 0,
                    };
                    (one.sheet, one.cell, one.additive) = (2, [horns, 14], p.frame != 0x1f46);
                }
            }
        }
        0x110 => {
            (one.sheet, one.cell) = (2, [5 + pick(p, 0, 0, 2), 12]);
            (one.scale, one.additive, alpha) = ([0.5; 2], true, flaming);
        }
        0x145 => {
            (one.sheet, one.cell, one.scale, one.additive) = (4, [6, 4], [0.5; 2], true);
            alpha = 0.5 * if life <= 0.65 { life / 0.75 } else { 0.75 - life };
        }
        0xe9 => {
            (one.cell, one.scale, alpha) = ([15, 11], [life; 2], life);
            if let Some(colour) = (p.hit != 0).then(|| seed(p.hit / 2 * 2 + 1)).flatten() {
                let [_, r, g, b] = colour.to_le_bytes();
                one.tint = [r, g, b, 255];
            }
        }
        0x118 | 0x125 | 0x127 => {
            (one.cell, one.scale) = ([15, 11], [life; 2]);
            one.tint = match p.kind {
                0x118 => [0x8a, 0x48, 0x36, 255],
                0x125 => [0xe8, 0xe8, 0x32, 255],
                _ => [0xed, 0xb1, 0x23, 255],
            };
            alpha = (life * 127. + 128.) / 255.;
        }
        0xec | 0x101 => {
            (one.scale, one.additive) = ([v2; 2], true);
            one.flipped[1] = pick(p, 0, 0, 2) == 0;
            let side = pick(p, 1, 0, 2);
            if p.kind == 0xec {
                one.cell = [side, 12];
            } else {
                (one.sheet, one.cell) = (2, [8 + side, 2]);
            }
            alpha = chance(p, 2) * v;
        }
        0xf7 => {
            (one.sheet, one.cell, one.scale) = (2, [9, 1], [1.; 2]);
            one.flipped[1] = p.frame != 0;
        }
        0xff => (one.cell, one.flipped[0], alpha) = ([15, 12], p.vel[0] < 0., v2),
        0x106 => {
            if v < 0. {
                return None;
            }
            (one.sheet, one.cell, one.additive, alpha) = (2, [12, 5], true, v2);
            one.scale = [((10. - v) / 3.).max(0.01), v];
        }
        0x105 => (one.sheet, one.cell, alpha) = (2, [8, 5], v2),
        0x123 | 0x12c => (one.sheet, one.cell, alpha) = (2, [1, 15], v2),
        0x120 => (one.sheet, one.cell, alpha) = (2, [5, 15], v2),
        0x10d => (one.sheet, one.cell, one.scale) = (2, [pick(p, 0, 2, 5), 12], [1.; 2]),
        0x11e => (one.sheet, one.cell, one.scale) = (2, [pick(p, 0, 8, 11), 15], [1.; 2]),
        0x11f => (one.sheet, one.cell, one.scale) = (2, [p.frame, 15], [1.; 2]),
        0x111 => (one.sheet, one.cell) = (2, [3 + p.frame.max(0), 13]),
        0x129 => (one.sheet, one.cell, one.scale) = (2, [12, 15], [1.; 2]),
        0x11a => {
            if v == 0. {
                (one.sheet, one.cell, one.additive) = (2, [pick(p, 0, 12, 15), 14], true);
                one.scale = [(1.75 - life) * 0.6 + 0.5; 2];
                alpha = life * 80. / 1.75 / 255.;
            } else {
                one.cell = if v == 1. { [8, 13] } else { [15, 3] };
                (one.scale, alpha) = ([0.1; 2], 100. / 255.);
            }
        }
        0x12f => {
            (one.sheet, one.cell, one.at, one.additive) = (4, [4, 2], along(v * 16.), true);
            alpha = v2;
        }
        0x13e..=0x141 => {
            (one.sheet, one.cell) = (4, [[2, 5, 8, 11][(p.kind - 0x13e) as usize], 3]);
            (one.scale, one.angle, one.additive) = ([v2; 2], 0., true);
            (one.flipped[0], alpha) = (true, (2.5 - life) * 0.5);
        }
        0x142 => {
            (one.sheet, one.cell, one.scale) = (4, [12, 3], [0.8; 2]);
            (one.angle, one.flipped[0], one.additive, alpha) = (0., true, true, life * 0.5);
            one.tint = match v {
                0. => [0x89, 0x1e, 0x2b, 255],
                1. => [0x0f, 0x85, 0x5d, 255],
                2. => [0x44, 0x1c, 0x8c, 255],
                3. => [0xb8, 0x38, 2, 255],
                _ => [255; 4],
            };
        }
        0x14e..=0x151 => {
            let cell = [[9, 7], [4, 7], [4, 6], [9, 6]][(p.kind - 0x14e) as usize];
            (one.sheet, one.cell, one.additive, alpha) = (4, cell, true, v2);
        }
        0x16f => {
            (one.cell, one.scale, one.additive, alpha) = ([8, 1], [v * 0.5; 2], true, v2);
        }
        0x154 | 0x156 => {
            if p.frame <= 0 {
                return None;
            }
            (one.cell, one.additive) = ([7 + p.frame, 2], true);
        }
        SHELL | DRAGON_SHELL | SPARK => {
            (one.sheet, one.cell, one.additive, alpha) = (4, [9 + p.frame, 9], true, v2);
        }
        SMOKE => (one.sheet, one.cell, alpha) = (4, [p.frame, 10], v2),
        0x169 => (one.sheet, one.cell, one.anchor, alpha) = (4, [p.frame, 10], TOP, life),
        0x16d => (one.sheet, one.cell, one.anchor, alpha) = (4, [12, 13], TOP, life * 2.),
        0x16e => {
            (one.sheet, one.cell, one.anchor, alpha) = (4, [p.frame, 12], TOP, life);
            one.flipped[0] = p.frame > 3;
        }
        0x175 => (one.sheet, one.cell, one.scale, alpha) = (4, [11, 14], [1.; 2], v),
        0x176 => (one.sheet, one.cell, one.angle) = (5, [1, 0], 0.),
        0x178 => (one.sheet, one.cell, one.angle, alpha) = (5, [4, 0], 0., v2),
        0x177 | 0x179 | 0x17a => {
            let (row, from) = [(1, 8.), (0, 0.), (0, 8.), (2, 0.)][(p.kind - 0x177) as usize];
            one.cell = [((0.8 - life) / 0.8 * 7. + from).round() as i32, row];
            (one.sheet, one.angle) = (5, 0.);
        }
        LEAF => {
            (one.sheet, one.cell, alpha) = (5, [9 + i32::from(p.start[0] <= 0.5), 4], v2);
        }
        0x181 => (one.sheet, one.cell, one.scale) = (5, [11, 4], [1.; 2]),
        0x185 => {
            (one.sheet, one.cell, one.scale, one.angle) = (7, [pick(p, 0, 6, 8), 8], [v2; 2], 0.);
        }
        0x18a => {
            (one.sheet, one.cell, one.angle, alpha) = (8, [p.hit + 6, 10], 0., life / 1.5);
        }
        _ => return None,
    }
    one.tint[3] = bytes(alpha);
    Some(one)
}

pub fn draw(
    p: &Particle,
    c: &mut Canvas,
    textures: &HashMap<String, TextureData>,
    camera: &Camera,
    clock: f64,
    items: &ItemDatabase,
) -> bool {
    if !known(p.kind) {
        return false;
    }
    let seed = |id: i32| items.records.get(usize::try_from(id).ok()?).map(|i| i.seed_color);
    let Some(one) = look(p, clock, seed) else { return true };
    // The red haze of the Hellfire Horns.
    c.darkens = p.kind == 0x112 && !one.additive;
    put(c, textures, camera, &one);
    c.darkens = false;
    // The burst of a shell has a glow of its own.
    if p.kind == SMOKE {
        let tint = [255, 255, 255, bytes(p.life * 2.)];
        put(c, textures, camera, &Look { sheet: 0, cell: [10, 0], scale: [p.value2; 2], tint, additive: true, ..one });
    }
    true
}
fn put(c: &mut Canvas, textures: &HashMap<String, TextureData>, camera: &Camera, one: &Look) {
    let numbered;
    let sheet = match one.sheet {
        -1 => crate::battle::ICONS,
        0 => "game/particles.rttex",
        n => {
            numbered = format!("game/particles{n}.rttex");
            &numbered
        }
    };
    let Some(texture) = textures.get(sheet) else { return };
    // Team icons are cells of 16 pixels.
    let cell = if one.sheet == -1 { 16. } else { 32. };
    let [w, h] = one.scale.map(|s| s * cell * camera.zoom);
    if w <= 0. || h <= 0. || one.tint[3] == 0 || one.cell.iter().any(|v| !(0..16).contains(v)) {
        return;
    }
    let at = camera.project(one.at);
    let from = Rect { x: one.cell[0] as f32 * cell, y: one.cell[1] as f32 * cell, w: cell, h: cell };
    let to = Rect { x: at[0] - w * one.anchor[0], y: at[1] - h * one.anchor[1], w, h };
    // Upside down is mirrored and turned by half a circle.
    let angle = one.angle + if one.flipped[1] { 180. } else { 0. };
    c.additive = one.additive;
    c.blit_rotated(texture, from, to, one.tint, one.flipped[0] != one.flipped[1], angle, at);
    c.additive = false;
}

#[cfg(test)]
#[path = "more_particles_tests.rs"]
mod tests;
