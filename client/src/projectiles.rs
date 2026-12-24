//! The world NPCs (game packet 34) that have a class of their own: the turkey boss (type 16),
//! the feathers it shoots (17) and the summer beach enemy (19). `npcs.rs` holds the list and
//! every other type; it calls in here for these three.
//!
//! 5.63 vtables, made by ClientNPCFactory `140823d20`: boss `141676a90`, feather `141676a30`,
//! beach enemy `1416741e8`. The server creates every shot and decides what it hits: none of the
//! three tests tiles, and a feather does not even test the avatar. See docs/research/npcs.md.
use crate::{
    assets::TextureData,
    avatar::Camera,
    emotes::Rand,
    npcs::{Event, Npc, Touch, Victim, distance},
    particle_v2::Emit,
    particles::{Add, Particles, sprite},
    render::{Canvas, Rect},
};
use std::collections::HashMap;

pub const TURKEY_BOSS: u8 = 16;
pub const FEATHER: u8 = 17;
pub const BEACH_ENEMY: u8 = 19;

pub const BOSS_SHEET: &str = "game/bb_page1.rttex";
pub const SHOT_SHEET: &str = "game/particles10.rttex";

/// Turkey feathers, from the boss's hit (`1409f40e0`) and death (`1409f3eb0`).
const FEATHERS: u32 = 0x80;
/// The trail a flying feather leaves (`1409f46e0`).
const TRAIL: u32 = 0x5ba;
/// Emitters the list keeps until the session takes them, once per update.
const WAITING: usize = 256;
/// How long the boss flashes after a hit.
const HURT: f32 = 0.5;

/// One of the ten sprites that swarm around a beach enemy.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Puff {
    pub offset: [f32; 2],
    pub velocity: [f32; 2],
    pub scale: f32,
}

/// Whether this file, and not `npcs.rs`, runs and draws the type.
pub fn owns(kind: u8) -> bool {
    matches!(kind, TURKEY_BOSS | FEATHER | BEACH_ENEMY)
}

pub fn queue(emits: &mut Vec<Emit>, emit: Emit) {
    if emits.len() < WAITING {
        emits.push(emit);
    }
}

fn swarm(rand: &mut Rand, speed: f32) -> Vec<Puff> {
    (0..10)
        .map(|_| Puff {
            offset: [rand.float(-10., 10.), rand.float(-10., 10.)],
            velocity: [rand.float(-speed, speed), rand.float(-speed, speed)],
            scale: rand.float(1., 1.2),
        })
        .collect()
}

/// Event 2 for a new NPC. BeachEnemyNPC::GotPacket `14081f5e0` rolls its sprites again, slower
/// than the constructor `14081f100` that serves the list of event 0.
pub fn added(n: &mut Npc, rand: &mut Rand) {
    if n.kind == BEACH_ENEMY {
        n.puffs = swarm(rand, 50.);
    }
}

/// The other events: boss `1409f40e0`, feather `1409f42a0` (none), beach enemy `14081f5e0`.
pub fn receive(n: &mut Npc, event: Event, emits: &mut Vec<Emit>) {
    let f = event.npc;
    match (n.kind, event.event) {
        (TURKEY_BOSS, 3 | 10) | (BEACH_ENEMY, 3) => {
            (n.a, n.b, n.speed, n.timer, n.dest, n.pos) = (f.a, f.b, f.speed, 0., f.dest, f.pos);
        }
        (TURKEY_BOSS, 9) => {
            (n.speed, n.timer, n.dest) = (f.speed, 0., f.dest);
            queue(emits, Emit::new(FEATHERS, n.pos));
            n.hurt = HURT;
            // A small correction is eased in, a large one is taken at once.
            n.pos = if distance(f.pos, n.pos) > 32. {
                f.pos
            } else {
                [0, 1].map(|i| n.pos[i] + (f.pos[i] - n.pos[i]) * 0.25)
            };
        }
        _ => {}
    }
}

/// ThanksgivingWorldBoss::Die `1409f3eb0`. The feather and the beach enemy just go.
pub fn die(n: &Npc, particles: &mut Particles, emits: &mut Vec<Emit>) {
    if n.kind == TURKEY_BOSS {
        queue(emits, Emit { angle: 5., ..Emit::new(FEATHERS, n.pos) });
        particles.add(0x5a, n.pos, Add::default());
    }
}

