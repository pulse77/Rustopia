// SPDX-License-Identifier: MIT
//! Shots of hand-held weapons whose class draws every particle itself (`UpdateEmitterCallback`),
//! so that the kind's number says nothing about the look.
//!
//! Read in the 5.63 runtime dump and the named 5.43 sources; the class is named at each item.
//! Nothing was compared with the running game.
use super::{
    helicopter,
    own_punches::{P10, P11, Pace, Paint, Sent, Shot, fly, paced, picture, recipe},
    shots::{SHIRT, STEALTH_DEVICE, Stand, add, muzzle, tile_centre},
    weapons::{curve, jitter, large},
};
use crate::{
    avatar::Player,
    emotes::Rand,
    particle_v2::{Emit, EmitterVars, Recipe},
    particle_v2::settings::{Curve, Field, ParticleSettings},
    punch_effects::{bearing, step},
};
use std::sync::Arc;

const CORNED_BEEF: u16 = 13332;
const CARROT_LANCE: u16 = 13366;
const EGG_GRENADES: u16 = 13368;
pub(super) const FRUIT_BRIGADE: u16 = 13498;
const TRIDENT: u16 = 13638;
const RIDING_LEMBUSWANA: u16 = 13642;
const SOARING_BEAST: u16 = 13936;
const CHOCOLATIER: u16 = 13962;
const SPOOKY_SCEPTER: u16 = 13970;
const CONFETTI_POPPER: u16 = 14154;
const CRAB_CLAW: u16 = 14158;

const L9: &str = "game/particles_large9.rttex";
const L10: &str = "game/particles_large10.rttex";
const L11: &str = "game/particles_large11.rttex";
/// Of `charFlags2`.
const SWIMS: u32 = 1 << 10;
/// `eAlignment`.
const DOWN_CENTER: i32 = 2;
const ADDITIVE: i32 = 1;
const PREMULTIPLIED: i32 = 2;

/// `candyParticleFrames`: a whole candy and a broken one of each of three colours.
const CANDIES: [[i32; 2]; 6] = [[8, 7], [11, 7], [10, 7], [13, 7], [9, 7], [12, 7]];

fn stealthy(player: &Player) -> bool {
    !player.extra.seat.sitting && player.looks()[SHIRT] == STEALTH_DEVICE
}
/// The middle of the seat that hides who sits on it.
fn hidden(player: &Player) -> Option<[f32; 2]> {
    let seat = &player.extra.seat;
    (seat.sitting && seat.item == super::shots::HIDING_SEAT).then(|| seat.tile.map(|v| v as f32 * 32. + 16.))
}
/// The end of a long thing in the front hand (`CalculateRenderFrontArmHandSpotForLongHandItem`).
fn long_hand(player: &Player, stand: &Stand) -> [f32; 2] {
    let body = stand.body.on_seat(player);
    step(body.shoulder(), body.dir * player.pose.angles[1] + 90., 8. * body.scale[0])
}
/// Where the Creepy Chocolatier's Cane throws from (1402e7eb0).
fn cane(player: &Player, stand: &Stand, target: [f32; 2]) -> [f32; 2] {
    let hand = long_hand(player, stand);
    if stealthy(player) {
        return hand;
    }
    let (from, reach) = hidden(player).map_or((hand, 18.), |at| (at, 16.));
    let (x, y) = (target[0] - from[0], target[1] - from[1]);
    let far = x.hypot(y).max(f32::EPSILON);
    let reach = reach * stand.scale[0];
    [from[0] + x / far * reach, from[1] + y / far * reach + 3.]
}
/// `SoaringBeastRenderObject::UpdatePunchParticles`.
fn beast(player: &Player, stand: &Stand) -> [f32; 2] {
    if let Some(at) = hidden(player) {
        return at;
    }
    if stealthy(player) {
        return stand.body.hand(player.pose.angles[1], 6., 4.);
    }
    let [ex, ey] = stand.edge(player);
    stand.from_feet(stand.sized([6. * stand.dir + ex, ey - 88.]))
}
/// `FruitBrigadeRenderObject::GetFireSpot`: the cannon behind the seat of the cart.
fn cart(player: &Player, stand: &Stand, flash: bool) -> [f32; 2] {
    let ([sx, sy], lift) = (stand.scale, stand.body.lift);
    let up = if flash { 3. * sy } else { 0. };
    match crate::furniture::chair_position(player) {
        Some([x, y]) => [if player.facing_left { x } else { x - 14. * sy }, y - 42. * sy - up],
        None => stand.from_feet([-18. * stand.dir * sx, (lift * 0.8 - 24.) * sy - up]),
    }
}

