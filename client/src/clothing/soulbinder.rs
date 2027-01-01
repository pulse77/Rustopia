// SPDX-License-Identifier: MIT
//! The Soulbinder (`RoyalEnchantedCharmRenderObject`): three orbs circle the wearer with a trail
//! behind them, a book floats in front and opens at a punch, and the orbs fly to the punched tile,
//! circle there and come back.
//!
//! 5.63: the state `1402c1730`, `RenderInFront` `1402fdec0`, `RenderBook` `1402f1bc0`, `DrawOrb`
//! `1402d6630`, `OnPunchStart` `1402e94a0` and `EmitBookFlash` `1402d72f0`. The flight
//! (`State::Update`, `RenderOrbsOnPunch`) and the two particles were read in the named 5.43 class.
//! Not compared with the running game.
use crate::{
    avatar::Player,
    clothing::{
        effects::{Figure, Motion, Sprite},
        emitter_callbacks::{alpha, one, scale},
        late_emitters::{Held, Seen, slot},
        orbits,
    },
    particle_v2::{Emit, Recipe, settings::ADDITIVE},
};
use std::f32::consts::TAU;

pub const ITEM: u16 = 13632;
const CHEST: usize = 8;
const SHIRT: usize = 1;
const FACE: usize = 4;
const STEALTH_DEVICE: u16 = 10048;
const P11: &str = "game/particles11.rttex";
const L10: &str = "game/particles_large10.rttex";
const TRAIL: u32 = 0x68b;
const FLASH: u32 = 0x68f;
/// Seconds an orb takes to its target (`punchOrbsMoveDuration`).
const WAY: f32 = 0.2;
/// The life of the emitters of the book's flash.
const FLASHES: f32 = 0.21;
/// `s_BladesStartingPos`, `s_OrbsPunchingPos` and `orbPhaseShift`.
const LEAVES: [[f32; 2]; 3] = [[-19., -2.], [-19., 4.], [19., -1.]];
const ARRIVES: [[f32; 2]; 3] = [[0., -1.], [1., 0.], [-1., 0.]];
const PHASES: [u64; 3] = [0, 125, 375];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Phase {
    #[default]
    Home,
    Going,
    There,
    Returning,
}

#[derive(Clone, Debug, Default)]
pub struct State {
    /// Milliseconds since it was put on.
    clock: f64,
    phase: Phase,
    /// A punch of its own is going on.
    punches: bool,
    any_punch: bool,
    /// How far the orbs are on their way, and how far the places beside the wearer have become
    /// those around the target.
    way: f32,
    turn: f32,
    /// Where each orb left its round, how far it was from there when this punch began, and how
    /// far it is now.
    home: [[f32; 2]; 3],
    began: [[f32; 2]; 3],
    away: [[f32; 2]; 3],
    /// Where each orb is.
    at: [[f32; 2]; 3],
    target: [f32; 2],
    flash: Option<f32>,
}

/// A punch of the charm begins.
pub(super) fn start(player: &mut Player) {
    let state = &mut player.clothing_punches.soulbinder;
    (state.began, state.way, state.punches) = (state.away, 0., true);
}

/// `bookPos`, from the middle of the feet.
fn book_place(state: &State, left: bool, ms: u64) -> [f32; 2] {
    let side = if left { -1. } else { 1. };
    let sway = if state.phase == Phase::Home { [2., 2.] } else { [0., 1.] };
    let wave = |period: u64| ((ms % period) as f32 / period as f32 * TAU).sin();
    [16. * side - sway[0] * wave(2800), -10. - sway[1] * wave(2000)]
}

