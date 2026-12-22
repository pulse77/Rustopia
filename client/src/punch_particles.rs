// SPDX-License-Identifier: MIT
//! The later punch shots of the 5.63 particle system: the shoulder cannon, the lasers of the eye
//! masks and shades, slime, the rose, the spring fist, the cloak balls and the black tail.
//! `Particle::Init` 1408416b0, `Particle::Update` 140858220, `Particle::Render` 1408467a0 and
//! `ParticleSystem::Add` 1409cf270; names from 5.43. `particles` keeps and moves them.
use crate::{
    assets::TextureData,
    avatar::Camera,
    emotes::Rand,
    particles::{Add, Particle, Scene, sprite},
    render::Canvas,
};
use std::collections::HashMap;

const CANNON_BEAM: i32 = 0xf8;
const CANNON_FLASH: i32 = 0xf9;
const EYE_BEAM: i32 = 0x11b;
const EYE_FLASH: i32 = 0x11c;
const SLIME_SPIT: i32 = 0x130;
const SLIME_SPLAT: i32 = 0x131;
const BULB_BEAM: i32 = 0x132;
const BULB_FLASH: i32 = 0x133;
const SPRING_FIST: i32 = 0x149;
const FIREBALL: i32 = 0x159;
const ICEBALL: i32 = 0x15a;
const ROSE: i32 = 0x168;
const BLACK_SLASH: i32 = 0x183;

/// The types that are a beam and its muzzle flash.
pub fn beam_and_flash(kind: i32) -> Option<[i32; 2]> {
    Some(match kind {
        0x11d => [EYE_BEAM, EYE_FLASH],
        0x134 => [BULB_BEAM, BULB_FLASH],
        0x166 => [0xa, 0xb],
        _ => return None,
    })
}

/// Whether this module has the single particle type.
pub fn known(kind: i32) -> bool {
    matches!(
        kind,
        CANNON_BEAM
            | CANNON_FLASH
            | EYE_BEAM
            | EYE_FLASH
            | SLIME_SPIT..=BULB_FLASH
            | 0x136..=0x13d
            | SPRING_FIST
            | FIREBALL
            | ICEBALL
            | ROSE
            | BLACK_SLASH
    )
}

fn direction(degrees: f32) -> [f32; 2] {
    let (sin, cos) = degrees.to_radians().sin_cos();
    [cos, sin]
}

/// Fills in a new particle, which has its position, angle, value and `hit`. False for a type of
/// another module.
pub fn init(p: &mut Particle, arg: Add, rand: &mut Rand) -> bool {
    match p.kind {
        CANNON_BEAM | EYE_BEAM | BULB_BEAM | 0x136..=0x139 | BLACK_SLASH => {
            p.life = 0.2;
            p.value = arg.value / 32.;
            p.value2 = 1.;
        }
        CANNON_FLASH | EYE_FLASH | BULB_FLASH => {
            p.life = 0.3;
            p.angle = rand.float(0., 360.);
        }
        0x13a..=0x13d => {
            p.life = 0.3;
            p.value2 = 0.2;
        }
        SLIME_SPIT | SLIME_SPLAT => {
            p.life = 0.25;
            p.value = 1.;
            p.value2 = 1.;
            p.vel = direction(arg.angle).map(|v| v * arg.value * 4.);
            p.angle = rand.float(0., 360.);
        }
        FIREBALL | ICEBALL => {
            p.life = 0.25;
            p.value = 0.5;
            p.value2 = 1.;
            p.vel = direction(arg.angle).map(|v| v * arg.value * 4.);
        }
        ROSE => {
            p.life = 0.4 * 1.33333;
            p.value = 1.;
            p.value2 = 1.;
            p.frame = arg.value2 as i32 % 2;
            p.angle = (arg.angle + rand.float(-5., 5.)).rem_euclid(360.);
            if arg.value != -1. {
                p.vel = direction(p.angle).map(|v| v * arg.value * 0.75 / 0.2);
            }
        }
        SPRING_FIST => {
            p.life = 0.25;
            p.value = arg.value / 32.;
            p.value2 = 0.2;
        }
        _ => return false,
    }
    true
}