/// An emitter whose class also sets how many particles it sends out.
fn tuned(kind: u32, paint: Paint, tune: fn(&mut EmitterVars, &mut Rand)) -> Recipe {
    let drawn = paced(kind, Pace::Free, paint);
    let inner = drawn.clone();
    Recipe {
        emitter: Box::new(move |vars, rand| {
            tune(vars, rand);
            let (per, life) = (vars.particles_per_emission, vars.life_time);
            (drawn.emitter)(vars, rand);
            (vars.particles_per_emission, vars.life_time) = (per, life);
        }),
        particle: Box::new(move |p, birth, rand| (inner.particle)(p, birth, rand)),
        ..Recipe::new(kind)
    }
}

/// `OnPunchStart`. False for an item that is not here.
pub(super) fn start(player: &Player, item: u16, target: [f32; 2], count: i32, rand: &mut Rand, out: &mut Sent) -> bool {
    let stand = Stand::of(player);
    let (dir, [sx, sy]) = (stand.dir, stand.scale);
    let from = |kind: u32, at: [f32; 2]| Emit { target, angle: dir, ..Emit::new(kind, at) };
    let mut send = |recipe: Arc<Recipe>, emit: Emit| out.0.push((Some(recipe), emit));
    match item {
        helicopter::PLAIN | helicopter::ROYAL => helicopter::start(player, item, target, out),
        CORNED_BEEF => out.0.push((None, from(0x640, muzzle(player, target, 24.)))),
        // `index` runs through the six candies; the burst has the colour of the pair.
        CHOCOLATIER => {
            let index = count.rem_euclid(6);
            let frames = Some(CANDIES[index as usize]);
            send(recipe(0x6ce, Some(0.25), candy), Emit { frames, ..from(0x6ce, cane(player, &stand, target)) });
            let burst = |kind: u32| Emit { variant: index / 2, ..Emit::new(kind, tile_centre(target)) };
            send(recipe(0x6cf, Some(0.4), candy_burst), burst(0x6cf));
            send(recipe(0x6d0, Some(1.), candy_flash), burst(0x6d0));
            send(recipe(0x6d1, Some(1.1), candy_smoke), burst(0x6d1));
        }
        // 14011ab10: from the snout. Its own height is taken off twice, as in the original.
        RIDING_LEMBUSWANA => {
            let swims = player.state[1] & SWIMS != 0 && !player.extra.seat.sitting;
            let [ex, ey] = if swims { [0.; 2] } else { stand.ridden(player) };
            let at = stand.from_feet([26. * dir * sx - ex, -16. * sy - ey]);
            send(recipe(0x690, Some(0.2), snort), from(0x690, at));
        }
        EGG_GRENADES => {
            let [ex, ey] = stand.edge(player);
            let chest = player.size[1] * 0.5 * sy;
            let at = stand.from_feet([(ex + 16. * dir) * sx, (ey - 8.) * sy - chest]);
            send(recipe(0x64a, Some(0.3), egg), Emit { frames: Some([28 + (count & 1), 18]), ..from(0x64a, at) });
        }
        FRUIT_BRIGADE => {
            let frames = Some([15, 24 + count.rem_euclid(5)]);
            send(recipe(0x672, Some(0.25), lob), Emit { frames, ..from(0x672, cart(player, &stand, false)) });
        }
        // Jitter is taken here, for the picture flies from where it really starts.
        TRIDENT => {
            let [ex, ey] = stand.edge(player);
            let at = stand.from_feet(stand.sized([ex, ey - 16.]));
            let at = add(at, [rand.float(-8., 8.), rand.float(-8., 8.)]);
            let far = (target[0] - at[0]).hypot(target[1] - at[1]);
            let target = if far > 16. { step(at, bearing(at, target), far - 16.) } else { target };
            send(recipe(0x68a, Some(0.25), thrust), Emit { target, ..from(0x68a, at) });
        }
        CARROT_LANCE => {
            let [ex, ey] = stand.edge(player);
            send(recipe(0x646, Some(0.25), carrot), from(0x646, stand.from_feet(stand.sized([ex, ey - 16.]))));
        }
        // Four shells, and with each of them eight bits of paper where they land.
        CONFETTI_POPPER => {
            let [ex, ey] = stand.edge(player);
            let (at, tile) = (stand.from_feet([18. * dir * sy + ex, ey - 19. * sy]), tile_centre(target));
            let four = |vars: &mut EmitterVars, _: &mut Rand| {
                (vars.particles_per_emission, vars.particles_to_emit, vars.life_time) = (1, 4, 0.3);
            };
            let eights = |vars: &mut EmitterVars, _: &mut Rand| {
                (vars.particles_per_emission, vars.particles_to_emit, vars.life_time) = (8, 4, 0.3);
            };
            let shell = Emit { target: tile, ..Emit::new(0x704, at) };
            send(Arc::new(tuned(0x704, shell_flies, four)), Emit { angle: bearing(at, target), ..shell });
            send(Arc::new(tuned(0x705, paper, eights)), Emit::new(0x705, tile));
        }
        SOARING_BEAST | SPOOKY_SCEPTER | CRAB_CLAW => {}
        _ => return false,
    }
    true
}

