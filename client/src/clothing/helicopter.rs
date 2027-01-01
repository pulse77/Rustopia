// SPDX-License-Identifier: MIT
//! Action Hero Helicopter and its royal version: muzzle flash, bullets, missiles with their smoke,
//! and the dust its rotor raises.
//!
//! Read in 5.43 `ActionHeroHelicopterRenderObject`. Every emitter is of the bare kind 0x65d, and
//! the class draws each particle itself. The running game's particle counts show that kind too.
use super::{
    emitter_callbacks::{alpha, pair, scale},
    late_emitters::{Held, Seen, slot},
    own_punches::{P10, Sent, fly, picture},
    shots::Stand,
};
use crate::{
    avatar::Player,
    emotes::Rand,
    particle_v2::{
        Emit, Field, ParticleSettings, Recipe,
        settings::{Birth, EmitterVars, PREMULTIPLIED},
    },
    punch_effects::{Body, bearing},
};
use std::sync::Arc;

pub(super) const PLAIN: u16 = 13412;
pub(super) const ROYAL: u16 = 13414;
const KIND: u32 = 0x65d;
/// With these shoes its `CalculateEdgeCasesOffset` lifts it a little more.
const HIGH_SHOES: u16 = 7384;
const SHOES: usize = 3;
/// `eAlignment`.
const DOWN_LEFT: i32 = 4;
const UPPER_CENTER: i32 = 5;
const DOWN_RIGHT: i32 = 7;

type Draw = Box<dyn Fn(&mut ParticleSettings, &Birth, &mut Rand) + Send + Sync>;
fn recipe(vars: impl Fn(&mut EmitterVars, &mut Rand) + Send + Sync + 'static, draw: Draw) -> Recipe {
    Recipe { emitter: Box::new(vars), particle: draw, ..Recipe::new(KIND) }
}
/// So many at a time, again and again for as long as the emitter lives.
fn burst(vars: &mut EmitterVars, life: f32, interval: f32) {
    (vars.life_time, vars.emission_interval) = (life, interval);
    (vars.inf_particles, vars.particles_per_emission) = (true, 1);
}

fn higher(player: &Player) -> f32 {
    if player.looks()[SHOES] == HIGH_SHOES { 6. } else { 0. }
}
/// Where the gun ends: `GetArmExtent` along the arm and `GetThumbExtent` above it.
fn barrel(player: &Player, item: u16) -> [f32; 2] {
    let body = Body::of(player).on_seat(player);
    let body = Body { lift: body.lift - higher(player), ..body };
    let (along, above) = if item == ROYAL { (24., 5.) } else { (18., 6.) };
    body.hand(player.pose.angles[1], along, above)
}

/// `OnPunchStart`: a bullet, and from the royal one a missile when there is a block to hit.
pub(super) fn start(player: &Player, item: u16, target: [f32; 2], out: &mut Sent) {
    let stand = Stand::of(player);
    let (dir, [sx, sy]) = (stand.dir, stand.scale);
    let mut send = |recipe: Recipe, at: [f32; 2]| {
        out.0.push((Some(Arc::new(recipe)), Emit { target, angle: dir, ..Emit::new(KIND, at) }));
    };
    let bullet: Draw = Box::new(move |p, _, _| {
        p.initial_angle = bearing(p.world_pos, target) - 90.;
        fly(p, target, 0.35);
        picture(p, P10, &[[28, 20]]);
    });
    send(recipe(|_, _| (), bullet), barrel(player, item));
    if item == ROYAL && player.clothing_punches.weapons.solid() {
        let [ex, ey] = stand.edge(player);
        let at = stand.from_feet([20. * dir * sx + ex, ey - higher(player) - 32. * sy]);
        send(missile(target, at, dir), at);
    }
}
/// It leaves straight ahead, and takes longer when the target is behind.
fn missile(target: [f32; 2], at: [f32; 2], dir: f32) -> Recipe {
    let time = if (target[0] - at[0]) * dir < 0. { 0.65 } else { 0.25 };
    let draw: Draw = Box::new(move |p, _, _| {
        p.life_time = time;
        (p.is_homing_missile, p.target_pos) = (true, target);
        p.initial_velocity = [dir * 500., 0.];
        p.initial_angle = if dir > 0. { 0. } else { 180. };
        picture(p, P10, &[[30, 20]]);
    });
    let smoke: Draw = Box::new(|p, _, rand| {
        (p.life_time, p.initial_angle) = (0.5, rand.int(0, 360) as f32);
        alpha(p, &[(0., 1.), (1., 0.)]);
        scale(p, &[(0., 0.5), (1., 1.)]);
        picture(p, P10, &[[31, 20]]);
    });
    let trail = recipe(move |vars, _| burst(vars, time, 0.025), smoke);
    Recipe { secondary: Some(Arc::new(trail)), ..recipe(|_, _| (), draw) }
}

