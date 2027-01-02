// SPDX-License-Identifier: MIT
//! The running system. 5.63 routines: ParticleSystem::Update `1409d37c0`, AddEmitter `1409d1650`,
//! ParticleEmitter::Update `1409cda40`, EmitParticle `140862070`, ParticleV2::Update `1409d6840`
//! and RenderV2 `1409d5c00`.
use super::settings::{Birth, EmitterVars, Field, Motion, Parent, ParticleSettings, Recipe, ADDITIVE, NORMAL};
use super::table::{self, Inputs, Made};
use crate::clothing::emitters::UNDER;
use super::{Emit, Key, Layer, Order, Outbox};
use crate::{
    assets::TextureData,
    avatar::Camera,
    emotes::Rand,
    items::{ItemDatabase, ItemInfo},
    render::{Canvas, Rect},
};
use std::{borrow::Borrow, collections::HashMap, sync::Arc};

/// The ice under the Boots of Deepest Winter.
const ON_WATER: u32 = 0x5d1;
/// ParticleSystem's pools.
pub const MAX_EMITTERS: usize = 128;
pub const MAX_PARTICLES: usize = 512;
/// The sheet of kinds that name none.
const SHEET: &str = "game/particles.rttex";

#[derive(Clone, Debug)]
struct Emitter {
    id: u64,
    /// Its place in the pool.
    slot: usize,
    kind: u32,
    recipe: Option<Arc<Recipe>>,
    vars: EmitterVars,
    /// What the kind's Init left, before the caller's values.
    first: EmitterVars,
    /// `m_emissionCount`.
    count: i32,
    alive: i32,
    sound: bool,
    behind: bool,
    /// The effect it belongs to, and whether it is the held emitter itself.
    owner: Option<Key>,
    keyed: bool,
    /// `Emit::waits`.
    waits: bool,
    held: bool,
    parent: Option<Parent>,
    /// Where the avatar stood that it rides with, and how far that has gone since.
    home: Option<[f32; 2]>,
    shift: [f32; 2],
}

/// A class draws its ordered particles itself, by kind and emitter (`RenderInSpecificOrder`), so
/// what is left of an effect vanishes when that is switched off and its handle forgets the
/// emitter. These are drawn by kind alone and burn on.
const LINGERS: &[u32] = &[
    0x8c, 0x8d, 0x3be, 0x3c0, 0x3d3, 0x3d7, 0x3d8, 0x3dd, 0x472, 0x51d, 0x51e, 0x521, 0x522, 0x52d, 0x52e, 0x52f, 0x536,
    0x54b, 0x591, 0x592, 0x593, 0x5a0, 0x5a1, 0x5a9, 0x5cb, 0x5d1, 0x6bb,
];
/// And these by the number of the emitter (`RenderInSpecificOrderGeneration`), which stays until
/// the effect begins anew.
const RENEWED: &[u32] = &[0x562, 0x5be, 0x697, 0x6bf, 0x6cd, 0x6df, 0x6fc];

#[derive(Clone, Debug)]
struct Particle {
    kind: u32,
    /// `pParentEmitter`, and its place in the pool.
    emitter: Option<u64>,
    emitter_slot: usize,
    owner: Option<Key>,
    recipe: Option<Arc<Recipe>>,
    net_id: i32,
    variant: i32,
    behind: bool,
    /// Left behind by an effect that is off, see `LINGERS`.
    unseen: bool,
    s: ParticleSettings,
    life: f32,
    angle: f32,
    velocity: [f32; 2],
    scale: [f32; 2],
    alpha: f32,
    rgb: [f32; 3],
    /// `pSecondaryEmitter`, and whether it ends with the particle, as a recipe's does.
    follower: Option<u64>,
    follower_ends: bool,
    /// Where the emitter sent it out, before its kind moved it.
    from: [f32; 2],
}

/// An emitter waiting for the pool to be free.
#[derive(Clone, Debug)]
struct Start {
    id: u64,
    kind: u32,
    recipe: Option<Arc<Recipe>>,
    emit: Emit,
    fields: Vec<(&'static str, f32)>,
    owner: Option<Key>,
    keyed: bool,
    parent: Option<Parent>,
}

/// A living particle as tests see it.
#[cfg(test)]
#[derive(Clone, Copy, Debug)]
pub struct Shown<'a> {
    pub kind: u32,
    pub at: [f32; 2],
    pub scale: [f32; 2],
    pub alpha: f32,
    pub angle: f32,
    pub layer: Layer,
    pub settings: &'a ParticleSettings,
}