/// `UpdatePunch`: what goes on for as long as the punch lasts, with a number for each.
pub(super) fn lasting(player: &Player, item: u16, target: [f32; 2]) -> Vec<(u32, Arc<Recipe>, Emit)> {
    let stand = Stand::of(player);
    let from = |kind: u32, at: [f32; 2]| Emit { target, angle: stand.dir, ..Emit::new(kind, at) };
    match item {
        helicopter::PLAIN | helicopter::ROYAL => helicopter::lasting(player, item, target),
        CORNED_BEEF => {
            let at = muzzle(player, target, 24.);
            let emit = Emit { angle: bearing(at, target), ..from(0x63d, at) };
            vec![(8, Arc::new(Recipe::new(0x63d)), emit)]
        }
        // The flash comes once, with the first punch in a row. Its offset is not scaled.
        CARROT_LANCE => {
            let at = stand.from_feet(add(stand.edge(player), [0., -16.]));
            vec![(8, recipe(0x647, None, carrot_flash), Emit { scale: stand.scale[0], runs_on: true, ..from(0x647, at) })]
        }
        // `GetFireSpot`. Each punch strays; the claw takes its own offset twice.
        CRAB_CLAW => {
            let body = stand.body.on_seat(player);
            let at = if player.looks()[SHIRT] == STEALTH_DEVICE {
                stand.from_feet([0., -player.size[1] * 0.5])
            } else {
                body.hand(player.pose.angles[1], 16., 4.)
            };
            let mut rand = Rand::seeded(player.clothing_punches.count() as u32);
            let off = stand.sized([rand.float(-3., 3.), rand.float(-3., 3.)]);
            let emit = Emit { target: add(target, off), ..from(0x700, add(add(at, off), off)) };
            vec![(8, Arc::new(claws()), emit)]
        }
        FRUIT_BRIGADE => {
            vec![(8, paced(0x676, Pace::Every(0.2), cannon_flash), from(0x676, cart(player, &stand, true)))]
        }
        SOARING_BEAST => {
            let at = beast(player, &stand);
            vec![
                (8, paced(0x6cd, Pace::Every(0.05), beast_bolt), from(0x6cd, at)),
                (9, paced(0x6cd, Pace::Every(0.2), beast_flash), from(0x6cd, at)),
            ]
        }
        // The lines fly from the target to the scepter.
        SPOOKY_SCEPTER => {
            let sits = player.extra.seat.sitting;
            let (hand, [sx, sy]) = (long_hand(player, &stand), stand.scale);
            let to = [hand[0], hand[1] - if sits { 24. } else { 16. } * sx];
            let frames = Some([18 + (player.pose.clock / 100 % 2) as i32, 5]);
            let line = |kind: u32| Emit { target: to, frames, ..Emit::new(kind, target) };
            let mut all = vec![
                (8, recipe(0x6db, None, speed_line), line(0x6db)),
                (9, recipe(0x6de, None, line_sparkle), line(0x6de)),
            ];
            if hidden(player).is_none() {
                let at = if sits { hand } else { stand.from_feet([0., (stand.body.lift - 32.) * sy]) };
                all.push((10, paced(0x6dd, Pace::Every(0.25), scepter_flash), from(0x6dd, at)));
            }
            all
        }
        _ => Vec::new(),
    }
}

