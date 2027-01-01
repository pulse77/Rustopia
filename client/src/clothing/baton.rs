// SPDX-License-Identifier: MIT
//! `BandLeadersBatonRenderObject`: the Band Leader's Baton turns in the hand all the time, is
//! thrown into the air every two to four seconds of a walk, flies at what its holder punches and
//! comes back with a flash.
//!
//! 5.63: OnPunchStart `140354100`, AddClothingParticles `140335ce0`, UpdatePunch `14037dbc0`. The
//! clock (`State::Update`), `RenderHandItem` and the three particles were read in the named 5.43
//! class. Not compared with the running game.
use crate::{
    avatar::Player,
    avatar_animation::AnimationState,
    clothing::{
        effects::Sprite,
        emitter_callbacks::{alpha, one},
        late_emitters::{Held, Seen, slot},
    },
    emotes::Rand,
    particle_v2::{Birth, Emit, ParticleSettings, Recipe},
};
use std::sync::Arc;

pub const ITEMS: [u16; 2] = [14050, 16308];
const HAND: usize = 5;
const SHIRT: usize = 1;
const STEALTH_DEVICE: u16 = 10048;
const HIDING_SEAT: u16 = 0x644;
const PROJECTILE: u32 = 0x6e0;
const THROW: u32 = 0x6e1;
const HIT: u32 = 0x6e2;
const FLASH: u32 = 0x6e3;
const SPARKLES: u32 = 0x6e4;
/// Seconds.
const FLIGHT: f32 = 0.75;
const ENDING: f32 = 0.4;

#[derive(Clone, Debug, Default)]
pub struct State {
    /// Degrees.
    angle: f32,
    /// How much of the wait for the next throw is over, and how many seconds it takes.
    waited: f32,
    wait: Option<f32>,
    /// Seconds the baton has been in the air.
    flies: Option<f32>,
    /// Seconds since the last punch ended.
    ends: Option<f32>,
    went: bool,
    punched: bool,
    rand: Rand,
}

fn holds(player: &Player) -> bool {
    ITEMS.contains(&player.looks()[HAND])
}

/// One update, and the emitters that run during it.
pub(super) fn update(player: &mut Player, seen: &Seen, dt: f32, held: &mut Held) {
    if !holds(player) {
        player.clothing_punches.baton = State::default();
        return;
    }
    let mut state = std::mem::take(&mut player.clothing_punches.baton);
    let pose = player.pose.state;
    let goes = !seen.punching && matches!(pose, AnimationState::Walk | AnimationState::Air);
    let wait = *state.wait.get_or_insert_with(|| state.rand.float(2., 4.));
    if let Some(time) = state.flies {
        state.flies = Some(time + dt).filter(|t| *t < FLIGHT);
    } else if goes {
        state.waited += dt / wait;
        // It leaves the hand when it is next drawn there.
        if state.waited >= 1. && player.extra.disguise == 0 {
            (state.waited, state.flies, state.wait) = (0., Some(0.), None);
        }
    } else if state.went {
        (state.waited, state.wait) = (0., None);
    }
    state.angle = (state.angle - seen.body.dir * dt * 720.) % 360.;
    if state.punched && !seen.punching {
        state.ends = Some(0.);
    }
    state.ends = state.ends.map(|t| t + dt).filter(|t| *t <= ENDING);
    (state.went, state.punched) = (goes, seen.punching);

    let seat = &player.extra.seat;
    let stealth = player.looks()[SHIRT] == STEALTH_DEVICE && !seat.sitting;
    if !matches!(pose, AnimationState::Dead | AnimationState::Swim) && !seen.away && !stealth {
        let hides = seat.sitting && seat.item == HIDING_SEAT;
        let (id, dir, [_, sy]) = (player.looks()[HAND], seen.body.dir, seen.scale);
        let on = |kind: u32, up: f32| Emit { angle: dir, offset: [0., -up * sy], ..Emit::new(kind, seen.base) };
        if state.ends.is_some() && !hides {
            held.push((slot(id, 0), on(SPARKLES, 0.), None));
            held.push((slot(id, 1), on(FLASH, 16.), None));
        }
        if state.flies.is_some() {
            let mut recipe = Recipe::new(THROW);
            recipe.emitter = Box::new(|vars, _| {
                (vars.particles_to_emit, vars.particles_per_emission) = (1, 1);
                (vars.life_time, vars.emission_interval) = (FLIGHT, FLIGHT);
                (vars.inf_particles, vars.check_particle_num_to_emit) = (true, true);
            });
            recipe.particle = Box::new(move |p, _, _| {
                (p.life_time, p.vel_relative_to_emitter) = (FLIGHT, true);
                (p.gravity_vector, p.use_gravity) = ([0., -130.], true);
                (p.initial_angle, p.initial_rotation_rate) = (80., dir * -1000.);
                alpha(p, &[(0., 1.), (0.7, 1.), (0.9, 0.)]);
                picture(p);
            });
            held.push((slot(id, 2), on(THROW, 16.), Some(recipe)));
        }
    }
    player.clothing_punches.baton = state;
}