impl State {
    fn step(&mut self, punching: bool, dt: f32) {
        let active = self.punches && punching;
        match self.phase {
            Phase::Home if active => (self.phase, self.turn) = (Phase::Going, 0.),
            Phase::Going => {
                if self.turn >= 1. {
                    (self.phase, self.turn) = (Phase::There, 1.);
                }
                if !active {
                    self.phase = Phase::Returning;
                }
            }
            Phase::There if !active => (self.phase, self.began) = (Phase::Returning, [[0.; 2]; 3]),
            Phase::Returning => {
                if self.turn <= 0. {
                    (self.phase, self.turn) = (Phase::Home, 0.);
                }
                if active {
                    (self.phase, self.turn, self.way, self.began) = (Phase::Going, 0., 0., [[0.; 2]; 3]);
                }
            }
            _ => {}
        }
        self.punches = active;
        let part = dt / WAY;
        match self.phase {
            Phase::Home => {}
            Phase::Going => (self.turn, self.way) = (self.turn + part, self.way + part),
            Phase::There => self.way += part,
            Phase::Returning => (self.turn, self.way) = (self.turn - part, self.way - part),
        }
        self.way = self.way.clamp(0., 1.);
    }
    /// Places the orbs: `circling` is where their rounds are now.
    fn place(&mut self, circling: [[f32; 2]; 3], dir: f32) {
        if matches!(self.phase, Phase::Home | Phase::Returning) {
            self.home = circling;
        }
        if self.phase == Phase::Home {
            self.at = circling;
            return;
        }
        for n in 0..3 {
            let round = if self.phase == Phase::There {
                let (sin, cos) = (((self.clock as u64 + PHASES[n]) % 500) as f32 / 500. * TAU).sin_cos();
                [cos * 8., sin * 8.]
            } else {
                [0.; 2]
            };
            let leaves = [LEAVES[n][0] * dir, LEAVES[n][1]];
            for i in 0..2 {
                let (home, began) = (self.home[n][i], self.began[n][i]);
                self.away[n][i] = (self.target[i] - (began + home)) * self.way + began;
                let beside = leaves[i] + (ARRIVES[n][i] * 8. - leaves[i]) * self.turn;
                self.at[n][i] = home + self.away[n][i] + beside + round[i];
            }
        }
    }
    /// Far from home an orb is in front of everybody.
    fn behind(&self, depth: f32) -> bool {
        (self.phase == Phase::Home || self.way <= 0.5) && depth < 0.
    }
}

fn hidden(player: &Player) -> bool {
    let looks = player.looks();
    looks[SHIRT] == STEALTH_DEVICE
        || matches!(looks[FACE], 0x10a4 | 0x10c0)
        || player.state[0] & 1 << 16 != 0
        || crate::body_effects::fighter(player)
}

pub(super) fn update(player: &mut Player, seen: &Seen, dt: f32, held: &mut Held) {
    if player.looks()[CHEST] != ITEM {
        player.clothing_punches.soulbinder = State::default();
        return;
    }
    let mut state = std::mem::take(&mut player.clothing_punches.soulbinder);
    state.clock += f64::from(dt) * 1000.;
    state.step(seen.punching, dt);
    let ([sx, sy], [x, y], dir) = (seen.scale, seen.base, seen.body.dir);
    let souls = std::array::from_fn(|n| orbits::soul(n, state.clock as u64));
    let circling = souls.map(|soul: orbits::Soul| [x + soul.at[0] * sx, y + soul.at[1] * sy]);
    if let Some(target) = seen.target {
        state.target = target;
    }
    state.place(circling, dir);
    if hidden(player) {
        player.clothing_punches.soulbinder = state;
        return;
    }
    if matches!(state.phase, Phase::Home | Phase::There) && player.state[1] & 1 << 10 == 0 {
        for (n, soul) in souls.iter().enumerate() {
            let mut recipe = Recipe::new(TRAIL);
            recipe.emitter = Box::new(|vars, _| {
                (vars.particles_to_emit, vars.particles_per_emission, vars.emission_interval) = (1, 2, 0.1);
                (vars.inf_particles, vars.inf_life_time) = (true, true);
            });
            recipe.particle = Box::new(|p, _, rand| {
                (p.life_time, p.in_specific_order) = (0.2, true);
                (p.gravity_vector, p.use_gravity) = ([0., 25.], true);
                p.world_pos[1] += 8.;
                p.initial_scale = [rand.float(0.5, 0.9); 2];
                p.initial_angle = rand.float(0., 360.);
                alpha(p, &[(0., 1.), (0.3, 1.), (1., 0.)]);
                p.blending_mode = ADDITIVE;
                one(p, P11, 32., [0, 9]);
            });
            let depth = if state.phase == Phase::There && state.way > 0.5 { 1. } else { soul.depth };
            let emit = Emit { angle: depth, offset: [0., -8. * sy], ..Emit::new(TRAIL, state.at[n]) };
            held.push((slot(ITEM, n as u32), Emit { behind: state.behind(depth), ..emit }, Some(recipe)));
        }
    }
    if seen.punching && !state.any_punch {
        state.flash = Some(0.);
    }
    state.any_punch = seen.punching;
    if let Some(time) = state.flash {
        let [bx, by] = book_place(&state, dir < 0., state.clock as u64);
        for (n, [ox, oy]) in [[-5., 2.], [5., 4.]].into_iter().enumerate() {
            let mut recipe = Recipe::new(FLASH);
            recipe.emitter = Box::new(|vars, _| {
                (vars.particles_to_emit, vars.particles_per_emission, vars.life_time) = (1, 1, FLASHES);
                (vars.inf_particles, vars.check_particle_num_to_emit) = (true, true);
            });
            recipe.particle = Box::new(|p, _, _| {
                (p.life_time, p.vel_relative_to_emitter, p.blending_mode) = (0.2, true, ADDITIVE);
                alpha(p, &[(0., 0.), (0.3, 1.), (0.7, 1.), (1., 0.)]);
                scale(p, &[(0., 0.5), (0.7, 1.)]);
                one(p, P11, 32., [7, 8]);
            });
            let at = [x + bx * sx, y + by * sy];
            let emit = Emit { offset: [ox * dir * sx, oy * sy], ..Emit::new(FLASH, at) };
            held.push((slot(ITEM, 3 + n as u32), emit, Some(recipe)));
        }
        state.flash = Some(time + dt).filter(|t| *t < FLASHES);
    }
    player.clothing_punches.soulbinder = state;
}