/// One frame, after the particle moved and aged. `None` for a type of another module, otherwise
/// whether it lives on.
pub fn update(
    p: &mut Particle,
    dt: f32,
    scene: &Scene,
    rand: &mut Rand,
    sounds: &mut Vec<(&'static str, [f32; 2])>,
) -> Option<bool> {
    match p.kind {
        CANNON_BEAM | EYE_BEAM | BULB_BEAM | 0x136..=0x139 | BLACK_SLASH => p.value2 -= dt * 5.,
        CANNON_FLASH | EYE_FLASH | BULB_FLASH => {
            p.angle += dt * 360.;
            p.value -= dt * 6.;
            if p.value < 0. {
                return Some(false);
            }
        }
        // They shrink for 0.4 s; their life starts over every frame.
        0x13a..=0x13d => {
            p.value -= dt * 2.5;
            p.value2 = (p.value2 + dt * 6.).min(1.);
            p.life = 0.3;
            if p.value < 0. {
                return Some(false);
            }
        }
        // The spit becomes the splat where it lands.
        SLIME_SPIT if p.life <= 0. => {
            p.kind = SLIME_SPLAT;
            p.life = 0.5;
            p.value = 1.;
            p.value2 = 1.;
            p.angle = rand.float(0., 360.);
            p.vel = [0., 20.];
            if sounds.len() < 64 {
                sounds.push(("audio/splat.wav", p.pos));
            }
        }
        SLIME_SPIT => {}
        SLIME_SPLAT => {
            p.value2 -= dt * 2.;
            p.value -= dt;
            if p.value <= 0. || p.value2 <= 0. {
                return Some(false);
            }
        }
        FIREBALL | ICEBALL => p.value += dt * 1.5,
        // Gone as soon as it has reached the target.
        ROSE if p.life < 0.2 => return Some(false),
        ROSE => {}
        // The spring stays in the hand of whoever punches.
        SPRING_FIST => {
            let Some(hold) = (scene.hold)(p.hit) else { return Some(false) };
            p.pos = [hold.spot[0], hold.spot[1] + 3.];
            p.value2 = ((0.35 - p.life) * p.value / 0.35).max(0.25);
            p.frame = i32::from((scene.player)(p.hit).is_some_and(|(_, left)| left));
        }
        _ => return None,
    }
    Some(p.life > 0.)
}

/// One picture of a particle.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Part {
    sheet: &'static str,
    cell: [u32; 2],
    at: [f32; 2],
    size: [f32; 2],
    opacity: f32,
    /// Mirrored top to bottom.
    upside_down: bool,
    additive: bool,
}

/// What a particle looks like now: one picture, or the spring and the fist.
fn parts(p: &Particle) -> [Option<Part>; 2] {
    // Beams and what is drawn from its left end lie ahead of their position.
    let ahead = |by: f32| {
        let aim = direction(p.angle);
        [p.pos[0] + aim[0] * by, p.pos[1] + aim[1] * by]
    };
    let part = |sheet, cell, at, size, opacity, additive| Part {
        sheet,
        cell,
        at,
        size,
        opacity,
        upside_down: false,
        additive,
    };
    const TWO: &str = "game/particles2.rttex";
    const FOUR: &str = "game/particles4.rttex";
    const SIX: &str = "game/particles6.rttex";
    let beam = |sheet, cell, thick, additive| {
        part(sheet, cell, ahead(p.value * 16.), [p.value, thick], p.value2, additive)
    };
    let flash = |sheet, cell| part(sheet, cell, p.pos, [1.; 2], p.value, true);
    let whole = |cell, size: f32, opacity| part(FOUR, cell, p.pos, [size; 2], opacity, false);
    let thin = p.value2 * 0.8 + 0.2;
    // Red, blue, purple and yellow have three cells each.
    let shade = (p.kind - 0x136).rem_euclid(4) as u32 * 3;
    let first = match p.kind {
        CANNON_BEAM => beam(TWO, [11, 1], thin, true),
        CANNON_FLASH => flash(TWO, [13, 1]),
        EYE_BEAM => beam(TWO, [6, 15], 1., true),
        EYE_FLASH => flash(TWO, [7, 15]),
        SLIME_SPIT => whole([6, 2], 1., 1.),
        SLIME_SPLAT => whole([7, 2], p.value, p.value2),
        BULB_BEAM => beam(FOUR, [11, 2], thin, true),
        BULB_FLASH => flash(FOUR, [12, 2]),
        0x136..=0x139 => beam(FOUR, [shade + 1, 3], 1., true),
        0x13a..=0x13d => part(FOUR, [shade, 3], p.pos, [p.value2; 2], p.value, true),
        SPRING_FIST => {
            let spring = part(FOUR, [4, 4], ahead(p.value2 * 16.), [p.value2, 1.], 1., false);
            let mut fist = part(FOUR, [5, 4], ahead(p.value2 * 32. + 16.), [1.; 2], 1., false);
            fist.upside_down = p.frame == 1;
            return [Some(spring), Some(fist)];
        }
        FIREBALL => whole([14, 8], p.value, 1.),
        ICEBALL => whole([15, 8], p.value, 1.),
        ROSE => {
            let mut rose = part(FOUR, [5, 10], ahead(p.value * 16.), [p.value; 2], 1., false);
            rose.upside_down = p.frame == 1;
            rose
        }
        BLACK_SLASH => beam(SIX, [5, 4], 2., false),
        _ => return [None; 2],
    };
    [Some(first), None]
}

/// Draws a particle. False for a type of another module.
pub fn draw(p: &Particle, canvas: &mut Canvas, textures: &HashMap<String, TextureData>, camera: &Camera) -> bool {
    for part in parts(p).into_iter().flatten() {
        let Some(texture) = textures.get(part.sheet) else { continue };
        // Upside down is a mirror image turned by half a circle.
        let turn = if part.upside_down { 180. } else { 0. };
        let tint = [255, 255, 255, (part.opacity.clamp(0., 1.) * 255.) as u8];
        canvas.additive = part.additive;
        sprite(canvas, texture, camera, part.cell, part.at, part.size, tint, p.angle + turn, part.upside_down);
        canvas.additive = false;
    }
    known(p.kind)
}

#[cfg(test)]
#[path = "punch_particles_tests.rs"]
mod tests;
