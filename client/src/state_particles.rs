// SPDX-License-Identifier: MIT
//! Particles that an avatar gives off because of its state, not because of one item's own code:
//! bubbles under water, the clouds of stink, sparkles, slime and fire of a status, and the
//! coloured copies it leaves behind.
//!
//! 5.63: `AddClothingParticles` 1403a90f0 (bubbles, flags of +0x250c and +0x2514, copies 0xea,
//! 0x6f and 0x12e), `Particle::Init` 14084270c (0xea) and 140842795 (0x18b), `Update` 14085c2c4.
//! 5.43 only: the Spirit Wings' copies (`SpiritWingsRenderObject`), `UpdateIdle` (8356),
//! `UpdateFurious` (9444), and that copies are drawn behind the blocks (`RenderBackground`).
use crate::{
    assets::TextureData,
    avatar::{Camera, Player, Players},
    avatar_animation::AnimationState,
    avatar_render::{color, draw_tinted},
    clothing::particles::Wearer,
    emotes::Rand,
    items::ItemDatabase,
    particles::{Add, Particle},
    render::Canvas,
    small_details::{CHAOS_COPY, SHADOW_COPY},
    tile_visuals::rainbow_color,
    world::{TileExtra, World},
};
use std::{collections::HashMap, time::Duration};

const SHIRT: usize = 1;
const SHOES: usize = 3;
const FACE: usize = 4;
const BACK: usize = 6;
const HAIR: usize = 7;
const CHEST: usize = 8;

/// A copy in a passing colour, for the owner of a Rainbow World Lock that shows it.
pub const RAINBOW_COPY: i32 = 0xea;
/// A copy in the colour of the skin.
pub const SPIRIT_COPY: i32 = 0x18b;

const STINKS: u32 = 1 << 14;
const SPARKLES: u32 = 1 << 15;
const ZOMBIE: u32 = 1 << 16;
const BURNS: u32 = 1 << 17;
const SHADOWS: u32 = 1 << 18;
/// In the flags of `OnFlagMay2019`.
const DARK_SPARKLES: u32 = 1 << 5;

const RAINBOW_LOCK: u16 = 4802;
const SHOWS_RAINBOW: u8 = 0x80;
const RAINBOW_ITEM: u16 = 13398;
const CHAOS_CORRUPTION: u16 = 8488;

pub type Put = (i32, [f32; 2], Add);

/// Seconds between the bubbles, the clouds, the flames and the spirit copies.
const PERIODS: [f32; 4] = [2., 0.3, 0.1, 0.1];

/// The timers of one avatar.
#[derive(Clone, Debug, Default)]
pub struct StateParticles {
    clocks: [f32; 4],
    /// When the shoes 8356 last dropped something, in the pose's milliseconds.
    dropped: u64,
    rand: Rand,
}
impl StateParticles {
    /// Once per update for each avatar, after it moved.
    pub fn update(&mut self, player: &Player, world: &World, now: Duration, dt: f32) -> Vec<Put> {
        let dt = if dt.is_finite() { dt.clamp(0., 0.25) } else { 0. };
        let mut ticks = [false; 4];
        for i in 0..4 {
            self.clocks[i] += dt;
            ticks[i] = self.clocks[i] > PERIODS[i];
            if ticks[i] {
                self.clocks[i] %= PERIODS[i];
            }
        }
        let mut out = Vec::new();
        if player.invisible || player.dead {
            return out;
        }
        let looks = player.looks();
        let w = Wearer::of(player);
        let ([x, y], [width, height]) = (w.feet, w.size);
        let (flags, side) = (player.state[0], if player.facing_left { -1. } else { 1. });
        let mut put = |kind, at, value, hit| out.push((kind, at, Add { value, hit, ..Add::default() }));
        // Neither with a snorkel nor with the hair 1518.
        if ticks[0] && player.pose.medium.wet && looks[FACE] != 288 && looks[HAIR] != 1518 {
            put(0x21, [x + 8. * side, (y - height).floor() + 12.], 0., 0);
        }
        let mut inside =
            || [x + self.rand.float(-0.5, 0.5) * width, y - self.rand.float(0., 1.) * height];
        if ticks[1] {
            for (on, kind, value, hit) in [
                (flags & SPARKLES != 0, 0x12, 0., 0),
                (flags & STINKS != 0, 0xe, 0., 1),
                (flags & ZOMBIE != 0, 0x1a, 1., 0),
                (player.body.may_2019 & DARK_SPARKLES != 0, 0x14c, 0., 0),
            ] {
                if on {
                    put(kind, inside(), value, hit);
                }
            }
            if flags & SHADOWS != 0 {
                put(SHADOW_COPY, player.position, 0., player.net_id);
            }
            if looks[SHIRT] == CHAOS_CORRUPTION && flags & ZOMBIE == 0 {
                let feet = [player.position[0] + player.size[0] * 0.5, player.position[1] + player.size[1]];
                put(CHAOS_COPY, [feet[0] - 16. * side, feet[1]], 0., player.net_id);
            }
        }
        if ticks[2] && flags & BURNS != 0 {
            put(2, inside(), 1., 0);
        }
        if ticks[2] && rainbow_owner(player, world) {
            let value2 = packed(rainbow_color(0, 0, now * 4));
            out.push((RAINBOW_COPY, player.position, Add { value2, hit: player.net_id, ..Add::default() }));
        }
        let moving = player.velocity != [0.; 2];
        if ticks[3] && matches!(looks[BACK], 13458 | 13460) && moving && flags & ZOMBIE == 0 {
            let value2 = packed(color(player.skin));
            out.push((SPIRIT_COPY, player.position, Add { value: 0.42, value2, hit: player.net_id, ..Add::default() }));
        }
        if looks[SHOES] == 8356
            && player.pose.state == AnimationState::Idle
            && player.grounded
            && flags & ZOMBIE == 0
            && player.pose.clock.saturating_sub(self.dropped) > self.rand.int(1000, 6000) as u64
        {
            self.dropped = player.pose.clock;
            out.push((0x129, [x - 2. * side, y - 10.], Add::default()));
        }
        out
    }
}