/// The flash at the muzzle, which stays there.
pub(super) fn lasting(player: &Player, item: u16, target: [f32; 2]) -> Vec<(u32, Arc<Recipe>, Emit)> {
    let turned = player.pose.angles[1].rem_euclid(360.);
    let turned = if turned > 180. { 360. - turned } else { turned };
    let flash: Draw = Box::new(move |p, birth, _| {
        (p.life_time, p.vel_relative_to_emitter, p.initial_angle) = (0.25, true, turned);
        alpha(p, &[(0., 1.), (1., 0.)]);
        (p.initial_scale, p.blending_mode) = (birth.scale, PREMULTIPLIED);
        picture(p, P10, &[[29, 20]]);
    });
    let emit = Emit { target, angle: turned, ..Emit::new(KIND, barrel(player, item)) };
    vec![(8, Arc::new(recipe(|vars, _| burst(vars, 0.35, 0.35), flash)), emit)]
}

/// `OnJump` and `AddClothingParticles`. `jumped` is true in the update of a jump.
pub(super) fn update(player: &Player, seen: &Seen, jumped: bool, rand: &mut Rand, held: &mut Held) {
    let item = player.looks()[5];
    if !matches!(item, PLAIN | ROYAL) || seen.away {
        return;
    }
    let (dir, [sx, _]) = (seen.body.dir, seen.scale);
    let [ex, _] = Stand::of(player).edge(player);
    let (ahead, feet) = (22. * dir * sx, seen.body.at(0., 0.));
    let follow = |x: f32, y: f32| Emit { angle: dir, scale: sx, offset: [x, y], ..Emit::new(KIND, feet) };
    let hides = player.extra.seat.sitting && player.extra.seat.item == super::shots::HIDING_SEAT;
    if player.grounded && !hides {
        let speed = player.velocity[0];
        let (per, wait) = if speed == 0. { (2, rand.float(0.3, 0.55)) } else { (1, 0.25) };
        let vars = move |vars: &mut EmitterVars, _: &mut Rand| {
            (vars.particles_per_emission, vars.emission_interval) = (per, wait);
            (vars.inf_particles, vars.inf_life_time) = (true, true);
        };
        let draw: Draw = Box::new(move |p, birth, _| side_dust(p, if per > 1 { birth.index == 0 } else { speed < 0. }));
        held.push((slot(item, 0), follow(ahead + ex, 11.), Some(recipe(vars, draw))));
    }
    // Both are started by a jump and then run until they are over.
    let after = |emit: Emit| Emit { runs_on: !jumped, ..emit };
    let three = |vars: &mut EmitterVars, _: &mut Rand| vars.particles_per_emission = 3;
    held.push((slot(item, 1), after(follow(ahead, 0.)), Some(recipe(three, Box::new(jump_dust)))));
    let lines = recipe(|vars, _| burst(vars, 0.5, 0.5), Box::new(speed_lines));
    held.push((slot(item, 2), after(follow(ahead + ex, 0.)), Some(lines)));
}
fn side_dust(p: &mut ParticleSettings, flipped: bool) {
    p.life_time = 0.75;
    scale(p, &[(0., 0.75), (1., 1.5)]);
    alpha(p, &[(0., 1.), (1., 0.)]);
    (p.flip_x, p.initial_velocity) = (flipped, [if flipped { 20. } else { -20. }, 0.]);
    p.render_alignment = if flipped { DOWN_LEFT } else { DOWN_RIGHT };
    picture(p, P10, &[[25, 20]]);
}
fn jump_dust(p: &mut ParticleSettings, birth: &Birth, _: &mut Rand) {
    p.life_time = 1.;
    alpha(p, &[(0., 1.), (1., 0.)]);
    scale(p, &[(0., 1.), (1., 2.)]);
    picture(p, P10, &[[if birth.index == 2 { 26 } else { 25 }, 20]]);
    match birth.index {
        0 => (p.initial_velocity, p.interpolate_velocity, p.flip_x) = ([40., 0.], true, true),
        1 => (p.initial_velocity, p.interpolate_velocity) = ([-40., 0.], true),
        _ => p.world_pos[1] -= 10.,
    }
}
fn speed_lines(p: &mut ParticleSettings, _: &Birth, _: &mut Rand) {
    (p.life_time, p.vel_relative_to_emitter, p.parent_offset) = (0.5, true, [0., -30.]);
    alpha(p, &[(0., 1.), (1., 0.)]);
    pair(p, Field::Scale, &[(0., [1.5, 1.]), (1., [1.5, 4.])]);
    picture(p, P10, &[[27, 20]]);
    p.render_alignment = UPPER_CENTER;
}

#[cfg(test)]
#[path = "helicopter_tests.rs"]
mod tests;
