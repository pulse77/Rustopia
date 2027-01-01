// SPDX-License-Identifier: MIT
//! Emitters of wings, mounts, auras and crowns that keep a clock of their own or send something out
//! anew on every frame, and the star of the Christmas Tree Sword.
//!
//! Read in the named 5.43 `Update` and `AddClothingParticles` of each class. Found again in 5.63:
//! the waits of the Golden Heart Aura (1401f5a60), the spray of the Jet Ski Chariot (1401e3d60) and
//! the numbers of the sword's star (1402f6a00). Nothing was compared with the running game.
use crate::{
    avatar::Player,
    avatar_animation::AnimationState,
    clothing::{
        effects::{Figure, Sprite},
        emitter_callbacks::{alpha, one, pair},
        late_emitters::{Held, Seen, slot},
        look_changes::particles_hidden,
        transformations,
    },
    emotes::Rand,
    particle_v2::{Emit, Field, ParticleSettings, Recipe},
};

const SHIRT: usize = 1;
const SHOES: usize = 3;
const FACE: usize = 4;
const HAND: usize = 5;
const BACK: usize = 6;
const STEALTH_DEVICE: u16 = 10048;

const BLING_WINGS: u16 = 10168;
const FRIED_WINGS: u16 = 10178;
const HEART_AURA: u16 = 10644;
const BUTLER: u16 = 10128;
const GORILLA: u16 = 10066;
const ZOMBIE_HORSE: u16 = 10236;
const RV: u16 = 10248;
const JET_SKI: u16 = 10390;
const ZAMGROWNI: u16 = 10504;
const PIRATE_SHIP: u16 = 10618;
const JEEPNEY: u16 = 10720;
const TORNADO: u16 = 13942;
pub(super) const TREE_SWORD: u16 = 10402;
const SEASONS: u16 = super::custom::SEASONS_CROWN;

const P11: &str = "game/particles11.rttex";
/// `eAlignment`.
const DOWN_LEFT: i32 = 4;
const DOWN_RIGHT: i32 = 7;
const DOWN_CENTER: i32 = 2;
const SWIMS: u32 = 1 << 10;

/// What the items remember between updates.
#[derive(Clone, Debug, Default)]
pub struct State {
    worn: [u16; 9],
    /// Milliseconds.
    clock: f64,
    /// When each heart and the sparkles of the Golden Heart Aura are due.
    hearts: [f64; 4],
    /// Milliseconds of standing idle, and when the wings last smoked and dripped.
    idle: f64,
    smoke: f64,
    drip: f64,
    /// Milliseconds a mount has stood still.
    parked: f64,
    /// Seconds of the gorilla's present blow.
    blow: f32,
    /// The ship has puffed for its present transformation.
    puffed: bool,
    grounded: bool,
    /// How far the star of the Christmas Tree Sword has come.
    star: f32,
    /// The colour of the trousers, which the Tornado Aura takes.
    pub trousers: [f32; 3],
    rand: Rand,
}

/// Runs with the emitters of `late_emitters`; neither sees ghosts or invisible players.
pub(super) fn update(player: &mut Player, seen: &Seen, dt: f32, held: &mut Held) -> Vec<Emit> {
    let mut state = std::mem::take(&mut player.clothing_punches.rides);
    if state.worn != player.looks() {
        state = State { worn: player.looks(), rand: state.rand, trousers: state.trousers, grounded: player.grounded, ..State::default() };
    }
    state.clock += f64::from(dt) * 1000.;
    let mut sent = Vec::new();
    wings(player, seen, &mut state, dt, held, &mut sent);
    rides(player, seen, &mut state, dt, held, &mut sent);
    if player.looks()[0] == SEASONS && player.looks()[SHIRT] != STEALTH_DEVICE {
        seasons(player, seen, held);
    }
    if player.looks()[HAND] == TREE_SWORD {
        sent.extend(star(player, seen, &mut state, dt));
    }
    state.grounded = player.grounded;
    player.clothing_punches.rides = state;
    sent
}

fn still(player: &Player) -> bool {
    player.velocity == [0.; 2]
}