/// What is behind the wearer, or in front.
pub fn draw(player: &Player, behind: bool, motion: Motion, fig: Figure, out: &mut Vec<Sprite<'static>>) {
    if fig.shadow {
        return;
    }
    let state = &player.clothing_punches.soulbinder;
    // A mannequin has no clock of its own.
    let ms = if state.clock > 0. { state.clock as u64 } else { fig.ms };
    let home = if state.phase == Phase::Home { None } else { Some(crate::punch_effects::Body::of(player)) };
    if !behind && player.pose.state != crate::avatar_animation::AnimationState::Swim {
        let [x, y] = book_place(state, motion.left, ms);
        let moves = motion.velocity[0].hypot(motion.velocity[1]) > 0.1;
        let row = if motion.punching { 5 } else { 3 + u32::from(moves) };
        out.push(Sprite {
            scale: [0.75; 2],
            flipped: motion.left,
            ..Sprite::new(P11, [(ms / 200 % 8) as u32, row], [fig.center + x, fig.bottom + y], 1, fig.tint)
        });
    }
    for n in 0..3 {
        let soul = orbits::soul(n, ms);
        if state.behind(soul.depth) != behind {
            continue;
        }
        let Some(body) = home else {
            let at = [fig.center + soul.at[0], fig.bottom + soul.at[1]];
            out.push(Sprite { scale: [soul.size; 2], ..Sprite::new(P11, soul.cell, at, 1, fig.tint) });
            continue;
        };
        let at = [state.at[n][0] - body.middle + fig.center, state.at[n][1] - body.bottom + fig.bottom];
        if state.phase == Phase::Going {
            out.extend(streak(state, n, at, fig));
        }
        out.push(Sprite {
            scale: [0.5; 2],
            flipped: motion.left,
            ..Sprite::new(P11, soul.cell, at, 1, fig.tint)
        });
    }
}

/// What a leaving orb draws after itself, longer the farther it is.
fn streak(state: &State, n: usize, at: [f32; 2], fig: Figure) -> Option<Sprite<'static>> {
    let home = state.home[n];
    let way = [0, 1].map(|i| ARRIVES[n][i] * 8. + state.target[i] - home[i]);
    let length = way[0].hypot(way[1]).max(f32::EPSILON);
    let (sin, cos) = (way[1] / length, way[0] / length);
    let gone = (state.at[n][0] - home[0]) * cos + (state.at[n][1] - home[1]) * sin;
    let far = gone.clamp(0., 100.) / 100.;
    let width = far * 1.5 * 0.5;
    let back = width * -20.;
    (far > 0.).then(|| Sprite {
        size: [64; 2],
        scale: [width, 0.5],
        angle: sin.atan2(cos).to_degrees(),
        additive: true,
        ..Sprite::new(L10, [15, 4], [at[0] + back * cos, at[1] + back * sin], 1, fig.tint)
    })
}

/// The sheets it takes besides those of the orbs.
pub const SHEETS: [&str; 2] = [P11, L10];

#[cfg(test)]
#[path = "soulbinder_tests.rs"]
mod tests;
