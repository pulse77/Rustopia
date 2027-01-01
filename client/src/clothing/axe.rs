// SPDX-License-Identifier: MIT
//! The Axe of Ragnarok (`AxeOfRagnarokRenderObject`): it is thrown at what its holder punches,
//! sticks in a block for as long as the block stays cracked, seven seconds at most, and flies
//! back to the hand. The back arm points at it all the while.
//!
//! 5.63: the hand's glow `1403565c0`, `RenderBackArm` `140359240`, `RenderAxePunch` `140358530`,
//! the trail `1403563e0`, `OnPunchStart` `140353f20` and the state `14031c1a0`. The clock
//! (`State::UpdateState`, `UpdatePunchAnimate`) was read in the named 5.43 class. There a block
//! its holder may not break keeps the axe for the whole time even when its cracks are gone; here
//! it does not. Not compared with the running game.
use crate::{
    avatar::Player,
    clothing::{
        effects::{Figure, Sprite},
        emitter_callbacks::{alpha, one, scale},
        hands,
        late_emitters::{Held, Seen, slot},
    },
    particle_v2::{Curve, Emit, Field, Recipe},
    punch_effects::{Body, bearing, step},
};

pub const ITEM: u16 = 14072;
const HAND: usize = 5;
const SHOES: usize = 3;
const PANTS: usize = 2;
const AURA: u32 = 0x6f7;
const TRAIL: u32 = 0x6f8;
/// How it lies in the hand, in degrees.
const REST: f32 = -73.;
/// The seconds of its glow's round.
const ROUND: f32 = 2.5;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Phase {
    #[default]
    Held,
    Thrown,
    Back,
    Stuck,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct State {
    phase: Phase,
    /// The punch went at a block.
    block: bool,
    aim: [f32; 2],
    /// Seconds it may still stick.
    hold: f32,
    /// `m_punchAnimCountdown`, and how far from the hand it is.
    swing: f32,
    way: f32,
    angle: f32,
    left: bool,
    glow: f32,
    clock: f32,
}

fn hand(player: &Player) -> [f32; 2] {
    let [sx, sy] = crate::clothing::area_items::scale(player);
    Body::of(player).at(17.1 * sx, -6.8 * sy)
}
fn side(left: bool) -> f32 {
    if left { -1. } else { 1. }
}

impl State {
    fn target(&self, left: bool) -> [f32; 2] {
        [self.aim[0] - side(left) * 8., self.aim[1] - 24.]
    }
    fn step(&mut self, punching: bool, dt: f32) {
        self.phase = match self.phase {
            _ if punching => Phase::Thrown,
            Phase::Thrown | Phase::Back if !self.block => Phase::Back,
            Phase::Thrown => Phase::Stuck,
            other => other,
        };
        if matches!(self.phase, Phase::Held | Phase::Stuck) {
            (self.swing, self.way) = (0., 0.);
            return;
        }
        let near = |from: f32, to: f32, seconds: f32| from + (to - from) * (dt / seconds).min(1.);
        if self.phase == Phase::Back || self.block {
            self.swing = near(self.swing, 1., 0.16);
            if self.phase == Phase::Back {
                let from = if self.angle <= 0. { 360. } else { self.angle };
                self.angle = near(from, REST, 0.1);
            } else if self.swing < 1. {
                self.angle = self.swing * 940.;
            } else {
                let wave = (self.clock % 0.15 / 0.15 * std::f32::consts::TAU).sin();
                self.angle = (wave * 45.).clamp(0., 45.);
            }
            if self.swing >= 0.95 {
                self.swing = 1.;
            }
            if self.phase == Phase::Thrown {
                self.way = self.swing;
            } else {
                self.way = 1. - self.swing;
                if self.way <= 0.05 {
                    self.phase = Phase::Held;
                }
            }
        } else {
            self.way = near(self.way, 1., 0.16);
            self.swing = 1. - self.way;
            self.angle += dt / 0.05 * 90.;
            if self.angle > 360. {
                self.angle = 0.;
            }
        }
    }
    /// Where it is and how it is turned.
    fn place(&self, hand: [f32; 2], left: bool) -> ([f32; 2], f32) {
        match self.phase {
            Phase::Held => (hand, side(left) * REST),
            Phase::Stuck => (self.target(self.left), side(self.left) * 45.),
            _ => {
                let to = self.target(left);
                ([0, 1].map(|i| hand[i] + (to[i] - hand[i]) * self.way), side(left) * self.angle)
            }
        }
    }
}

/// One frame. `starts` is set when a punch begins, and `hurt` tells of the tile at a point whether
/// it is damaged, or nothing where there is no block.
pub fn update(player: &mut Player, starts: bool, dt: f32, hurt: impl Fn([f32; 2]) -> Option<bool>) {
    if player.looks()[HAND] != ITEM || player.state[0] & 1 << 16 != 0 || player.looks()[4] == 0x10c0 {
        player.clothing_punches.axe = State::default();
        return;
    }
    let mut state = player.clothing_punches.axe;
    state.clock = (state.clock + dt) % 600.;
    state.glow = (state.glow + dt) % ROUND;
    let own = hands::item_punch(player, hands::OWN);
    if let Some(target) = player.pose.interaction.as_ref().filter(|a| own && !a.build).map(|a| a.target) {
        state.aim = target;
        state.left = player.facing_left;
        if starts {
            state.block = hurt(target).is_some();
            state.hold = 7.;
        }
    }
    state.hold -= dt;
    if state.phase == Phase::Stuck && (state.hold <= 0. || hurt(state.aim) != Some(true)) {
        (state.phase, state.block, state.swing) = (Phase::Back, false, 0.);
    }
    state.step(own, dt);
    player.clothing_punches.axe = state;
}

/// The back arm while the axe is away.
pub fn arm(player: &Player) -> Option<f32> {
    let state = &player.clothing_punches.axe;
    if player.looks()[HAND] != ITEM || state.phase == Phase::Held {
        return None;
    }
    let left = player.facing_left;
    let (from, to, dir) = (hand(player), state.target(left), side(left));
    let mut angle = bearing([from[0], from[1] * dir], [to[0], to[1] * dir]);
    if angle > 180. {
        angle -= 360.;
    }
    angle -= 90. * dir;
    Some(match angle {
        v if !left => v.clamp(-175., -26.),
        v if v > 0. && v < 45. => -15.,
        v if v > 0. && v < 220. => v.max(190.),
        v if v < 0. && v > -20. => -20.,
        v => v,
    })
}

pub(super) fn hold(player: &Player, seen: &Seen, held: &mut Held) {
    let state = &player.clothing_punches.axe;
    if player.looks()[HAND] != ITEM || !matches!(state.phase, Phase::Thrown | Phase::Back) {
        return;
    }
    let (dir, [sx, sy], looks) = (seen.body.dir, seen.scale, player.looks());
    let mut at = [seen.base[0] + 8. * dir, seen.base[1] - 12.];
    let along = (dir * player.pose.angles[0] + 90.).to_radians();
    at = [at[0] + along.cos() * 6. * sx, at[1] + along.sin() * 6. * sy];
    if looks[SHOES] == 0x1cd8 && looks[PANTS] != 0xd88 {
        at[1] -= 6.;
    }
    let mut aura = Recipe::new(AURA);
    aura.emitter = Box::new(|vars, _| {
        (vars.particles_per_emission, vars.emission_interval) = (2, 0.1);
        (vars.inf_particles, vars.inf_life_time) = (true, true);
    });
    aura.particle = Box::new(move |p, birth, rand| {
        (p.life_time, p.vel_relative_to_emitter, p.flip_x) = (0.5, true, dir < 0.);
        // The emitter has no target, so the picture is turned to the corner of the world.
        p.initial_angle = bearing(birth.emitter, [0.; 2]);
        p.initial_scale = [0.25; 2];
        alpha(p, &[(0., 0.1), (0.5, 0.25), (1., 0.)]);
        let keys = [(0., 0.75), (0.5, 1.25), (1., 1.25)];
        let keys = keys.map(|(t, v)| (t, [v * 0.5 * sx, v * 0.5 * sy, 0., 0.])).to_vec();
        p.curves.push(Curve { field: Field::Scale, keys });
        one(p, "game/particles_large12.rttex", 64., [rand.int(8, 12), 3]);
    });
    held.push((slot(ITEM, 0), Emit { variant: dir as i32, scale: sx, ..Emit::new(AURA, at) }, Some(aura)));

    let (at, angle) = state.place(hand(player), player.facing_left);
    let tip = step(at, angle, 20. * dir);
    let mut trail = Recipe::new(TRAIL);
    trail.emitter = Box::new(|vars, _| {
        (vars.particles_to_emit, vars.particles_per_emission, vars.emission_interval) = (1, 1, 2.);
        vars.check_particle_num_to_emit = true;
    });
    trail.particle = Box::new(|p, _, rand| {
        p.life_time = 1.;
        p.curves.push(Curve { field: Field::Angle, keys: vec![(0., [0.; 4]), (1., [90., 90., 0., 0.])] });
        scale(p, &[(0., 0.5), (1., 0.1)]);
        alpha(p, &[(0., 1.), (1., 0.1)]);
        p.world_pos[1] += rand.float(-1., 1.) * 4.;
        one(p, "game/particles11.rttex", 32., [27, 10]);
        p.anim_frames = vec![[27, 10], [28, 10], [29, 10]];
        p.anim_frame_interval = 1. / 3.;
    });
    held.push((slot(ITEM, 1), Emit::new(TRAIL, tip), Some(trail)));
}

/// Puts the axe where it is, with its glow over it, and turns the glove with the arm.
pub(super) fn in_hand(list: &str, player: &Player, fig: Figure, arm: f32, sprites: &mut Vec<Sprite<'static>>) {
    if player.looks()[HAND] != ITEM {
        return;
    }
    if list == "HandOverBackArm" && player.clothing_punches.axe.phase != Phase::Held {
        sprites.iter_mut().for_each(|glove| glove.angle = side(player.facing_left) * arm);
    }
    if list != "HandUnderBackArm" {
        return;
    }
    let (state, body) = (&player.clothing_punches.axe, Body::of(player));
    let (at, angle) = state.place(hand(player), player.facing_left);
    sprites.truncate(1);
    let Some(axe) = sprites.first_mut() else { return };
    (axe.anchor, axe.angle) =
        ([at[0] - body.middle + fig.center, at[1] - body.bottom + fig.bottom], angle);
    (axe.alignment, axe.pivot) = (1, [0.; 2]);
    if state.phase == Phase::Stuck {
        axe.flipped = state.left;
    }
    if fig.shadow {
        return;
    }
    let bright = match state.glow {
        _ if matches!(state.phase, Phase::Thrown | Phase::Back) => 1.,
        t if t < 0.5 => 0.,
        t if t < 1. => (t - 0.5) * 2.,
        t if t < 2. => 1.,
        t => (ROUND - t) * 2.,
    };
    let mut glow = *axe;
    glow.cell[0] -= 1;
    glow.tint[3] = (bright * 253.) as u8;
    sprites.push(glow);
}

#[cfg(test)]
#[path = "axe_tests.rs"]
mod tests;