fn wings(player: &mut Player, seen: &Seen, state: &mut State, dt: f32, held: &mut Held, sent: &mut Vec<Emit>) {
    let ([sx, sy], dir, feet) = (seen.scale, seen.body.dir, seen.body.at(0., 0.));
    let ms = f64::from(dt) * 1000.;
    match player.looks()[BACK] {
        // A shimmer under the wings of someone who moves.
        BLING_WINGS if !still(player) && !player.dead => {
            let angle = if player.facing_left { 180. } else { 0. };
            let at = [feet[0], feet[1] + seen.body.lift];
            held.push((slot(BLING_WINGS, 0), Emit { angle, ..Emit::new(0x1ee, at) }, None));
        }
        FRIED_WINGS if !seen.away && player.looks()[SHIRT] != STEALTH_DEVICE => {
            let idle = still(player) && player.pose.state == AnimationState::Idle && !seen.punching;
            state.idle = if idle { state.idle + ms } else { 0. };
            let spot = |x: f32, y: f32| [seen.base[0] + x * dir * sx, seen.base[1] + y * sy];
            let lift = if player.extra.seat.sitting { 0. } else { seen.body.lift };
            // The fat smokes when it has been left alone for two seconds.
            if state.idle > 2000. && state.clock - state.smoke > 666. {
                state.smoke = state.clock;
                let side = if state.rand.float(0., 1.) < 0.5 { -1. } else { 1. };
                let x = (state.rand.int(18, 30) as f32 - 39.) * side;
                let at = spot(x, lift - 18. + state.rand.int(-4, 4) as f32);
                timed(player, Emit { target: [at[0], at[1] - 32. * sy], scale: sx, ..Emit::new(0x1fc, at) }, 2.);
            }
            // It drips at any other time.
            if !idle && state.clock - state.drip > 50. {
                state.drip = state.clock;
                for (from, side) in [(-39., 1.), (39., -1.)] {
                    let x = from + state.rand.int(0, 30) as f32 * side;
                    let at = spot(x, lift - 18. + state.rand.int(-4, 4) as f32);
                    timed(player, Emit { target: [at[0], at[1] + 40. * sy], scale: sx, ..Emit::new(0x1fd, at) }, 0.5);
                }
            }
        }
        HEART_AURA => {
            let (mut base, mut aside) = (feet, 0.);
            if player.extra.seat.sitting {
                (base, aside) = (seen.base, -8. * sx);
            } else if crate::furniture::sleeping_on_bed(player) {
                base = [seen.base[0] - if player.facing_left { 0. } else { 8. }, seen.base[1]];
            }
            let target = [base[0] + aside, base[1] - 24. * sy];
            for (due, (kind, wait, early)) in
                state.hearts.iter_mut().zip([(0x27b, 500, 300), (0x27b, 700, 300), (0x27b, 900, 300), (0x27a, 200, 150)])
            {
                if *due < state.clock {
                    sent.push(Emit { target, ..Emit::new(kind, feet) });
                    *due = state.clock + f64::from(wait + state.rand.int(-early, 0));
                }
            }
        }
        _ => {}
    }
}

/// The smoke and the fat leave the time they take to whoever sends them.
fn timed(player: &mut Player, emit: Emit, life: f32) {
    let mut recipe = Recipe::new(emit.kind);
    recipe.emitter = Box::new(move |vars, _| vars.life_time = life);
    player.v2.emit_recipe(&std::sync::Arc::new(recipe), emit);
}