/// `CarrotLanceRenderObject::ProjectileParticleCallback`.
fn carrot(p: &mut ParticleSettings, shot: Shot, rand: &mut Rand) {
    let off = [rand.float(-8., 8.), rand.float(-8., 8.)];
    p.world_pos = add(p.world_pos, off);
    fly(p, add(shot.target, off), 0.25);
    (p.rotate_with_velocity, p.blending_mode) = (true, PREMULTIPLIED);
    shows(p, 0., 0.1, 1.);
    curve(p, Field::Scale, &[(0., 1.), (1., 1.5)]);
    picture(p, P10, &[[24, 20]]);
}
fn carrot_flash(p: &mut ParticleSettings, shot: Shot, _: &mut Rand) {
    (p.life_time, p.blending_mode) = (0.5, PREMULTIPLIED);
    large(p, L9, [14, 13]);
    curve(p, Field::Alpha, &[(0., 1.), (1., 0.)]);
    curve(p, Field::Scale, &[(0., 0.75 * shot.scale), (0.75, 1.5 * shot.scale), (1., 1.5 * shot.scale)]);
}
/// `ConfettiPopperRenderObject::PunchParticleCallback`.
fn shell_flies(p: &mut ParticleSettings, shot: Shot, rand: &mut Rand) {
    let left = shot.target[0] < p.world_pos[0];
    fly(p, add(shot.target, [0., rand.float(-20., 20.)]), 0.3);
    (p.rotate_with_velocity, p.flip_x) = (true, left);
    (p.initial_scale, p.final_scale, p.interpolate_scale) = ([0.25; 2], [0.75; 2], true);
    curve(p, Field::Alpha, &[(0., 1.), (0.75, 1.), (1., 0.)]);
    picture(p, P11, &[[rand.int(6, 9), 14]]);
}
fn paper(p: &mut ParticleSettings, _: Shot, rand: &mut Rand) {
    super::item_hits::shard(p, rand, 0.5, 1.);
    picture(p, P11, &[[rand.int(6, 9), 17]]);
}
/// `GoldenCrabClawSponsored::PunchParticleCallback`: claws in six colours, each with its trail.
fn claws() -> Recipe {
    let trail = tuned(0x701, claw_trail, |vars, _| {
        (vars.life_time, vars.emission_interval, vars.inf_particles) = (0.6, 0.035, true);
        (vars.particles_per_emission, vars.particles_to_emit) = (1, 10);
        vars.check_particle_num_to_emit = true;
    });
    let claw = tuned(0x700, claw, |vars, rand| {
        (vars.emission_interval, vars.inf_particles) = (0.2, true);
        (vars.particles_per_emission, vars.particles_to_emit) = (1, 4);
        vars.check_particle_num_to_emit = true;
        vars.variant_id = rand.int(0, 6);
    });
    Recipe { secondary: Some(Arc::new(trail)), ..claw }
}
fn claw(p: &mut ParticleSettings, shot: Shot, _: &mut Rand) {
    fly(p, shot.target, 0.6);
    curve(p, Field::Alpha, &[(0.55, 1.), (1., 0.)]);
    picture(p, P11, &[[shot.variant, 14]]);
}
fn claw_trail(p: &mut ParticleSettings, shot: Shot, _: &mut Rand) {
    (p.life_time, p.initial_angle) = (0.3, bearing(p.world_pos, shot.target));
    curve(p, Field::Alpha, &[(0., 1.), (1., 0.)]);
    picture(p, P11, &[[shot.variant, 15]]);
}