/// Steam joins the smoke from a furious avatar's ears under the hat 9444.
pub fn hat_steam(player: &Player, [x, y]: [f32; 2], angle: f32) -> Option<Put> {
    let furious = player.pose.emote() == Some(crate::emotes::Emote::Furious);
    (furious && player.looks()[0] == 9444).then(|| (0x16f, [x, y - 16.], Add { angle, value: 10., ..Add::default() }))
}

/// Whether the avatar owns the world and its lock, or what it wears, leaves rainbow copies.
fn rainbow_owner(player: &Player, world: &World) -> bool {
    let Some(tile) = world.world_lock.and_then(|i| world.tiles.get(i)) else { return false };
    let owner = match &tile.extra {
        Some(TileExtra::Lock(lock)) if player.user_id == Some(lock.owner) => lock,
        _ => return false,
    };
    player.looks()[CHEST] == RAINBOW_ITEM || tile.foreground == RAINBOW_LOCK && owner.flags & SHOWS_RAINBOW != 0
}

/// A colour as the particles carry it: blue, green and red from the top. Exact in an `f32`.
fn packed([r, g, b, _]: [u8; 4]) -> f32 {
    u32::from_be_bytes([b, g, r, 0]) as f32
}

// ---- Coloured copies ----

pub fn known(kind: i32) -> bool {
    matches!(kind, RAINBOW_COPY | SPIRIT_COPY)
}
/// Fills in a new particle. False for a type of another module.
pub fn init(p: &mut Particle, arg: Add) -> bool {
    if !known(p.kind) {
        return false;
    }
    // From the corner of the owner's box to where the feet of its shadow are.
    p.pos = [p.pos[0] + 6., p.pos[1] + 34.];
    p.life = 1.;
    p.value = if p.kind == RAINBOW_COPY { 1. } else { arg.value };
    p.value2 = arg.value2;
    p.vel = [0.; 2];
    true
}
pub fn update(p: &mut Particle, dt: f32) -> Option<bool> {
    if !known(p.kind) {
        return None;
    }
    p.value -= dt;
    Some(p.value > 0. && p.life > 0.)
}
fn tint(p: &Particle) -> [u8; 4] {
    let [b, g, r, _] = (p.value2 as u32).to_be_bytes();
    let alpha = if p.kind == RAINBOW_COPY { 255. } else { (p.value + 0.2) * 255. };
    [r, g, b, alpha as u8]
}
/// Draws them behind the blocks and the avatars. Each looks and moves like its owner does now.
pub fn draw(
    c: &mut Canvas,
    textures: &HashMap<String, TextureData>,
    camera: &Camera,
    players: &Players,
    db: &ItemDatabase,
    now: Duration,
) {
    for p in players.effects.native.iter().filter(|p| known(p.kind) && p.value > 0.) {
        if let Some(player) = players.actors.get(&p.hit) {
            draw_tinted(c, textures, camera, player, db, p.pos, tint(p), now);
        }
    }
}

#[cfg(test)]
#[path = "state_particles_tests.rs"]
mod tests;