fn picture(p: &mut ParticleSettings) {
    one(p, "game/particles11.rttex", 32., [24, 4]);
}

/// A punch begins: the baton flies at the target and, when it is there, bounces off.
pub(super) fn start(player: &Player, target: [f32; 2], scale: [f32; 2]) -> [(Option<Arc<Recipe>>, Emit); 2] {
    let body = crate::punch_effects::Body::of(player);
    let shot = |kind: u32, life: f32, every: Option<f32>| {
        let mut recipe = Recipe::new(kind);
        recipe.emitter = Box::new(move |vars, _| {
            (vars.particles_to_emit, vars.particles_per_emission, vars.life_time) = (1, 1, life);
            if let Some(every) = every {
                vars.emission_interval = every;
            }
        });
        recipe
    };
    let from = [body.middle, body.bottom - 14. * scale[1]];
    let mut flight = shot(PROJECTILE, 0.25, Some(0.25));
    flight.particle = Box::new(move |p, birth, rand| {
        (p.life_time, p.target_pos, p.rotate_with_velocity) = (0.25, target, true);
        p.initial_velocity = [0, 1].map(|i| (target[i] - birth.emitter[i]) / 0.25);
        p.initial_rotation_rate = rand.float(-1440., 1440.);
        p.final_rotation_rate = rand.float(-1440., 1440.);
        picture(p);
    });
    let feet = [body.middle, body.bottom];
    let mut bounce = shot(HIT, 2.5, None);
    bounce.particle = Box::new(move |p, birth, rand| bounces(p, birth, feet, rand));
    [
        (Some(Arc::new(flight)), Emit { target, scale: scale[0], ..Emit::new(PROJECTILE, from) }),
        (Some(Arc::new(bounce)), Emit { target: feet, scale: scale[0], delay: 0.25, ..Emit::new(HIT, target) }),
    ]
}
fn bounces(p: &mut ParticleSettings, birth: &Birth, back: [f32; 2], rand: &mut Rand) {
    let y = rand.int(-75, 75) as f32 + back[1] - birth.emitter[1];
    let x = rand.int(-75, 75) as f32 + back[0] - birth.emitter[0];
    let length = x.hypot(y).max(f32::EPSILON);
    let [x, y] = [x, y].map(|v| v / length * 75.);
    p.life_time = 0.5;
    p.target_pos = [p.world_pos[0] + x, p.world_pos[1] + y];
    let way = [0, 1].map(|i| p.target_pos[i] - birth.emitter[i]);
    (p.gravity_vector, p.use_gravity) = ([0., 50.], true);
    p.initial_velocity = [way[0] * 2., way[1] * 2. - 50.];
    (p.initial_angle, p.initial_rotation_rate) = if x <= 0. { (80., -1000.) } else { (100., 1000.) };
    (p.initial_alpha, p.final_alpha, p.interpolate_alpha) = (1., 0., true);
    picture(p);
}

/// The turning baton, unless it is away from the hand (`RenderHandItem`). `None` for other items.
pub(super) fn in_hand(player: &Player, sprites: &mut Vec<Sprite<'static>>) {
    if !holds(player) {
        return;
    }
    let state = &player.clothing_punches.baton;
    let pose = player.pose.state;
    let punches = player.pose.interaction.as_ref().is_some_and(|a| !a.build);
    let flies = state.flies.is_some() && player.extra.disguise == 0;
    if punches
        || flies
        || state.ends.is_some() && pose == AnimationState::Idle
        || matches!(pose, AnimationState::Dead | AnimationState::Swim)
    {
        sprites.clear();
    }
    for sprite in sprites {
        (sprite.angle, sprite.pivot, sprite.flipped) = (state.angle, [0.; 2], false);
    }
}

#[cfg(test)]
#[path = "baton_tests.rs"]
mod tests;