fn rides(player: &mut Player, seen: &Seen, state: &mut State, dt: f32, held: &mut Held, sent: &mut Vec<Emit>) {
    let ([sx, sy], dir, feet) = (seen.scale, seen.body.dir, seen.body.at(0., 0.));
    let (sits, covered) = (player.extra.seat.sitting, player.looks()[SHIRT] == STEALTH_DEVICE);
    let in_bed = crate::furniture::sleeping_on_bed(player);
    // `AddClothingParticles` runs on every frame, and so does what it sends out.
    if player.looks()[FACE] == BUTLER {
        let pet = &player.pet;
        let led = pet.led_speed();
        if led != [0.; 2] && led[1].abs() < 0.1 {
            let passed = pet.vel == [0.; 2] && player.position[0] > pet.pos[0];
            let side = if pet.left && !passed { 8. } else { -8. };
            let angle = if pet.left { 180. } else { 0. };
            sent.push(Emit { angle, ..Emit::new(0x1ed, [pet.pos[0] + side, pet.pos[1]]) });
        }
    }
    let item = player.looks()[SHOES];
    match item {
        // The exhaust: all the time while it moves, and for 0.3 seconds after every three at rest.
        RV | JEEPNEY | ZAMGROWNI => {
            if player.dead || sits || in_bed {
                state.parked = 0.;
                return;
            }
            let moves = !still(player);
            state.parked = if moves { 0. } else { state.parked + f64::from(dt) * 1000. };
            if state.parked > 3300. {
                state.parked = 0.;
            } else if moves || state.parked >= 3000. {
                let offset = if item == JEEPNEY { [-4. * dir, 0.] } else { [0.; 2] };
                sent.push(Emit { angle: -dir, offset, ..Emit::new(0x218, super::emitters::slot_place(player)) });
            }
        }
        JET_SKI if (player.grounded || player.surfing()) && player.velocity[0] != 0. && !covered => {
            let emit = Emit { angle: 90. - 10. * dir, scale: sx, ..Emit::new(0x230, super::emitters::slot_place(player)) };
            held.push((slot(JET_SKI, 0), emit, None));
        }
        ZOMBIE_HORSE
            if !sits && !covered && !seen.away && player.state[1] & SWIMS == 0 && !particles_hidden(player, false) =>
        {
            // The breath's own place, 16 below the feet, is overwritten like that of every slot.
            let breath = Emit { offset: [9., 13.], scale: sx, ..Emit::new(500, super::emitters::slot_place(player)) };
            held.push((slot(ZOMBIE_HORSE, 0), breath, None));
            held.push((slot(ZOMBIE_HORSE, 1), Emit::new(0x20e, [feet[0], feet[1] + 14.]), None));
        }
        // It throws a barrel every 0.4 seconds, unless something else does the punching.
        GORILLA => {
            let thrown = crate::weapon_punch::full_type(player) == 126;
            let Some(target) = seen.target.filter(|_| thrown && !covered && !seen.away) else { return };
            if state.blow < 0.4 {
                state.blow += dt * super::draws(player) as f32;
                return;
            }
            state.blow = 0.;
            let at = [seen.base[0] + 12. * dir * sx, seen.base[1]];
            sent.push(Emit { target, frames: Some([20, 27]), ..Emit::new(0x1d3, at) });
            sent.push(Emit { frames: Some([11, 4]), ..Emit::new(0x1d4, target) });
        }
        PIRATE_SHIP if !sits && !in_bed && !covered => {
            let sails = transformations::pirate_ship(player);
            if sails && !state.puffed {
                sent.push(Emit { target: [feet[0], feet[1] - 16.], ..Emit::new(0x24d, feet) });
            }
            state.puffed = sails;
        }
        TORNADO if !particles_hidden(player, false) => {
            let tint = state.trousers;
            if (!player.grounded || player.velocity[0] != 0.) && !player.dead {
                let mut recipe = Recipe::new(0x6c1);
                recipe.emitter = Box::new(|vars, _| {
                    (vars.inf_life_time, vars.inf_particles, vars.emission_interval) = (true, true, 0.15);
                });
                recipe.particle = Box::new(move |p, _, _| {
                    (p.life_time, p.initial_rgb) = (1., tint);
                    alpha(p, &[(0., 1.), (1., 0.)]);
                    one(p, P11, 32., [24, 2]);
                    p.anim_frames = (24..28).map(|x| [x, 2]).collect();
                    (p.anim_frame_interval, p.anim_loop) = (0.1, true);
                });
                let at = [feet[0] - 15. * dir * sx, feet[1] - 20. * sy];
                held.push((slot(TORNADO, 0), Emit { angle: -dir, offset: [0.5 * dir, 0.], ..Emit::new(0x6c1, at) }, Some(recipe)));
            }
            if state.grounded && !player.grounded && player.velocity[1] < 0. {
                player.v2.emit_recipe(&gust(0x6c2, 2, tint, wind), Emit::new(0x6c2, [feet[0], feet[1] + 12. * sy]));
                player.v2.emit_recipe(&gust(0x6c3, 1, tint, spiral), Emit::new(0x6c3, feet));
            }
        }
        _ => {}
    }
}

fn gust(kind: u32, number: i32, tint: [f32; 3], paint: fn(&mut ParticleSettings, i32)) -> std::sync::Arc<Recipe> {
    let mut recipe = Recipe::new(kind);
    recipe.emitter = Box::new(move |vars, _| {
        (vars.check_particle_num_to_emit, vars.particles_to_emit) = (true, 1);
        (vars.life_time, vars.particles_per_emission) = (0.5, number);
    });
    recipe.particle = Box::new(move |p, birth, _| {
        (p.life_time, p.initial_rgb) = (0.75, tint);
        alpha(p, &[(0., 1.), (1., 0.)]);
        paint(p, birth.index);
    });
    std::sync::Arc::new(recipe)
}
fn wind(p: &mut ParticleSettings, index: i32) {
    pair(p, Field::Scale, &[(0., [0.75; 2]), (1., [1.5; 2])]);
    p.render_alignment = if index & 1 == 0 { DOWN_LEFT } else { DOWN_RIGHT };
    p.flip_x = index & 1 == 0;
    one(p, P11, 32., [29, 2]);
}
fn spiral(p: &mut ParticleSettings, _: i32) {
    pair(p, Field::Scale, &[(0., [1.; 2]), (1., [1., 2.5])]);
    p.render_alignment = DOWN_CENTER;
    one(p, P11, 32., [28, 2]);
}