/// One update; false once the NPC is gone.
pub fn tick(
    n: &mut Npc,
    dt: f32,
    victim: Option<Victim>,
    rand: &mut Rand,
    emits: &mut Vec<Emit>,
    touches: &mut Vec<Touch>,
) -> bool {
    match n.kind {
        // `1409f4980`, with ClientNPC::Move `14081f7e0`.
        TURKEY_BOSS => {
            if n.dest != n.pos {
                let arrives = n.speed * dt > distance(n.pos, n.dest);
                n.walk(n.step(dt));
                if !arrives {
                    n.facing_left = n.dest[0] < n.pos[0];
                }
            }
            n.hurt = (n.hurt - dt).max(0.);
        }
        // `1409f4a40` and `1409f4420`. The target's x is the seconds left to fly, `speed` the
        // heading in degrees, `b` the pixels per second and `a` how it curves.
        FEATHER => {
            n.dest[0] -= dt;
            if n.dest[0] <= 0. {
                return false;
            }
            let (sin, cos) = n.speed.to_radians().sin_cos();
            n.walk([cos, sin].map(|v| v * n.b as f32 * dt));
            // The original lets the angle grow; a whole turn less is the same heading.
            n.speed = (n.speed + n.a as f32 * dt * 45.) % 360.;
            // The original adds this while drawing, once per frame.
            queue(emits, Emit { angle: n.speed, ..Emit::new(TRAIL, n.pos) });
        }
        // `14081fa80`.
        BEACH_ENEMY => {
            if n.puffs.is_empty() {
                n.puffs = swarm(rand, 100.);
            }
            if n.a > 0 && victim.is_some_and(|v| distance(v.center, n.pos) < 8.) {
                touches.push(Touch::Bump(n.pos));
            }
            n.timer += dt;
            // Only a packet resets the timer, so past this the sprites jitter on every update.
            if n.timer > 0.15 {
                for p in &mut n.puffs {
                    p.velocity = [rand.float(-100., 100.), rand.float(-100., 100.)];
                }
            }
            n.timer = n.timer.min(1.);
            for p in &mut n.puffs {
                p.offset = [0, 1].map(|i| p.offset[i] + p.velocity[i] * dt);
            }
            if n.dest != n.pos {
                n.walk(n.step(dt));
            }
        }
        _ => {}
    }
    true
}

/// The boss's cell on its 8 by 8 sheet and its colour (`1409f44d0`). Its second integer is the
/// pose; the original draws a random column for a pose it does not know, we draw nothing.
fn boss_look(n: &Npc, ms: u64) -> Option<([u32; 2], [u8; 4])> {
    let step = (ms / 100 % 4) as u32;
    let cell = match n.b {
        0 => [step, 0],
        1 => [7, 1],
        2 => [step + 4, 0],
        3 => [step, 1],
        _ => return None,
    };
    // The two keys of the curve built at `140033d70`, read by `1409f3f60`.
    let tint = match (n.hurt > 0., ms / 100 % 2) {
        (false, _) => [255; 4],
        (true, 0) => [235, 255, 255, 255],
        (true, _) => [235, 52, 52, 255],
    };
    Some((cell, tint))
}

/// The feather's cell (`1409f46e0`), by the way it curves. The original has no other pictures.
fn feather_cell(n: &Npc, ms: u64) -> Option<[u32; 2]> {
    let step = ms / 100;
    match n.a {
        0 => Some([18 + (step % 2) as u32, 6]),
        1 | -1 => Some([7 + (step % 4) as u32, 8]),
        _ => None,
    }
}

pub fn draw(n: &Npc, c: &mut Canvas, textures: &HashMap<String, TextureData>, camera: &Camera, ms: u64) {
    const WHITE: [u8; 4] = [255; 4];
    match n.kind {
        TURKEY_BOSS => {
            let Some(t) = textures.get(BOSS_SHEET) else { return };
            let Some((cell, tint)) = boss_look(n, ms) else { return };
            let [w, h] = [t.original_width as f32 / 8., t.original_height as f32 / 8.];
            let center = camera.project(n.pos);
            let [dw, dh] = [w * camera.zoom, h * camera.zoom];
            c.blit_rotated(
                t,
                Rect { x: cell[0] as f32 * w, y: cell[1] as f32 * h, w, h },
                Rect { x: center[0] - dw * 0.5, y: center[1] - dh * 0.5, w: dw, h: dh },
                tint,
                n.facing_left,
                0.,
                center,
            );
        }
        FEATHER => {
            let Some(t) = textures.get(SHOT_SHEET) else { return };
            let Some(cell) = feather_cell(n, ms) else { return };
            sprite(c, t, camera, cell, n.pos, [1.; 2], WHITE, n.speed, false);
        }
        // `14081f8f0`: one of two cells at random on every frame.
        BEACH_ENEMY => {
            let Some(t) = textures.get(SHOT_SHEET) else { return };
            for (i, p) in n.puffs.iter().enumerate() {
                let mut r = (ms / 16).wrapping_mul(0x9e37_79b9).wrapping_add(i as u64 * 0x85eb_ca6b);
                r ^= r >> 13;
                let at = [n.pos[0] + p.offset[0], n.pos[1] + p.offset[1]];
                sprite(c, t, camera, [20 + (r % 2) as u32, 6], at, [p.scale; 2], WHITE, 0., false);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
#[path = "projectiles_tests.rs"]
mod tests;
