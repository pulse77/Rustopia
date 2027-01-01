// SPDX-License-Identifier: MIT
//! The four ghosts of the Dark King's Crown (`GhastlyCrownRenderObject`): they circle the wearer, fly
//! to what is punched, go round it and come back. The circling ones are a row of
//! `clothing::emitters`, those of a broken tile are in `clothing::item_hits`.
//!
//! Read in the named 5.43 class. Found again in 5.63: where they fly to (140201060) and the arm
//! (14023a6f0, in `clothing::punch_poses`). Not compared with the running game.
use crate::{
    avatar::Player,
    clothing::{
        effects::{Figure, Sprite},
        emitter_callbacks::{alpha, one, pair},
        late_emitters::{Held, Seen, slot},
    },
    particle_v2::{Curve, Emit, Field, ParticleSettings, Recipe},
};
use std::sync::Arc;

pub const CROWN: u16 = 13964;
const P10: &str = "game/particles10.rttex";
const P11: &str = "game/particles11.rttex";
const ADDITIVE: i32 = 1;
/// How long a flight takes, and how long the crown takes to glow and fade.
const FLIGHT: f32 = 0.2;
const GLOW_MS: f32 = 5000.;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Phase {
    #[default]
    Idle,
    Going,
    Punching,
    Returning,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct State {
    phase: Phase,
    at: [f32; 2],
    speed: f32,
    /// The target moved while they were busy with it.
    follows: bool,
    /// Milliseconds since the ghosts came home.
    glow: f32,
    /// The middle of the tile hit last.
    tile: Option<[f32; 2]>,
}
impl State {
    /// `OnDamagedTile` and `OnDestroyedTile`.
    pub fn strike(&mut self, tile: [f32; 2]) {
        self.tile = Some(tile);
    }
    /// Whether the ghosts are away from the head.
    pub fn out(&self) -> bool {
        self.phase != Phase::Idle
    }
    /// `State::Update` and `UpdateEmitter`.
    fn step(&mut self, home: [f32; 2], target: Option<[f32; 2]>, dt: f32, ms: f32) {
        let before = self.phase;
        let goal = target.unwrap_or(home);
        match self.phase {
            Phase::Idle => {
                self.follows = false;
                if target.is_some() {
                    self.phase = Phase::Going;
                }
            }
            // The punch may end on the way; they fly on all the same.
            Phase::Going if target.is_none() => self.phase = Phase::Returning,
            Phase::Going if self.at == goal => self.phase = Phase::Punching,
            Phase::Punching if target.is_none() => self.phase = Phase::Returning,
            Phase::Punching if self.at != goal => (self.phase, self.follows) = (Phase::Going, true),
            Phase::Returning => {
                self.follows = false;
                if target.is_some() {
                    self.phase = Phase::Going;
                } else if self.at == home {
                    self.phase = Phase::Idle;
                }
            }
            _ => {}
        }
        let to = match self.phase {
            Phase::Idle => {
                (self.at, self.tile) = (home, None);
                self.glow = if before == Phase::Idle { self.glow + ms } else { 0. };
                return;
            }
            Phase::Punching => return,
            Phase::Going => goal,
            Phase::Returning => home,
        };
        let way = [to[0] - self.at[0], to[1] - self.at[1]];
        let length = way[0].hypot(way[1]);
        if before != self.phase {
            self.speed = if length > 0. { length / FLIGHT } else { 300. };
        }
        let reach = self.speed * dt;
        self.at = if length <= reach { to } else { std::array::from_fn(|i| self.at[i] + way[i] / length * reach) };
    }
    /// How bright the crown glows, 0 to 1.
    fn light(&self) -> f32 {
        if self.out() {
            return 1.;
        }
        match self.glow % GLOW_MS / GLOW_MS {
            t if t < 0.2 => 0.,
            t if t < 0.4 => (t - 0.2) * 5.,
            t if t < 0.8 => 1.,
            t => (1. - t) * 5.,
        }
    }
}

pub(super) fn update(player: &mut Player, seen: &Seen, dt: f32, held: &mut Held) {
    if player.looks()[0] != CROWN {
        return;
    }
    let edge = if player.extra.seat.sitting {
        let feet = seen.body.at(0., 0.);
        [seen.base[0] - feet[0], seen.base[1] - feet[1]]
    } else {
        [0., seen.body.lift]
    };
    let target = seen.target.filter(|_| !seen.away);
    let goal = target.map(|[x, y]| [x - 16. - edge[0], y + 32. - edge[1]]);
    for n in 0..super::draws(player) {
        let ms = if n == 0 { dt * 1000. } else { 0. };
        player.clothing_punches.ghosts.step(seen.body.at(0., 0.), goal, dt, ms);
    }
    let state = player.clothing_punches.ghosts;
    if state.out() && !seen.away && !crate::clothing::look_changes::particles_hidden(player, false) {
        let variant = i32::from(state.phase == Phase::Punching || state.follows);
        held.push((slot(CROWN, 1), Emit { variant, ..Emit::new(0x6d6, state.at) }, Some(around())));
        if let Some(tile) = state.tile {
            held.push((slot(CROWN, 2), Emit::new(0x6d8, tile), Some(cloud())));
        }
    }
}

fn around() -> Recipe {
    let mut recipe = Recipe::new(0);
    recipe.emitter = Box::new(|vars, _| {
        (vars.inf_particles, vars.inf_life_time) = (true, true);
        (vars.particles_per_emission, vars.emission_interval) = (4, 0.6);
    });
    recipe.particle = Box::new(|p, birth, rand| {
        let index = birth.index.rem_euclid(4);
        let late = rand.float(0., 0.2);
        (p.vel_relative_to_emitter, p.life_time) = (true, 0.6);
        let [x, y] = [[-44., 24.], [24., 24.], [-44., -24.], [24., -24.]][index as usize];
        let way = if rand.int(0, 2) == 0 { 1. } else { -1. };
        let mut by = || rand.float(3.5, 7.75) * way;
        let bend = [by(), by(), by(), by()];
        let near = [rand.float(0.25, 0.5), rand.float(0.5, 0.75)];
        pair(p, Field::ParentOffset, &[
            (0., [x, y]),
            (0.25, [x + bend[0], near[0] * y - bend[1]]),
            (late + 0.5, [0., 0.]),
            (0.75, [x - bend[2], near[1] * y + bend[3]]),
            (1., [x, y]),
        ]);
        let (first, second) = (f32::from(index as u8 & 1), f32::from(index as u8 & 1 ^ 1));
        let flips = vec![(late + 0.5, [first; 4]), (late + 0.51, [second; 4])];
        p.curves.push(Curve { field: Field::FlipX, keys: flips });
        pair(p, Field::Scale, &[(0., [0.2; 2]), (0.25, [0.3; 2]), (0.5, [0.6; 2]), (late + 0.55, [0.2; 2])]);
        alpha(p, &[(0., 0.1), (0.35, 1.), (0.5, 1.), (0.75, 1.), (1., 0.1)]);
        let column = (index & 1) * 4 + 8;
        one(p, P11, 32., [column, 6]);
        p.anim_frames = (column..column + 4).map(|x| [x, 6]).collect();
        (p.anim_frame_interval, p.anim_loop) = (0.2, true);
    });
    recipe.secondary = Some(Arc::new(wake()));
    recipe
}
/// `EmitTrial`.
fn wake() -> Recipe {
    let mut recipe = Recipe::new(0);
    recipe.emitter = Box::new(|vars, _| {
        (vars.life_time, vars.inf_particles) = (0.4, true);
        (vars.particles_per_emission, vars.emission_interval, vars.scale_modifier) = (1, 0.02, [0.2; 2]);
    });
    recipe.particle = Box::new(|p: &mut ParticleSettings, _, _| {
        p.life_time = 0.2;
        alpha(p, &[(0., 0.15), (1., 0.)]);
        pair(p, Field::Scale, &[(0., [0.5; 2]), (1., [1.; 2])]);
        one(p, P10, 32., [31, 20]);
        p.blending_mode = ADDITIVE;
    });
    recipe
}

/// A smoke over the tile hit last, one every second: `EmitPunchCloud`.
fn cloud() -> Recipe {
    let mut recipe = Recipe::new(0);
    recipe.emitter = Box::new(|vars, _| {
        (vars.inf_life_time, vars.inf_particles, vars.emission_interval) = (true, true, 1.);
    });
    recipe.particle = Box::new(|p, _, rand| {
        (p.life_time, p.initial_scale, p.initial_angle) = (0.3, [2.; 2], rand.float(0., 360.));
        one(p, P11, 32., [19, 6]);
        p.anim_frames = (19..29).map(|x| [x, 6]).collect();
        (p.anim_frame_interval, p.anim_loop) = (0.03, false);
    });
    recipe
}

/// The glow over the crown follows the ghosts.
pub(super) fn shine(id: u16, player: &Player, sprites: &mut [Sprite<'_>], fig: Figure) {
    if id != CROWN || fig.shadow {
        return;
    }
    let light = player.clothing_punches.ghosts.light();
    for glow in sprites.iter_mut().filter(|s| s.cell == [30, 6]) {
        glow.tint[3] = (light * 255.) as u8;
    }
}

#[cfg(test)]
#[path = "ghosts_tests.rs"]
mod tests;