/// `CernunnosMaskRenderObject::ToggleParticles`: leaves that circle the wearer and trail behind in
/// one season's colours, and wisps and rising light in those of another.
fn seasons(player: &Player, seen: &Seen, held: &mut Held) {
    const TINTS: [[f32; 3]; 4] = [
        [1., 0.4627451, 0.6745098],
        [0.11764706, 0.43529412, 0.3137255],
        [0.9254902, 0.49411765, 0.078431375],
        [0.38431373, 0.4627451, 0.6431373],
    ];
    let season = |n: u32| (n as usize).wrapping_sub(1);
    let (aura, leaves) = (season(player.custom.seasons.aura), season(player.custom.seasons.particle));
    let [sx, sy] = seen.scale;
    let at = if player.extra.seat.sitting {
        [seen.base[0] - 6. * sx * sy, seen.base[1] - 5. * sy]
    } else {
        let [x, y] = seen.body.at(0., 0.);
        [x, y - 2. * sy + seen.body.lift]
    };
    let mut hold = |n: u32, emit: Emit, recipe: Option<Recipe>| held.push((slot(SEASONS, n), emit, recipe));
    if let Some(&kind) = [0x2b2, 0x28c, 0x2b3, 0x2b1].get(leaves) {
        let (mut circle, fast) = (Recipe::new(kind), seen.punching);
        circle.emitter = Box::new(move |vars, _| {
            (vars.speed_up_particles, vars.speed_up_particles_value) = (fast, if fast { 2. } else { 1. });
        });
        hold(leaves as u32, Emit::new(kind, at), Some(circle));
    }
    if let Some(&kind) = [0x2b5, 0x291, 0x2b6, 0x2b4].get(leaves) {
        let walks = player.velocity[0] != 0. && player.grounded && !seen.punching;
        hold(4 + leaves as u32, Emit { paused: !walks, ..Emit::new(kind, at) }, None);
    }
    let Some(&tint) = TINTS.get(aura) else { return };
    for (n, kind, waits) in [(8, 0x28f, [1.5, 0.5]), (9, 0x290, [0.5, 0.2])] {
        let (mut recipe, wait) = (Recipe::new(kind), waits[usize::from(seen.punching)]);
        recipe.emitter = Box::new(move |vars, _| vars.emission_interval = wait);
        let angle = f32::from(u8::from(seen.punching));
        hold(n, Emit { tint, angle, ..Emit::new(kind, at) }, Some(recipe));
    }
    let paused = !seen.punching;
    hold(10, Emit { tint, paused, ..Emit::new(0x28d, at) }, None);
    hold(11, Emit { tint, paused, ..Emit::new(0x28e, at) }, None);
}

/// `ChristmasTreeSwordRenderObject::Update`: the star brightens for two seconds of punching, lets
/// go of a light and then rests for as long.
fn star(player: &Player, seen: &Seen, state: &mut State, dt: f32) -> Option<Emit> {
    if !seen.punching {
        state.star = 0.;
        return None;
    }
    state.star += dt / 2. * super::draws(player) as f32;
    if state.star <= 0. || brightness(state.star) < 213.75 {
        return None;
    }
    state.star = -1.;
    let ([sx, sy], dir, arm) = (seen.scale, seen.body.dir, player.pose.angles[1]);
    let [x, y] = seen.body.hand(arm, 0., 8.);
    let left = i32::from(player.facing_left);
    let at = [x + 24. * dir * sx, y - 2. * sy - 1.];
    Some(Emit { angle: arm * dir, frames: Some([left, left]), scale: sx, ..Emit::new(0x233, at) })
}
fn brightness(star: f32) -> f32 {
    (100. + 125. * star).min(225.)
}
/// The star of the sword and the light around it, drawn over the lamps.
pub(super) fn light(player: &Player, sprites: &mut Vec<Sprite<'static>>, fig: Figure) {
    let star = player.clothing_punches.rides.star;
    if player.looks()[HAND] != TREE_SWORD || player.pose.interaction.as_ref().is_none_or(|a| a.build) || star < 0. {
        return;
    }
    let Some(&lamp) = sprites.last().filter(|_| !fig.shadow) else { return };
    let mut tint = fig.tint;
    tint[3] = brightness(star) as u8;
    let aside = if player.facing_left { -24. } else { 24. };
    sprites.push(Sprite { cell: [7, 12], scale: [1. + star * 0.1; 2], pivot: [0.; 2], tint, additive: false, ..lamp });
    let mut glow = Sprite::new("game/particles6.rttex", [14, 5], [lamp.anchor[0] + aside, lamp.anchor[1] - 1.], 1, tint);
    (glow.scale, glow.pivot, glow.angle, glow.flipped) = ([0.5; 2], [-aside, 2.], lamp.angle, lamp.flipped);
    sprites.push(glow);
}

#[cfg(test)]
#[path = "rides_tests.rs"]
mod tests;