/// What a particle reads of its emitter.
#[derive(Clone, Copy, Debug)]
struct Above {
    pos: [f32; 2],
    offset: [f32; 2],
    angle: f32,
    scale: [f32; 2],
    target: [f32; 2],
    speed_up: Option<f32>,
}
impl Above {
    fn of(v: &EmitterVars, shift: [f32; 2]) -> Self {
        Self {
            pos: [v.pos[0] + shift[0], v.pos[1] + shift[1]],
            offset: v.offset,
            angle: v.angle,
            scale: v.scale_modifier,
            target: v.particle_target,
            speed_up: v.speed_up_particles.then_some(v.speed_up_particles_value),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct System {
    /// Sounds started since the session last took them, with their world position.
    pub sounds: Vec<(&'static str, [f32; 2])>,
    /// Particles for the older system since the session last took them: kind, place, angle, value.
    pub older: Vec<(i32, [f32; 2], f32, f32)>,
    /// The catalogue, for the kinds that draw an item.
    pub items: Option<Arc<ItemDatabase>>,
    emitters: Vec<Option<Emitter>>,
    particles: Vec<Option<Particle>>,
    queue: Vec<Start>,
    rand: Rand,
    /// Milliseconds.
    clock: f64,
    last_id: u64,
}

fn finite(values: &[f32]) -> bool {
    values.iter().all(|v| v.is_finite())
}
/// Degrees of a direction, counted clockwise on the screen from the right.
fn bearing([x, y]: [f32; 2]) -> f32 {
    y.atan2(x).to_degrees()
}
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
fn lerp2(a: [f32; 2], b: [f32; 2], t: f32) -> [f32; 2] {
    [lerp(a[0], b[0], t), lerp(a[1], b[1], t)]
}

impl Emitter {
    /// One value of the table, or of an emitter that a particle adds.
    fn set(&mut self, name: &str, value: f32) {
        let v = &mut self.vars;
        let (whole, on) = (value as i32, value != 0.);
        match name {
            "pos.x" => v.pos[0] = value,
            "pos.y" => v.pos[1] = value,
            "off.x" => v.offset[0] = value,
            "off.y" => v.offset[1] = value,
            "angle" => v.angle = value,
            "num" => v.particles_to_emit = whole,
            "max" => v.max_alive = whole,
            "inf" => v.inf_particles = on,
            "life" => v.life_time = value,
            "inflife" => v.inf_life_time = on,
            "timer" => v.timer = value,
            "every" => v.emission_interval = value,
            "min" => v.interval_min = value,
            "maxi" => v.interval_max = value,
            "rnd" => v.randomize_interval = on,
            "tint.r" => v.rgb_tint[0] = value,
            "tint.g" => v.rgb_tint[1] = value,
            "tint.b" => v.rgb_tint[2] = value,
            "per" => v.particles_per_emission = whole,
            "target.x" => v.particle_target[0] = value,
            "target.y" => v.particle_target[1] = value,
            "scale.x" => v.scale_modifier[0] = value,
            "scale.y" => v.scale_modifier[1] = value,
            "variant" => v.variant_id = whole,
            "check" => v.check_particle_num_to_emit = on,
            "delay" => v.delay_timer = value,
            "frame.x" => v.particles_frames[0] = whole,
            "frame.y" => v.particles_frames[1] = whole,
            "net" => v.net_id = whole,
            "count" => self.count = whole,
            _ => debug_assert!(false, "unknown emitter value {name}"),
        }
    }

    /// The caller's values over the kind's own.
    fn overlay(vars: &mut EmitterVars, emit: &Emit) {
        vars.pos = emit.at;
        vars.offset = [vars.offset[0] + emit.offset[0], vars.offset[1] + emit.offset[1]];
        vars.angle = emit.angle;
        vars.particle_target = emit.target;
        if emit.scale != 1. {
            vars.scale_modifier = [emit.scale; 2];
        }
        if emit.variant != 0 {
            vars.variant_id = emit.variant;
        }
        if emit.tint != [1.; 3] {
            vars.rgb_tint = emit.tint;
        }
        if emit.delay != 0. {
            vars.delay_timer = emit.delay;
        }
        if let Some(frames) = emit.frames {
            vars.particles_frames = frames;
        }
        vars.net_id = emit.net_id;
        vars.player_facing_left = emit.facing_left;
        vars.toggle_value = emit.toggle;
    }

    /// Takes the caller's new values; the emissions keep their number, timing and blending.
    fn follow(&mut self, emit: &Emit, rand: &mut Rand) {
        let mut new = self.first.clone();
        Self::overlay(&mut new, emit);
        if let Some(recipe) = &self.recipe {
            (recipe.emitter)(&mut new, rand);
        }
        if !all_finite(&new) {
            return;
        }
        let v = &mut self.vars;
        (v.pos, v.offset, v.angle) = (new.pos, new.offset, new.angle);
        (v.particle_target, v.scale_modifier, v.variant_id) = (new.particle_target, new.scale_modifier, new.variant_id);
        (v.rgb_tint, v.net_id, v.player_facing_left) = (new.rgb_tint, new.net_id, new.player_facing_left);
        (v.particles_frames, v.speed_ref) = (new.particles_frames, new.speed_ref);
        v.check_particle_num_to_emit = new.check_particle_num_to_emit;
        v.speed_up_particles = new.speed_up_particles;
        v.speed_up_particles_value = new.speed_up_particles_value;
        // The settings of a recipe are written on every update, their number and pause included.
        if self.recipe.is_some() {
            v.particles_per_emission = new.particles_per_emission;
            (v.interval_min, v.interval_max) = (new.interval_min, new.interval_max);
            if !v.randomize_interval {
                v.emission_interval = new.emission_interval;
            }
        }
        // An endless emitter still counts its life down, and some kinds hand that to their
        // particles. Callers of those write it again on every update (5.63 `140243a10`).
        if v.inf_life_time && new.life_time != self.first.life_time {
            v.life_time = new.life_time;
        }
    }

    fn inputs(&self, index: i32, slot: usize, clock: f64) -> Inputs {
        let v = &self.vars;
        let mut on = Inputs::default();
        on.clock = clock;
        for (name, value) in [
            ("px", v.pos[0]),
            ("py", v.pos[1]),
            ("ox", v.offset[0]),
            ("oy", v.offset[1]),
            ("angle", v.angle),
            ("tr", v.rgb_tint[0]),
            ("tg", v.rgb_tint[1]),
            ("tb", v.rgb_tint[2]),
            ("tx", v.particle_target[0]),
            ("ty", v.particle_target[1]),
            ("sx", v.scale_modifier[0]),
            ("sy", v.scale_modifier[1]),
            ("spx", v.speed_ref[0]),
            ("spy", v.speed_ref[1]),
            ("elapsed", v.elapsed_lifetime),
            // What is left of it: the emitter counts it down (5.63 `1409cda40`), endless or not.
            ("life", v.life_time),
            ("every", v.emission_interval),
        ] {
            on.set(name, value);
        }
        for (name, value) in [
            ("variant", v.variant_id),
            ("fx", v.particles_frames[0]),
            ("fy", v.particles_frames[1]),
            ("bm", v.blending_mode),
            ("count", self.count),
            ("num", v.particles_to_emit),
            ("net", v.net_id),
            ("toggle", i32::from(v.toggle_value)),
            ("left", i32::from(v.player_facing_left)),
            ("i", index),
            ("slot", slot as i32),
        ] {
            on.set(name, value);
        }
        on.set("tick", clock.trunc());
        on
    }
}

fn all_finite(v: &EmitterVars) -> bool {
    finite(&v.pos)
        && finite(&v.offset)
        && finite(&v.particle_target)
        && finite(&v.scale_modifier)
        && finite(&v.rgb_tint)
        && finite(&v.speed_ref)
        && finite(&[v.angle, v.life_time, v.timer, v.emission_interval, v.interval_min, v.interval_max])
        && finite(&[v.delay_timer, v.speed_up_particles_value])
}

/// Writes what the table gave into the settings. `Child`ren and `emitter.` values are the
/// caller's.
fn settle(s: &mut ParticleSettings, made: &Made) {
    for &(name, value) in &made.fields {
        let on = value != 0.;
        match name {
            "velocity.x" => s.initial_velocity[0] = value,
            "velocity.y" => s.initial_velocity[1] = value,
            "velocity_to.x" => s.final_velocity[0] = value,
            "velocity_to.y" => s.final_velocity[1] = value,
            "velocity_changes" => s.interpolate_velocity = on,
            "angle" => s.initial_angle = value,
            "angle_to" => s.final_angle = value,
            "angle_changes" => s.interpolate_angle = on,
            "spin" => s.initial_rotation_rate = value,
            "spin_to" => s.final_rotation_rate = value,
            "spin_changes" => s.interpolate_rotation_rate = on,
            "frame_time" => s.anim_frame_interval = value,
            "frame_wait" => s.anim_frame_timer = value,
            "frames_repeat" => s.anim_loop = on,
            "scale.x" => s.initial_scale[0] = value,
            "scale.y" => s.initial_scale[1] = value,
            "scale_to.x" => s.final_scale[0] = value,
            "scale_to.y" => s.final_scale[1] = value,
            "scale_changes" => s.interpolate_scale = on,
            "scale_returns" => s.pingpong_scale = on,
            "scale_from" => s.pingpong_scale_start = value,
            "scale_until" => s.pingpong_scale_end = value,
            "alpha" => s.initial_alpha = value,
            "alpha_to" => s.final_alpha = value,
            "alpha_mid" => s.intermediate_alpha = value,
            "alpha_by_way" => s.alpha_with_intermediate_point = on,
            "alpha_changes" => s.interpolate_alpha = on,
            "alpha_returns" => s.pingpong_alpha = on,
            "alpha_for_a_time" => s.alpha_in_time = on,
            "alpha_from" => s.pingpong_alpha_start = value,
            "alpha_until" => s.pingpong_alpha_end = value,
            "hidden_until" => s.activation_time = value,
            "red" => s.initial_rgb[0] = value,
            "green" => s.initial_rgb[1] = value,
            "blue" => s.initial_rgb[2] = value,
            "red_to" => s.final_rgb[0] = value,
            "green_to" => s.final_rgb[1] = value,
            "blue_to" => s.final_rgb[2] = value,
            "color_changes" => s.interpolate_rgb = on,
            "gravity.x" => s.gravity_vector[0] = value,
            "gravity.y" => s.gravity_vector[1] = value,
            "falls" => s.use_gravity = on,
            "points_ahead" => s.rotate_with_velocity = on,
            "turned" => s.texture_compensate_degree = value,
            "flip_x" => s.flip_x = on,
            "flip_y" => s.flip_y = on,
            "blend" => s.blending_mode = value as i32,
            "pulses_scale" => s.pulse_scale = on,
            "pulse_scale.x" => s.min_scale_for_pulse[0] = value,
            "pulse_scale.y" => s.min_scale_for_pulse[1] = value,
            "pulses_alpha" => s.pulse_alpha = on,
            "pulse_alpha_min" => s.min_alpha_for_pulse = value,
            "pulses_color" => s.pulse_rgb = on,
            "pulse_red" => s.min_rgb_for_pulse[0] = value,
            "pulse_green" => s.min_rgb_for_pulse[1] = value,
            "pulse_blue" => s.min_rgb_for_pulse[2] = value,
            "pulse_ms" => s.pulse_rate = value as i32,
            "rainbow" => s.rainbow_shift = on,
            "life" => s.life_time = value,
            "at.x" => s.world_pos[0] = value,
            "at.y" => s.world_pos[1] = value,
            "target.x" => s.target_pos[0] = value,
            "target.y" => s.target_pos[1] = value,
            "offset.x" => s.pos_offset[0] = value,
            "offset.y" => s.pos_offset[1] = value,
            "then" => s.secondary.kind = value as u32,
            "then_used" => s.secondary.used = on,
            "then_at_end" => s.secondary.at_end = on,
            "then_scale.x" => s.secondary.scale[0] = value,
            "then_scale.y" => s.secondary.scale[1] = value,
            "then_sound" => s.secondary.play_sound = on,
            "then_angle" => s.secondary.update_angle = on,
            "behind" => s.is_background_particle = on,
            "ordered" => s.in_specific_order = on,
            "by_direction" => s.is_switch_particle = on,
            "directions" => s.num_switch_frames = value as i32,
            "direction_flips" => s.switch_flip_x = on,
            "direction_spins" => s.switch_rotation = on,
            "frame_moves" => s.offset_anim_frame = on,
            "beam" => s.is_beam_particle = on,
            "orbit.x" => s.orbit[0] = value,
            "orbit.y" => s.orbit[1] = value,
            "orbit_time" => s.orbit_period = value,
            "orbit_scale" => s.orbit_scale_variation = value,
            "orbit_start" => s.orbit_start = value,
            "orbit_skew" => s.orbit_skew = value,
            "orbits" => s.apply_orbit = on,
            "homing" => s.is_homing_missile = on,
            "parent_offset.x" => s.parent_offset[0] = value,
            "parent_offset.y" => s.parent_offset[1] = value,
            "velocity_with_emitter" => s.vel_relative_to_emitter = on,
            "angle_with_emitter" => s.ang_relative_to_emitter = on,
            "scale_with_emitter" => s.scale_relative_to_emitter = on,
            "align" => s.render_alignment = value as i32,
            "pivot.x" => s.pivot[0] = value,
            "pivot.y" => s.pivot[1] = value,
            // Pairs below; `follow` and `free` are read by the caller. The canvas has no
            // smoothing for turned pictures.
            "then_has_start" | "then_start.x" | "then_start.y" | "then_has_target" | "then_target.x"
            | "then_target.y" | "then_has_variant" | "then_variant_id" | "follow" | "free" | "smooth" => {}
            _ => debug_assert!(name.starts_with("emitter."), "unknown particle value {name}"),
        }
    }
    let on = |name| made.get(name).is_some_and(|v| v != 0.);
    let value = |name| made.get(name).unwrap_or(0.);
    if on("then_has_start") {
        s.secondary.start_pos = Some([value("then_start.x"), value("then_start.y")]);
    }
    if on("then_has_target") {
        s.secondary.target_pos = Some([value("then_target.x"), value("then_target.y")]);
    }
    if on("then_has_variant") {
        s.secondary.variant = Some(value("then_variant_id") as i32);
    }
    if let Some(frames) = &made.frames {
        s.anim_frames = frames.clone();
    }
    if let Some((file, cell)) = &made.sheet {
        s.texture = Some(file.clone());
        match cell {
            Ok(size) => (s.cell, s.grid) = ([*size; 2], None),
            Err(grid) => s.grid = Some(*grid),
        }
    }
    s.curves.extend(made.curves.iter().map(|(field, keys)| super::Curve { field: *field, keys: keys.clone() }));
    if let Some([direction, frequency, x, y, tick_offset, amplitude]) = made.sine {
        s.animations.push(Motion::Sine { direction, frequency, start: [x, y], tick_offset, amplitude });
    }
    if let Some(start) = made.to_target {
        s.animations.push(Motion::ToTarget { start });
    }
}

/// How far a value goes from its first to its last: up until `from`, there until `until`, and
/// back until the end of the life.
fn there_and_back(life: f32, from: f32, until: f32, end: f32) -> f32 {
    if life < from {
        life / from
    } else if life <= until {
        1.
    } else {
        1. - (life - until) / (end - until)
    }
}

/// A curve at `t` (5.63 `14005f5b0` and `140050100`). The keys are in order of time.
fn curve_at(keys: &[(f32, [f32; 4])], t: f32) -> Option<[f32; 4]> {
    // WrapAround `140cf9ac0`: whole numbers above 0 count as 1.
    let rest = t % 1.;
    let t = if t > 0. && rest == 0. { 1. } else { rest };
    let Some(next) = keys.iter().position(|k| t <= k.0) else { return keys.last().map(|k| k.1) };
    let (a, b) = (&keys[next.saturating_sub(1)], &keys[next]);
    if b.0 <= a.0 {
        return Some(b.1);
    }
    let part = (t - a.0) / (b.0 - a.0);
    Some(std::array::from_fn(|i| lerp(a.1[i], b.1[i], part)))
}

impl Particle {
    fn curves(&mut self, t: f32) {
        let s = &mut self.s;
        for curve in &s.curves {
            let Some(v) = curve_at(&curve.keys, t) else { continue };
            match curve.field {
                Field::Velocity => s.initial_velocity = [v[0], v[1]],
                Field::VelocityX => s.initial_velocity[0] = v[0],
                Field::VelocityY => s.initial_velocity[1] = v[0],
                Field::Angle => s.initial_angle = v[0],
                Field::RotationRate => s.initial_rotation_rate = v[0],
                Field::Scale => s.initial_scale = [v[0], v[1]],
                Field::Alpha => s.initial_alpha = v[0],
                Field::Rgb => s.initial_rgb = [v[0], v[1], v[2]],
                Field::WorldPos => s.world_pos = [v[0], v[1]],
                Field::Orbit => s.orbit = [v[0], v[1]],
                Field::ParentOffset => s.parent_offset = [v[0], v[1]],
                Field::FlipX => s.flip_x = v[0] >= 1.,
            }
        }
    }

    /// isHomingMissile: turns to the target by 540 degrees a second and slows down near it.
    fn home(&mut self, dt: f32) {
        let s = &mut self.s;
        let way = [s.target_pos[0] - s.world_pos[0], s.target_pos[1] - s.world_pos[1]];
        let distance = way[0].hypot(way[1]);
        if distance <= 6. {
            s.life_time = 0.01;
            return;
        }
        let turn = (bearing(way) - s.initial_angle + 180.).rem_euclid(360.) - 180.;
        s.initial_angle += turn.clamp(-540. * dt, 540. * dt);
        let speed = s.initial_velocity[0].hypot(s.initial_velocity[1]) * (distance / 100.).clamp(0.2, 1.);
        let (sin, cos) = s.initial_angle.to_radians().sin_cos();
        self.velocity = [cos * speed, sin * speed];
    }

    fn fade(&self) -> f32 {
        let (s, life) = (&self.s, self.life);
        let (first, last) = (s.initial_alpha, s.final_alpha);
        if !s.interpolate_alpha {
            return first;
        }
        if life < s.activation_time {
            return 0.;
        }
        let (from, until) = (s.pingpong_alpha_start, s.pingpong_alpha_end);
        if s.alpha_in_time {
            return if (from..=until).contains(&life) { last } else { first };
        }
        if s.alpha_with_intermediate_point {
            let mid = s.intermediate_alpha;
            return if life < from {
                lerp(first, mid, life / from)
            } else if life <= until {
                mid
            } else {
                (last - mid).abs() * (1. - (life - until) / (s.life_time - until))
            };
        }
        if s.pingpong_alpha {
            return lerp(first, last, there_and_back(life, from, until, s.life_time));
        }
        lerp(first, last, self.progress())
    }

    fn progress(&self) -> f32 {
        if self.s.life_time == 0. { 0. } else { self.life / self.s.life_time }
    }

    /// ParticleV2::Update up to its end. False when the particle is over.
    fn advance(&mut self, dt: f32, clock: f64, above: Option<&Above>, rand: &mut Rand) -> bool {
        self.life += dt;
        let t = self.progress();
        self.curves(t);
        let life = self.life;

        self.velocity = self.s.initial_velocity;
        if self.s.interpolate_velocity {
            self.velocity = lerp2(self.velocity, self.s.final_velocity, t);
        }
        if self.s.is_homing_missile {
            self.home(dt);
        }
        let s = &mut self.s;
        if s.use_gravity {
            // By age; it is not accumulated.
            self.velocity[0] += s.gravity_vector[0] * life;
            self.velocity[1] += s.gravity_vector[1] * life;
        }
        self.angle = match above {
            Some(e) if s.ang_relative_to_emitter => e.angle,
            _ => s.initial_angle,
        };
        if s.interpolate_angle && !s.rotate_with_velocity {
            self.angle += (s.final_angle - s.initial_angle) * t;
        }

        let size = if let Some(e) = above.filter(|_| s.scale_relative_to_emitter) { e.scale } else { [1.; 2] };
        let grown = match (s.interpolate_scale, s.pingpong_scale) {
            (false, _) => 0.,
            (true, false) => t,
            (true, true) => there_and_back(life, s.pingpong_scale_start, s.pingpong_scale_end, s.life_time),
        };
        self.scale = std::array::from_fn(|i| lerp(s.initial_scale[i], s.final_scale[i], grown) * size[i]);
        let wave = |ms: i32| table::pulse(clock, f64::from(ms)) as f32;
        if s.pulse_scale {
            let wave = wave(s.pulse_rate);
            for i in 0..2 {
                let min = s.min_scale_for_pulse[i];
                self.scale[i] = (self.scale[i] - (s.initial_scale[i] - wave) * (self.scale[i] - min)).max(min);
            }
        }
        let mut spin = s.initial_rotation_rate;
        if s.interpolate_rotation_rate {
            spin = lerp(spin, s.final_rotation_rate, t);
        }
        if s.switch_rotation && s.flip_x {
            spin = -spin;
        }

        self.rgb = s.initial_rgb;
        if s.interpolate_rgb {
            self.rgb = std::array::from_fn(|i| lerp(s.initial_rgb[i], s.final_rgb[i], t));
        }
        if s.pulse_rgb && s.pulse_rate != 0 {
            let wave = wave(s.pulse_rate);
            for i in 0..3 {
                let min = s.min_rgb_for_pulse[i];
                self.rgb[i] = (self.rgb[i] - (1. - wave) * (self.rgb[i] - min)).max(min);
            }
        }
        if s.rainbow_shift {
            let [r, g, b, _] = table::hue_color((wave(10000) * 0.5 + 0.5) * 360.);
            self.rgb = [r, g, b].map(|v| f32::from(v) / 255.);
        }
        self.alpha = self.fade();
        let s = &mut self.s;
        if s.pulse_alpha && s.pulse_rate != 0 {
            let part = s.pulse_timer as f32 / s.pulse_rate as f32;
            self.alpha = ((part * 2. * 3.1415927 + 4.712389).sin() * 0.5 + 0.5).max(s.min_alpha_for_pulse);
            s.pulse_timer = s.pulse_timer.saturating_add((dt * 1000.) as i32);
        }

        let mut period = s.orbit_period;
        if let Some(value) = above.and_then(|e| e.speed_up) {
            if s.apply_orbit {
                period = value * 0.5;
            } else {
                self.velocity = self.velocity.map(|v| v * value);
            }
        }
        match above {
            Some(e) if s.vel_relative_to_emitter => {
                for i in 0..2 {
                    s.world_pos[i] = e.pos[i] + e.offset[i] + life * self.velocity[i] + s.parent_offset[i];
                }
                if s.apply_orbit && s.orbit_period != 0. {
                    let turns = s.orbit_start + if period == 0. { 0. } else { life / period };
                    let (sin, cos) = (turns * std::f32::consts::TAU).sin_cos();
                    s.world_pos[0] += cos * s.orbit[0];
                    s.world_pos[1] += (cos * s.orbit_skew + sin) * s.orbit[1];
                    self.scale = s.initial_scale.map(|v| v + sin * s.orbit_scale_variation);
                    s.is_background_particle = sin < 0.;
                }
            }
            _ => {
                s.world_pos[0] += self.velocity[0] * dt;
                s.world_pos[1] += self.velocity[1] * dt;
            }
        }
        if s.rotate_with_velocity {
            self.angle = bearing(self.velocity);
        }
        self.angle += s.texture_compensate_degree + spin * life;
        self.picture(dt, above);
        if let Some(e) = above.filter(|_| self.s.is_beam_particle) {
            self.s.world_pos = e.pos;
            self.s.target_pos = e.target;
            let way = [e.target[0] - e.pos[0], e.target[1] - e.pos[1]];
            self.scale = [way[0].hypot(way[1]) / 32., 1.];
            self.angle = bearing(way);
        }
        self.animate(t, above);
        // The random shrinking of one kind.
        if self.kind == 0x207 && life > 0.02 && self.s.life_time != 0. {
            let left = (self.s.life_time - life) / self.s.life_time;
            self.scale = [rand.float(0.01, left).max(0.01); 2];
        }
        life < self.s.life_time
            && finite(&self.s.world_pos)
            && finite(&self.velocity)
            && finite(&self.scale)
            && finite(&self.rgb)
            && finite(&[self.angle, self.alpha])
    }

    /// The cell: the next one in time, or the one for the emitter's direction.
    fn picture(&mut self, dt: f32, above: Option<&Above>) {
        let s = &mut self.s;
        let count = s.anim_frames.len();
        if !s.is_switch_particle {
            if count < 2 {
                return;
            }
            if s.anim_frame_timer <= 0. && (s.anim_loop || s.anim_frame_index < count - 1) {
                s.anim_frame_index = (s.anim_frame_index + 1) % count;
                if s.offset_anim_frame {
                    s.render_alignment = match s.render_alignment {
                        super::settings::LEFT_CENTER => super::settings::RIGHT_CENTER,
                        super::settings::RIGHT_CENTER => super::settings::LEFT_CENTER,
                        other => other,
                    };
                }
                s.anim_frame_timer = s.anim_frame_interval;
            }
            s.anim_frame_timer -= dt;
        } else if let Some(e) = above {
            let (mut angle, mut range) = (e.angle, 360.);
            if s.switch_flip_x {
                range = 180.;
                if angle >= 180. {
                    angle -= 180.;
                    s.flip_x = true;
                }
            }
            let part = range / s.num_switch_frames.max(1) as f32;
            if let Some(i) = (0..s.num_switch_frames.min(64)).find(|i| angle < (i + 1) as f32 * part) {
                s.anim_frame_index = i as usize;
            }
        }
    }

    fn animate(&mut self, t: f32, above: Option<&Above>) {
        let s = &mut self.s;
        for motion in &mut s.animations {
            s.world_pos = match motion {
                // 1409d66c0.
                Motion::Sine { direction, frequency, start, tick_offset, amplitude } => {
                    let way = [s.target_pos[0] - start[0], s.target_pos[1] - start[1]];
                    let length = way[0].hypot(way[1]);
                    let side = if length > 0. { [way[1] / length, -way[0] / length] } else { [0.; 2] };
                    let ms = s.life_time * 1000.;
                    let period = if *frequency == 0. { 0. } else { (ms / *frequency).trunc() };
                    let wave = if period < 1. {
                        0.
                    } else {
                        ((ms * t + *tick_offset).max(0.).trunc() % period / period * std::f32::consts::TAU).sin()
                    };
                    let out = *direction * *amplitude * wave;
                    std::array::from_fn(|i| lerp(start[i], s.target_pos[i], t) + side[i] * out)
                }
                // 1409d67e0.
                Motion::ToTarget { start } => match above {
                    Some(e) => lerp2(*start, e.target, t),
                    None => s.world_pos,
                },
                // The step is a fixed 0.016 s.
                Motion::Bounce { at, bounds } => {
                    for i in 0..2 {
                        if at[i] < bounds[i] || at[i] > bounds[i + 2] {
                            s.initial_velocity[i] = -s.initial_velocity[i];
                            at[i] += s.initial_velocity[i] * 0.016;
                        }
                        at[i] += s.initial_velocity[i] * 0.016;
                    }
                    *at
                }
            };
        }
    }

    fn layer(&self) -> Layer {
        // An ordered particle is drawn by its caller, who says where with `Emit::behind`.
        if self.kind == ON_WATER {
            Layer::Above
        } else if self.s.is_background_particle && !self.s.in_specific_order {
            Layer::Under
        } else if self.behind {
            Layer::Behind
        } else {
            Layer::Front
        }
    }

    fn shows_avatar(&self) -> bool {
        self.kind == table::AVATAR || self.s.shows_avatar
    }

    fn draw(&self, canvas: &mut Canvas, textures: &HashMap<String, TextureData>, camera: &Camera) {
        if self.shows_avatar() {
            return;
        }
        let s = &self.s;
        let Some(texture) = textures.get(s.texture.as_deref().unwrap_or(SHEET)) else { return };
        let byte = |v: f32| (v * 255.).floor().clamp(0., 255.) as u8;
        let [r, g, b] = self.rgb.map(byte);
        let tint = [r, g, b, byte(self.alpha)];
        let cell = match s.grid {
            None => s.cell,
            Some([columns, rows]) => [
                texture.original_width as f32 / columns.max(1) as f32,
                texture.original_height as f32 / rows.max(1) as f32,
            ],
        };
        let frame = s.anim_frames.get(s.anim_frame_index).copied().unwrap_or([0; 2]);
        let src = Rect { x: frame[0] as f32 * cell[0], y: frame[1] as f32 * cell[1], w: cell[0], h: cell[1] };
        if tint[3] == 0 || frame.iter().any(|v| *v < 0) || !finite(&cell) || cell.iter().any(|v| *v <= 0.) {
            return;
        }
        // GetAlignmentOffset: the part of the picture left of and above the position.
        let anchor = match s.render_alignment {
            0 => [0., 0.],
            2 => [0.5, 1.],
            3 => [1., 0.],
            4 => [0., 1.],
            5 => [0.5, 0.],
            6 => [0., 0.5],
            7 => [1., 1.],
            8 => [1., 0.5],
            _ => [0.5, 0.5],
        };
        let at = camera.project(s.world_pos);
        let size: [f32; 2] = std::array::from_fn(|i| cell[i] * self.scale[i] * camera.zoom);
        let [w, h] = size.map(f32::abs);
        if !finite(&[at[0], at[1], w, h]) || w > 1e6 || h > 1e6 || w == 0. || h == 0. {
            return;
        }
        let mut corner: [f32; 2] = std::array::from_fn(|i| {
            let start = at[i] - anchor[i] * size[i];
            if size[i] < 0. { start + size[i] } else { start }
        });
        let pivot = [at[0] + s.pivot[0] * camera.zoom, at[1] + s.pivot[1] * camera.zoom];
        let mut flipped = s.flip_x != (size[0] < 0.);
        let mut angle = self.angle;
        if s.flip_y != (size[1] < 0.) {
            // Upside down is mirrored and half a turn about the picture's own middle.
            flipped = !flipped;
            angle += 180.;
            corner = [2. * pivot[0] - corner[0] - w, 2. * pivot[1] - corner[1] - h];
        }
        let before = (canvas.additive, canvas.darkens);
        (canvas.additive, canvas.darkens) = (s.blending_mode == ADDITIVE, s.blending_mode == NORMAL);
        canvas.blit_rotated(texture, src, Rect { x: corner[0], y: corner[1], w, h }, tint, flipped, angle, pivot);
        (canvas.additive, canvas.darkens) = before;
    }
}

impl System {
    /// Kind and place of every particle alive.
    pub fn alive(&self) -> impl Iterator<Item = (u32, [f32; 2])> {
        self.particles.iter().flatten().map(|p| (p.kind, p.s.world_pos))
    }

    #[cfg(test)]
    pub fn seeded(seed: u32) -> Self {
        Self { rand: Rand::seeded(seed), ..Self::default() }
    }

    /// AddEmitter. False when the kind is unknown or
    /// has no particles of its own. A full system gives up its least important emitter.
    pub fn add(&mut self, emit: Emit) -> bool {
        self.begin(emit.kind, None, emit, None)
    }
    /// Keeps one emitter running for this frame, starting it when `key` has none.
    pub fn hold(&mut self, key: Key, emit: Emit) {
        self.keep(key, emit.kind, None, emit);
    }
    /// Like `add`, with an emitter described by a recipe. `emit.kind` does not matter.
    pub fn add_recipe(&mut self, recipe: impl Borrow<Arc<Recipe>>, emit: Emit) -> bool {
        let recipe: &Arc<Recipe> = recipe.borrow();
        self.begin(recipe.kind, Some(recipe.clone()), emit, None)
    }
    /// Like `hold`. The recipe given last is the one in use, so it may be a new one every frame.
    pub fn hold_recipe(&mut self, key: Key, recipe: impl Borrow<Arc<Recipe>>, emit: Emit) {
        let recipe: &Arc<Recipe> = recipe.borrow();
        self.keep(key, recipe.kind, Some(recipe.clone()), emit);
    }

    fn keep(&mut self, key: Key, kind: u32, recipe: Option<Arc<Recipe>>, emit: Emit) {
        if emit.paused {
            let same = |e: &&mut Emitter| e.keyed && e.owner == Some(key) && e.kind == kind;
            if let Some(e) = self.emitters.iter_mut().flatten().find(same) {
                (e.held, e.vars.check_particle_num_to_emit) = (true, true);
                e.vars.particles_to_emit = e.vars.particles_to_emit.min(0);
            }
            return;
        }
        let slot = self.emitters.iter().position(|e| e.as_ref().is_some_and(|e| e.keyed && e.owner == Some(key)));
        if let Some(slot) = slot {
            if let Some(e) = self.emitters[slot].as_mut().filter(|e| e.kind == kind) {
                e.held = true;
                e.recipe = recipe;
                (e.sound, e.behind) = (emit.sound, emit.behind || UNDER.contains(&kind));
                e.follow(&emit, &mut self.rand);
                return;
            }
            self.emitters[slot] = None;
        }
        if !emit.runs_on {
            self.begin(kind, recipe, emit, Some(key));
        }
    }

    fn begin(&mut self, kind: u32, recipe: Option<Arc<Recipe>>, emit: Emit, key: Option<Key>) -> bool {
        let same = |e: &Emitter| e.waits && e.kind == kind && e.vars.net_id == emit.net_id;
        if emit.waits && self.emitters.iter().flatten().any(same) {
            return false;
        }
        let id = self.next_id();
        let start =
            Start { id, kind, recipe, emit, fields: Vec::new(), owner: key, keyed: key.is_some(), parent: None };
        let done = self.start(start);
        self.settle_queue();
        done
    }
    fn next_id(&mut self) -> u64 {
        self.last_id += 1;
        self.last_id
    }

    fn start(&mut self, new: Start) -> bool {
        let Start { id, kind, recipe, emit, fields, owner, keyed, parent } = new;
        // A recipe may describe the particles of a kind that has none of its own.
        let known = match (kind, &recipe) {
            (0, recipe) => recipe.is_some(),
            (_, None) => table::kind(kind).is_some_and(|k| !k.bare()),
            (_, Some(_)) => table::kind(kind).is_some(),
        };
        if !known {
            return false;
        }
        let mut e = Emitter {
            id,
            slot: 0,
            kind,
            recipe,
            vars: EmitterVars::default(),
            first: EmitterVars::default(),
            count: 0,
            alive: 0,
            sound: emit.sound,
            behind: emit.behind || UNDER.contains(&kind),
            owner,
            keyed,
            held: true,
            waits: emit.waits,
            parent,
            home: emit.rides.then_some(emit.at),
            shift: [0.; 2],
        };
        if let Some(kind) = table::kind(kind) {
            for (name, value) in kind.start(emit.angle, &mut self.rand).fields {
                e.set(name, value);
            }
        }
        e.first = e.vars.clone();
        Emitter::overlay(&mut e.vars, &emit);
        for (name, value) in fields {
            e.set(name, value);
        }
        if let Some(recipe) = &e.recipe {
            (recipe.emitter)(&mut e.vars, &mut self.rand);
        }
        if !all_finite(&e.vars) {
            return false;
        }
        if emit.single {
            self.emission(&mut e, true);
            return true;
        }
        let slot = match self.emitters.iter().position(Option::is_none) {
            Some(slot) => slot,
            None if self.emitters.len() < MAX_EMITTERS => {
                self.emitters.push(None);
                self.emitters.len() - 1
            }
            None => {
                let priority = |e: &Option<Emitter>| e.as_ref().map_or(0, |e| e.vars.priority);
                (0..self.emitters.len()).min_by_key(|&i| priority(&self.emitters[i])).unwrap_or(0)
            }
        };
        e.slot = slot;
        if e.keyed {
            for p in self.particles.iter_mut().flatten().filter(|p| p.owner == e.owner && p.kind == e.kind) {
                if RENEWED.contains(&p.kind) {
                    p.unseen = true;
                } else if p.emitter_slot == slot {
                    p.unseen = false;
                }
            }
        }
        self.emitters[slot] = Some(e);
        true
    }
    /// Starts what particles and recipes asked for meanwhile.
    fn settle_queue(&mut self) {
        // Only single emissions add to the queue here, so a few rounds are plenty.
        for _ in 0..8 {
            if self.queue.is_empty() {
                return;
            }
            for new in std::mem::take(&mut self.queue) {
                self.start(new);
            }
        }
        self.queue.clear();
    }

    /// EmitParticle. The particles of a `loose` emission have no emitter to follow.
    fn emission(&mut self, e: &mut Emitter, loose: bool) {
        let mut index = 0;
        // A particle can change the number while the loop runs.
        while index < e.vars.particles_per_emission.min(MAX_PARTICLES as i32) {
            e.vars.toggle_value = !e.vars.toggle_value;
            if e.vars.max_alive > 0 && e.vars.max_alive <= e.alive {
                break;
            }
            let slot = self.free_slot(e);
            let mut particle = self.particle(e, index, slot);
            if loose && particle.emitter.take().is_some() && particle.s.vel_relative_to_emitter {
                for i in 0..2 {
                    particle.s.world_pos[i] += particle.s.parent_offset[i];
                }
            }
            self.particles[slot] = Some(particle);
            e.alive += 1;
            index += 1;
        }
        if e.sound {
            let file = match (e.kind, e.count) {
                (1..=5, _) => "audio/squish.wav",
                (0x21, 1) => "audio/ch_start.wav",
                (0x2e, _) => "audio/cracker_bang.wav",
                (0x1d8, 10) => "audio/boom.wav",
                _ => return,
            };
            self.sounds.push((file, e.vars.pos));
        }
    }

    /// AddV2: the first free place, or the first of all when there is none.
    fn free_slot(&mut self, e: &mut Emitter) -> usize {
        if let Some(slot) = self.particles.iter().position(Option::is_none) {
            return slot;
        }
        if self.particles.len() < MAX_PARTICLES {
            self.particles.push(None);
            return self.particles.len() - 1;
        }
        if let Some(old) = self.particles[0].take() {
            if old.emitter == Some(e.id) {
                e.alive -= 1;
            }
            self.let_go(&old);
        }
        0
    }

    fn particle(&mut self, e: &mut Emitter, index: i32, slot: usize) -> Particle {
        let v = &e.vars;
        let mut s = ParticleSettings {
            world_pos: [v.pos[0] + v.offset[0], v.pos[1] + v.offset[1]],
            initial_rgb: v.rgb_tint,
            ..ParticleSettings::default()
        };
        // The emitter's callback comes first and the kind's own settings over it.
        if let Some(recipe) = &e.recipe {
            let scale = e.vars.scale_modifier;
            let birth = Birth { index, counter: e.count, emitter: s.world_pos, scale, parent: e.parent };
            (recipe.particle)(&mut s, &birth, &mut self.rand);
        }
        let mut parent = Some(e.id);
        let mut follower = None;
        if e.kind == 0 {
            e.count = e.count.wrapping_add(1);
        } else if let Some(kind) = table::kind(e.kind) {
            let made = kind.particle(e.inputs(index, slot, self.clock), &mut self.rand);
            settle(&mut s, &made);
            match e.kind {
                table::STARS => self.stars(&mut s, index, slot),
                table::MAD_HATTER | table::BUNNY_HAT | table::THROWN_ITEM => self.picture(e, &mut s),
                table::PAINT_SPLASH => {
                    // The original hands over the packed colour as a float.
                    let colour = table::paint(e.vars.scale_modifier[0] as i32);
                    self.older.push((0xa8, s.world_pos, 0., colour as f32));
                }
                table::OLDER => {
                    let [x, y] = e.vars.pos;
                    let angle = self.rand.float(0., 360.);
                    let y = y + self.rand.float(-8., 8.);
                    let x = x + self.rand.float(-8., 8.);
                    self.older.push((0x12f, [x, y], angle, 16.));
                }
                _ => {}
            }
            if made.get("free").is_some_and(|v| v != 0.) {
                parent = None;
            }
            for (name, value) in &made.fields {
                if let Some(name) = name.strip_prefix("emitter.") {
                    e.set(name, *value);
                }
            }
            let follows = made.get("follow").map(|v| v as usize);
            for (i, child) in made.children.into_iter().enumerate() {
                let emit = Emit {
                    angle: child.angle,
                    sound: child.sound,
                    behind: e.behind,
                    ..Emit::new(child.kind, child.at)
                };
                let id = self.ask(child.kind, None, emit, child.fields, e.owner, None);
                if follows == Some(i) {
                    follower = Some(id);
                }
            }
        }
        // A recipe's particle names the emitter it carries; a numbered kind adds its own.
        if e.kind == 0 && s.secondary.used && !s.secondary.at_end {
            let emit = Emit { sound: s.secondary.play_sound, behind: e.behind, ..Emit::new(s.secondary.kind, s.world_pos) };
            follower = Some(self.ask(s.secondary.kind, None, emit, Vec::new(), e.owner, None));
        }
        // The constructor of a curve sorts its keys by time; equal ones keep their order
        // (5.63 `140045ad0`, `140044360`).
        for curve in &mut s.curves {
            curve.keys.sort_by(|a, b| a.0.total_cmp(&b.0));
        }
        let mut follower_ends = false;
        if let Some(recipe) = e.recipe.as_ref().and_then(|r| r.secondary.clone()) {
            let emit = Emit {
                net_id: e.vars.net_id,
                facing_left: e.vars.player_facing_left,
                variant: e.vars.variant_id,
                target: e.vars.particle_target,
                behind: e.behind,
                ..Emit::new(recipe.kind, s.world_pos)
            };
            let parent = Parent { angle: s.initial_angle, variant: e.vars.variant_id, scale: s.initial_scale };
            follower = Some(self.ask(recipe.kind, Some(recipe), emit, Vec::new(), e.owner, Some(parent)));
            follower_ends = true;
        }
        Particle {
            kind: e.kind,
            emitter: parent,
            emitter_slot: e.slot,
            unseen: false,
            owner: e.owner,
            recipe: e.recipe.clone(),
            net_id: e.vars.net_id,
            variant: e.vars.variant_id,
            behind: e.behind,
            life: 0.,
            angle: s.initial_angle,
            velocity: s.initial_velocity,
            scale: s.initial_scale,
            alpha: s.initial_alpha,
            rgb: s.initial_rgb,
            s,
            follower,
            follower_ends,
            from: [e.vars.pos[0] + e.vars.offset[0], e.vars.pos[1] + e.vars.offset[1]],
        }
    }

    /// The picture of an item, for the three kinds that throw one.
    fn picture(&mut self, e: &Emitter, s: &mut ParticleSettings) {
        let Some(items) = self.items.clone() else { return };
        let of = |id: i32| usize::try_from(id).ok().and_then(|id| items.records.get(id));
        let sheet = |item: &ItemInfo| -> Option<Arc<str>> {
            let name = std::str::from_utf8(&item.texture).ok().filter(|n| !n.is_empty())?;
            Some(format!("game/{name}").into())
        };
        s.cell = [32.; 2];
        if e.kind != table::THROWN_ITEM {
            let first = if e.kind == table::MAD_HATTER { 7314 } else { 8070 };
            let Some(item) = of(first + 2 * self.rand.int(0, 3)) else { return };
            s.texture = sheet(item);
            s.anim_frames = vec![[i32::from(item.texture_x), i32::from(item.texture_y)]];
            return;
        }
        let Some(item) = of(e.vars.angle as i32) else { return };
        const TINTED_ACTION: u8 = 0x24;
        if let Some(seed) = of(item.id as i32 + 1).filter(|_| item.action == TINTED_ACTION) {
            let c = seed.seed_overlay_color;
            s.initial_rgb = [c >> 8, c >> 16, c >> 24].map(|v| (v & 255) as f32 / 255.);
        }
        let way = [e.vars.particle_target[0] - e.vars.pos[0], e.vars.particle_target[1] - e.vars.pos[1]];
        let far = way[0].hypot(way[1]);
        let unit = if far == 0. { [0.; 2] } else { way.map(|v| v / far) };
        s.initial_velocity = unit.map(|v| v * 500.);
        s.life_time = far / 500.;
        s.target_pos = e.vars.particle_target;
        s.anim_frames = vec![crate::tile_visuals::icon_frame(item).map(|v| v as i32)];
        // Without a sheet the original falls back to the one of dirt.
        s.texture = sheet(item).or_else(|| sheet(of(2)?));
    }

    /// The avatars that are drawn a second time in a layer: whose, where their feet are, and
    /// the colour. They keep their own size: the one file that uses this changes no scale.
    pub fn avatars(&self, layer: Layer) -> impl Iterator<Item = (i32, [f32; 2], [u8; 4])> {
        let shown = move |p: &&Particle| {
            let own = if p.kind == table::AVATAR { Layer::Behind } else { p.layer() };
            p.shows_avatar() && p.life > 0. && own == layer
        };
        self.particles.iter().flatten().filter(shown).map(|p| {
            let [r, g, b] = p.rgb;
            let at = if p.kind == table::AVATAR { p.from } else { p.s.world_pos };
            (p.net_id, at, [r, g, b, p.alpha].map(|v| (v * 255.).floor().clamp(0., 255.) as u8))
        })
    }

    /// The living particles, for tests of what other modules start.
    #[cfg(test)]
    pub fn particles(&self) -> impl Iterator<Item = Shown<'_>> {
        self.particles.iter().flatten().map(|p| Shown {
            kind: p.kind,
            at: p.s.world_pos,
            scale: p.scale,
            alpha: p.alpha,
            angle: p.angle,
            layer: p.layer(),
            settings: &p.s,
        })
    }
    #[cfg(test)]
    pub fn places(&self) -> impl Iterator<Item = [f32; 2]> {
        self.particles.iter().flatten().map(|p| p.s.world_pos)
    }
    #[cfg(test)]
    pub fn emitter_count(&self) -> usize {
        self.emitters.iter().flatten().count()
    }

    /// Puts an emitter in the queue and tells its number.
    fn ask(
        &mut self,
        kind: u32,
        recipe: Option<Arc<Recipe>>,
        emit: Emit,
        fields: Vec<(&'static str, f32)>,
        owner: Option<Key>,
        parent: Option<Parent>,
    ) -> u64 {
        let id = self.next_id();
        self.queue.push(Start { id, kind, recipe, emit, fields, owner, keyed: false, parent });
        id
    }

    /// The Starfire Crown's rows of four stars: the first draws the direction, distance and cell
    /// and the others copy them. 5.43 only, unverified in 5.63.
    fn stars(&mut self, s: &mut ParticleSettings, index: i32, slot: usize) {
        let place = index.rem_euclid(4);
        if place == 0 {
            // The original hands these degrees to cos and sin as they are.
            s.final_angle = self.rand.float(0., 720.);
            s.orbit_start = self.rand.float(100., 150.);
            s.anim_frames = vec![[5 + self.rand.int(0, 16) % 4, 3]];
        } else if let Some(first) = self.particles.get(slot.saturating_sub(place as usize)).and_then(Option::as_ref) {
            s.final_angle = first.s.final_angle;
            s.orbit_start = first.s.orbit_start;
            s.anim_frames = first.s.anim_frames.clone();
        }
        let speed = s.orbit_start + 20. - (4 - place) as f32 * 16.;
        let (sin, cos) = s.final_angle.sin_cos();
        s.initial_velocity = [cos * speed, sin * speed];
    }

    /// Stops an emitter, also one that runs on. Its living particles finish.
    pub fn stop(&mut self, key: Key) {
        self.drop_emitters(|e| e.keyed && e.owner == Some(key));
    }
    /// Drops an emitter and every particle it sent out at once.
    pub fn remove(&mut self, key: Key) {
        self.drop_emitters(|e| e.owner == Some(key));
        for slot in &mut self.particles {
            if slot.as_ref().is_some_and(|p| p.owner == Some(key)) {
                *slot = None;
            }
        }
    }
    /// Whether an emitter of this kind runs at exactly this place.
    pub fn runs_at(&self, kind: u32, at: [f32; 2]) -> bool {
        self.emitters.iter().flatten().any(|e| e.kind == kind && e.vars.pos == at)
    }
    /// `DisableMultiEmitters`: stops those.
    pub fn end_at(&mut self, kind: u32, at: [f32; 2]) {
        self.drop_emitters(|e| e.kind == kind && e.vars.pos == at);
    }
    /// Stops every emitter of an avatar that left.
    pub fn leave(&mut self, net_id: i32) {
        self.drop_emitters(|e| e.owner.is_some_and(|k| k.0 == net_id) || net_id != 0 && e.vars.net_id == net_id);
    }
    fn drop_emitters(&mut self, which: impl Fn(&Emitter) -> bool) {
        for slot in &mut self.emitters {
            if slot.as_ref().is_some_and(&which) {
                *slot = None;
            }
        }
    }

    /// Takes over what an avatar asked for.
    pub fn collect(&mut self, net_id: i32, outbox: &mut Outbox) {
        if let Some(feet) = outbox.feet.take() {
            for e in self.emitters.iter_mut().flatten().filter(|e| e.vars.net_id == net_id) {
                if let Some(home) = e.home {
                    e.shift = [feet[0] - home[0], feet[1] - home[1]];
                }
            }
        }
        for emit in outbox.once.drain(..) {
            self.add(emit);
        }
        for (slot, emit) in outbox.held.drain(..) {
            self.hold((net_id, slot), emit);
        }
        for order in outbox.orders.drain(..) {
            match order {
                Order::Emit(recipe, emit) => {
                    self.add_recipe(&recipe, emit);
                }
                Order::Hold(slot, recipe, emit) => self.hold_recipe((net_id, slot), &recipe, Emit { net_id, ..emit }),
                Order::Stop(slot) => self.stop((net_id, slot)),
            }
        }
    }

    /// One frame. Emitters that were not held since the last call stop here.
    pub fn advance(&mut self, dt: f32) {
        if !dt.is_finite() || dt <= 0. {
            return;
        }
        let dt = dt.min(1.);
        self.clock += f64::from(dt) * 1000.;
        let runs_on = |e: &Emitter| e.recipe.as_ref().is_some_and(|r| r.runs_on);
        let off = |e: &Emitter| e.keyed && !e.held && !runs_on(e);
        for e in self.emitters.iter().flatten().filter(|e| off(e)) {
            if LINGERS.contains(&e.kind) || RENEWED.contains(&e.kind) {
                continue;
            }
            for p in self.particles.iter_mut().flatten().filter(|p| p.emitter == Some(e.id)) {
                p.unseen |= p.s.in_specific_order;
            }
        }
        self.drop_emitters(off);
        for e in self.emitters.iter_mut().flatten() {
            e.held = false;
        }
        for slot in 0..self.particles.len() {
            if let Some(particle) = self.particles[slot].take() {
                self.particles[slot] = self.move_particle(particle, dt);
                self.settle_queue();
            }
        }
        for slot in 0..MAX_EMITTERS {
            let Some(mut e) = self.emitters.get_mut(slot).and_then(Option::take) else { continue };
            if self.run(&mut e, dt) {
                self.emitters[slot] = Some(e);
            }
            self.settle_queue();
        }
    }

    /// ParticleEmitter::Update. False when the emitter is over.
    fn run(&mut self, e: &mut Emitter, dt: f32) -> bool {
        e.vars.delay_timer -= dt;
        if e.vars.delay_timer > 0. {
            return true;
        }
        e.vars.timer -= dt;
        e.vars.elapsed_lifetime += dt;
        // Three updates are 0.05 seconds: the clock of the original counts whole milliseconds, and
        // a rounding error here must not cost a whole update.
        if e.vars.timer <= 1e-5 && (!e.vars.check_particle_num_to_emit || e.vars.particles_to_emit > 0) {
            self.emission(e, false);
            let v = &mut e.vars;
            v.particles_to_emit = v.particles_to_emit.saturating_sub(1);
            if v.randomize_interval {
                v.emission_interval = self.rand.float(v.interval_min, v.interval_max);
            }
            v.timer = v.emission_interval;
        }
        let v = &mut e.vars;
        if v.particles_to_emit < 1 && !v.inf_particles {
            return false;
        }
        v.life_time -= dt;
        v.life_time > 0. || v.inf_life_time
    }

    fn emitter(&mut self, id: u64) -> Option<&mut Emitter> {
        self.emitters.iter_mut().flatten().find(|e| e.id == id)
    }
    /// Ends what lives only as long as the particle.
    fn let_go(&mut self, p: &Particle) {
        if let Some(e) = p.emitter.and_then(|id| self.emitter(id)) {
            e.alive -= 1;
        }
        if let Some(id) = p.follower.filter(|_| p.follower_ends) {
            self.drop_emitters(|e| e.id == id);
        }
    }

    /// The particle after one frame, or nothing when it is over.
    fn move_particle(&mut self, mut p: Particle, dt: f32) -> Option<Particle> {
        // The original points at a place of the pool and asks for an active emitter of the same
        // kind there (5.63 `1409d7b02`), not for the one that sent the particle. An effect that
        // starts a short emitter again on every update thus keeps its particles.
        let above = p.emitter.map(|id| {
            let there = self.emitters.get(p.emitter_slot).and_then(Option::as_ref);
            let there = there.filter(|e| e.id == id || p.kind != 0 && e.kind == p.kind);
            // An emitter that ended is back at InitVars.
            there.map(|e| Above::of(&e.vars, e.shift)).ok_or(())
        });
        let gone = matches!(above, Some(Err(())));
        let above = above.and_then(|e| match e {
            Ok(e) => Some(e),
            // Its picture and place would jump to the corner of the world; they stay instead.
            Err(()) if p.s.is_beam_particle || p.s.is_switch_particle || p.s.vel_relative_to_emitter => None,
            Err(()) => Some(Above::of(&EmitterVars::default(), [0.; 2])),
        });
        let lives = p.advance(dt, self.clock, above.as_ref(), &mut self.rand);
        let sane = finite(&p.s.world_pos) && finite(&[p.angle]) && finite(&p.scale) && finite(&p.velocity);
        if let Some(id) = p.follower.filter(|_| sane) {
            let (at, angle, scale, turns) = (p.s.world_pos, p.angle, p.scale, p.s.secondary.update_angle);
            let wanted = p.follower_ends || p.s.secondary.used && !p.s.secondary.at_end;
            let (kind, any) = (p.s.secondary.kind, p.follower_ends);
            if let Some(e) = self.emitter(id).filter(|e| wanted && (any || e.kind == kind)) {
                e.vars.pos = at;
                if turns {
                    e.vars.angle = angle;
                }
                if let Some(parent) = &mut e.parent {
                    (parent.angle, parent.scale) = (angle, scale);
                }
            }
        }
        if lives && !(gone && p.s.vel_relative_to_emitter) {
            return Some(p);
        }
        if sane {
            self.leave_behind(&p);
        }
        self.let_go(&p);
        None
    }

    /// The emitters at the place where a particle ends.
    fn leave_behind(&mut self, p: &Particle) {
        if let Some(recipe) = &p.recipe {
            let parent = Parent { angle: p.angle, variant: p.variant, scale: p.scale };
            for next in recipe.on_finish.clone() {
                let emit = Emit {
                    net_id: p.net_id,
                    variant: p.variant,
                    behind: p.behind,
                    ..Emit::new(next.kind, p.s.world_pos)
                };
                self.ask(next.kind, Some(next), emit, Vec::new(), p.owner, Some(parent));
            }
        }
        let then = &p.s.secondary;
        if then.used && then.at_end {
            let emit = Emit {
                sound: then.play_sound,
                behind: p.behind,
                ..Emit::new(then.kind, p.s.world_pos)
            };
            let mut fields = vec![
                ("scale.x", then.scale[0]),
                ("scale.y", then.scale[1]),
                ("angle", bearing(p.velocity)),
            ];
            if let Some([x, y]) = then.target_pos {
                fields.extend([("target.x", x), ("target.y", y)]);
            }
            if let Some([x, y]) = then.start_pos {
                fields.extend([("pos.x", x), ("pos.y", y)]);
            }
            if let Some(variant) = then.variant {
                fields.push(("variant", variant as f32));
            }
            self.ask(then.kind, None, emit, fields, p.owner, None);
        }
    }

    pub fn clear(&mut self) {
        *self = Self { items: self.items.take(), ..Self::default() };
    }

    /// The sheets that running emitters and living particles need and `have` does not hold.
    pub fn missing_sheets(&self, have: &HashMap<String, TextureData>) -> Vec<Arc<str>> {
        let mut out: Vec<Arc<str>> = Vec::new();
        let mut want = |file: &Arc<str>| {
            if !have.contains_key(&**file) && !out.contains(file) {
                out.push(file.clone());
            }
        };
        if !have.contains_key(SHEET) && (self.emitters.iter().any(Option::is_some) || self.particles.iter().any(Option::is_some)) {
            want(&SHEET.into());
        }
        for kind in self.emitters.iter().flatten().filter_map(|e| table::kind(e.kind)) {
            kind.sheets.iter().for_each(&mut want);
        }
        for p in self.particles.iter().flatten() {
            p.s.texture.iter().for_each(&mut want);
        }
        out
    }

    /// Draws particles whose place is a share of a tile, once for every tile across the screen
    /// (5.43 `ParticleV2::RenderWithScreenPos`).
    pub fn draw_tiled(&self, canvas: &mut Canvas, textures: &HashMap<String, TextureData>, tile: [f32; 2], at: [f32; 2], width: f32) {
        if tile[0] < 1. {
            return;
        }
        for p in self.particles.iter().flatten().filter(|p| p.life > 0.) {
            let [px, py] = p.s.world_pos;
            let (mut x, y) = (tile[0] * px + at[0], tile[1] * py + at[1]);
            while x > -tile[0] {
                x -= tile[0];
            }
            while x < width {
                p.draw(canvas, textures, &Camera { origin: [px - x, py - y], zoom: 1. });
                x += tile[0];
            }
        }
    }
    pub fn draw(&self, canvas: &mut Canvas, textures: &HashMap<String, TextureData>, camera: &Camera, layer: Layer) {
        for p in self.particles.iter().flatten() {
            // A new particle is drawn from its first update on.
            if p.life > 0. && !p.unseen && p.layer() == layer {
                p.draw(canvas, textures, camera);
            }
        }
    }
}

#[cfg(test)]
#[path = "engine_tests.rs"]
mod tests;