fn candy(p: &mut ParticleSettings, shot: Shot, _: &mut Rand) {
    fly(p, shot.target, 0.25);
    p.rotate_with_velocity = true;
    picture(p, P11, &[shot.frames]);
}
fn candy_burst(p: &mut ParticleSettings, shot: Shot, _: &mut Rand) {
    (p.life_time, p.anim_frame_interval) = (0.4, 0.1);
    let row = shot.variant + 8;
    picture(p, P11, &[[8, row], [9, row], [10, row], [11, row]]);
    curve(p, Field::Alpha, &[(0., 1.), (0.75, 1.), (1., 0.)]);
}
fn candy_flash(p: &mut ParticleSettings, shot: Shot, _: &mut Rand) {
    (p.life_time, p.blending_mode) = (1., ADDITIVE);
    large(p, L11, [shot.variant + 5, 14]);
    (p.initial_scale, p.final_scale, p.interpolate_scale) = ([0.6; 2], [1.2; 2], true);
    curve(p, Field::Alpha, &[(0., 1.), (0.5, 1.), (1., 0.)]);
}
fn candy_smoke(p: &mut ParticleSettings, shot: Shot, _: &mut Rand) {
    (p.life_time, p.anim_frame_interval) = (1.1, 0.1);
    let cells: Vec<_> = (12..=22).map(|x| [x, shot.variant + 8]).collect();
    picture(p, P11, &cells);
    p.render_alignment = DOWN_CENTER;
    curve(p, Field::Alpha, &[(0., 1.), (0.75, 1.), (1., 0.)]);
}
/// `RidingLembuswanaRenderObject::EmitProjectile`.
fn snort(p: &mut ParticleSettings, shot: Shot, _: &mut Rand) {
    fly(p, shot.target, 0.2);
    (p.rotate_with_velocity, p.flip_y) = (true, !shot.left);
    large(p, L10, [0, 11]);
}
/// `WhollyEggGrenadesRenderObject::UpdateProjectileParticle`: thrown 45 degrees too high, it turns
/// until it flies straight at the target.
fn egg(p: &mut ParticleSettings, shot: Shot, rand: &mut Rand) {
    let dir = if shot.left { -1. } else { 1. };
    let (from, to) = (p.world_pos, shot.target);
    let way = [to[0] - from[0], to[1] - from[1]];
    let far = way[0].hypot(way[1]);
    let unit = |[x, y]: [f32; 2]| {
        let long = x.hypot(y);
        if long > 0. { [x / long, y / long] } else { [0.; 2] }
    };
    let speed = (far / 3. + far) / 0.4;
    let (sin, cos) = (-dir * 45_f32).to_radians().sin_cos();
    let [x, y] = unit(way);
    let high = [x * cos - y * sin, x * sin + y * cos];
    let half = speed * 0.5 + 0.5;
    let after = unit([0, 1].map(|i| 2. * way[i] + to[i] - (high[i] * half + from[i])));
    (p.life_time, p.target_pos) = (0.4, to);
    (p.initial_angle, p.initial_rotation_rate) = (rand.float(0., 360.), dir * 800.);
    let key = |v: [f32; 2]| [v[0] * speed, v[1] * speed, 0., 0.];
    p.curves.push(Curve { field: Field::Velocity, keys: vec![(0., key(high)), (1., key(after))] });
    picture(p, P10, &[shot.frames]);
}
/// `FruitBrigadeRenderObject::UpdatePunchParticle`: fruit thrown in an arc.
fn lob(p: &mut ParticleSettings, shot: Shot, _: &mut Rand) {
    fly(p, shot.target, 0.5);
    p.initial_velocity[1] -= 600.;
    (p.gravity_vector, p.use_gravity, p.initial_scale) = ([0., 2400.], true, [0.75; 2]);
    p.initial_rotation_rate = if shot.left { -720. } else { 720. };
    curve(p, Field::Alpha, &[(0., 1.), (0.8, 1.), (1., 0.)]);
    picture(p, P10, &[shot.frames]);
}
fn cannon_flash(p: &mut ParticleSettings, _: Shot, rand: &mut Rand) {
    (p.life_time, p.vel_relative_to_emitter, p.blending_mode) = (0.2, true, PREMULTIPLIED);
    p.initial_angle = rand.float(0., 360.);
    curve(p, Field::Alpha, &[(0., 1.), (1., 0.5)]);
    picture(p, P10, &[[15, 29]]);
}
/// `LembuswanaTridentRenderObject`: the end of the trident.
fn thrust(p: &mut ParticleSettings, shot: Shot, _: &mut Rand) {
    fly(p, shot.target, 0.25);
    (p.rotate_with_velocity, p.blending_mode) = (true, PREMULTIPLIED);
    shows(p, 0., 0.1, 1.);
    large(p, L10, [14, 10]);
}
fn beast_bolt(p: &mut ParticleSettings, shot: Shot, rand: &mut Rand) {
    fly(p, shot.target, 0.35);
    (p.rotate_with_velocity, p.initial_scale, p.blending_mode) = (true, [0.5; 2], PREMULTIPLIED);
    picture(p, P11, &[[rand.int(18, 22), 3]]);
}
fn beast_flash(p: &mut ParticleSettings, shot: Shot, rand: &mut Rand) {
    (p.life_time, p.vel_relative_to_emitter, p.initial_angle) = (0.5, true, rand.float(0., 360.));
    large(p, L11, [8, 11]);
    curve(p, Field::Alpha, &[(0., 1.), (0.5, 1.), (1., 0.)]);
    curve(p, Field::Scale, &[(0., shot.scale * 0.25), (1., shot.scale * 0.75)]);
}
fn scepter_flash(p: &mut ParticleSettings, _: Shot, rand: &mut Rand) {
    (p.life_time, p.vel_relative_to_emitter, p.initial_angle) = (0.5, true, rand.float(0., 360.));
    large(p, L11, [8, 12]);
    (p.initial_scale, p.final_scale, p.interpolate_scale) = ([0.25; 2], [1.25; 2], true);
    curve(p, Field::Alpha, &[(0.3, 1.), (1., 0.)]);
}
fn speed_line(p: &mut ParticleSettings, shot: Shot, _: &mut Rand) {
    fly(p, shot.target, 0.4);
    p.rotate_with_velocity = true;
    shows(p, 0., 0.04, 0.36);
    (p.initial_scale, p.final_scale, p.interpolate_scale) = ([1., 0.5], [1.2, 0.5], true);
    picture(p, P11, &[shot.frames]);
}
fn line_sparkle(p: &mut ParticleSettings, shot: Shot, rand: &mut Rand) {
    fly(p, shot.target, 0.4);
    shows(p, 0.1, 0.08, 0.36);
    jitter(p, rand, [8.; 2]);
    p.initial_scale = [0.5; 2];
    picture(p, P11, &[[20 + rand.int(0, 3), 5]]);
}
/// `ActivePingpongInterpolateAlpha`: clear from `low` until the time `full`, and back after `until`.
fn shows(p: &mut ParticleSettings, low: f32, full: f32, until: f32) {
    (p.initial_alpha, p.final_alpha, p.interpolate_alpha) = (low, 1., true);
    (p.pingpong_alpha, p.pingpong_alpha_start, p.pingpong_alpha_end) = (true, full, until);
}

#[cfg(test)]
#[path = "drawn_shots_tests.rs"]
mod tests;
