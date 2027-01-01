// SPDX-License-Identifier: MIT
//! What describes an emitter and a particle, with the names of the 5.43 structures
//! ParticleEmitterVars and ParticleSettings. The defaults are 5.63 InitVars `14086a680` and
//! ParticleV2::InitSettings `1409d55b0`.
use crate::emotes::Rand;
use std::sync::Arc;

/// `eBlendingMode`.
pub const NORMAL: i32 = 0;
pub const ADDITIVE: i32 = 1;
pub const PREMULTIPLIED: i32 = 2;

/// `eAlignment`: the point of the picture that lies on the particle's position.
pub const CENTER: i32 = 1;
pub const LEFT_CENTER: i32 = 6;
pub const RIGHT_CENTER: i32 = 8;

#[derive(Clone, Debug, PartialEq)]
pub struct EmitterVars {
    pub pos: [f32; 2],
    pub offset: [f32; 2],
    /// Degrees.
    pub angle: f32,
    /// A full system gives up its emitter with the lowest priority.
    pub priority: i32,
    pub particles_to_emit: i32,
    /// No emission while this many particles are alive; 0 means no limit.
    pub max_alive: i32,
    pub inf_particles: bool,
    pub life_time: f32,
    pub inf_life_time: bool,
    pub timer: f32,
    pub emission_interval: f32,
    pub interval_min: f32,
    pub interval_max: f32,
    pub randomize_interval: bool,
    pub rgb_tint: [f32; 3],
    pub particles_per_emission: i32,
    pub particle_target: [f32; 2],
    pub scale_modifier: [f32; 2],
    pub variant_id: i32,
    pub speed_ref: [f32; 2],
    pub check_particle_num_to_emit: bool,
    pub speed_up_particles: bool,
    pub speed_up_particles_value: f32,
    pub delay_timer: f32,
    /// Changes with every particle.
    pub toggle_value: bool,
    pub particles_frames: [i32; 2],
    pub blending_mode: i32,
    pub net_id: i32,
    pub elapsed_lifetime: f32,
    pub player_facing_left: bool,
}
impl Default for EmitterVars {
    fn default() -> Self {
        Self {
            pos: [0.; 2],
            offset: [0.; 2],
            angle: 0.,
            priority: 1,
            particles_to_emit: 0,
            max_alive: 0,
            inf_particles: false,
            life_time: 0.,
            inf_life_time: false,
            timer: 0.,
            emission_interval: 0.,
            interval_min: 0.,
            interval_max: 0.,
            randomize_interval: false,
            rgb_tint: [1.; 3],
            particles_per_emission: 1,
            particle_target: [0.; 2],
            scale_modifier: [1.; 2],
            variant_id: 0,
            speed_ref: [0.; 2],
            check_particle_num_to_emit: false,
            speed_up_particles: false,
            speed_up_particles_value: 1.,
            delay_timer: 0.,
            toggle_value: false,
            particles_frames: [0; 2],
            blending_mode: 0,
            net_id: 0,
            elapsed_lifetime: 0.,
            player_facing_left: false,
        }
    }
}

/// The settings a curve can drive, with how many of a key's values they use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    /// Two values.
    Velocity,
    /// One value.
    VelocityX,
    /// One value.
    VelocityY,
    /// One value.
    Angle,
    /// One value.
    RotationRate,
    /// Two values.
    Scale,
    /// One value.
    Alpha,
    /// Three values.
    Rgb,
    /// Two values.
    WorldPos,
    /// Two values.
    Orbit,
    /// Two values.
    ParentOffset,
    /// One value, 0 or 1; it stays as it is until the next key.
    FlipX,
}

/// `AnimationCurve`: writes one of the initial values anew every frame. Keys are a time from 0
/// to 1 of the particle's life and the values there, with straight lines between them.
#[derive(Clone, Debug, PartialEq)]
pub struct Curve {
    pub field: Field,
    pub keys: Vec<(f32, [f32; 4])>,
}

/// `ParticleV2Animation`: moves the particle by itself, after everything else.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Motion {
    /// ParticleSineMovement: from the start to `target_pos`, swinging sideways.
    Sine { direction: f32, frequency: f32, start: [f32; 2], tick_offset: f32, amplitude: f32 },
    /// ParticleToMovingTarget: a straight line to where the emitter's target is now.
    ToTarget { start: [f32; 2] },
    /// ParticleBounceWithinBounds: left, top, right, bottom.
    Bounce { at: [f32; 2], bounds: [f32; 4] },
}

#[derive(Clone, Debug, PartialEq)]
pub struct ParticleSettings {
    pub initial_velocity: [f32; 2],
    pub final_velocity: [f32; 2],
    pub interpolate_velocity: bool,
    /// Angles are degrees.
    pub initial_angle: f32,
    pub final_angle: f32,
    pub interpolate_angle: bool,
    pub initial_rotation_rate: f32,
    pub final_rotation_rate: f32,
    pub interpolate_rotation_rate: bool,
    /// The sheet, such as `game/particles5.rttex`; `None` is `game/particles.rttex`.
    pub texture: Option<Arc<str>>,
    /// Size of one cell of the sheet in pixels.
    pub cell: [f32; 2],
    /// Columns and rows of the sheet, for the few kinds that give these instead of `cell`.
    pub grid: Option<[i32; 2]>,
    /// Cells of the sheet; an empty list draws the first cell.
    pub anim_frames: Vec<[i32; 2]>,
    pub anim_frame_interval: f32,
    pub anim_frame_timer: f32,
    pub anim_loop: bool,
    pub anim_frame_index: usize,
    pub initial_scale: [f32; 2],
    pub final_scale: [f32; 2],
    pub interpolate_scale: bool,
    pub pingpong_scale: bool,
    pub pingpong_scale_start: f32,
    pub pingpong_scale_end: f32,
    pub alpha_with_intermediate_point: bool,
    pub initial_alpha: f32,
    pub final_alpha: f32,
    pub intermediate_alpha: f32,
    pub interpolate_alpha: bool,
    pub pingpong_alpha: bool,
    pub alpha_in_time: bool,
    pub pingpong_alpha_start: f32,
    pub pingpong_alpha_end: f32,
    /// The particle is invisible until this age, if its alpha is interpolated.
    pub activation_time: f32,
    pub initial_rgb: [f32; 3],
    pub final_rgb: [f32; 3],
    pub interpolate_rgb: bool,
    pub gravity_vector: [f32; 2],
    pub use_gravity: bool,
    pub rotate_with_velocity: bool,
    pub texture_compensate_degree: f32,
    pub flip_x: bool,
    pub flip_y: bool,
    pub blending_mode: i32,
    pub pulse_scale: bool,
    pub min_scale_for_pulse: [f32; 2],
    pub pulse_alpha: bool,
    pub min_alpha_for_pulse: f32,
    pub pulse_rgb: bool,
    pub min_rgb_for_pulse: [f32; 3],
    /// Milliseconds.
    pub pulse_rate: i32,
    pub pulse_timer: i32,
    pub rainbow_shift: bool,
    /// Shows its avatar again instead of a picture (`UseAvatarShadow`).
    pub shows_avatar: bool,
    pub life_time: f32,
    pub world_pos: [f32; 2],
    pub target_pos: [f32; 2],
    /// Kept for its place in the original's structure: 5.63 stores it and never adds it to the
    /// position of a particle.
    pub pos_offset: [f32; 2],
    pub secondary: Secondary,
    /// Drawn before the avatars.
    pub is_background_particle: bool,
    /// Drawn by its caller in the original; here with the layer of `Emit::behind`.
    pub in_specific_order: bool,
    pub in_screen_space: bool,
    pub is_switch_particle: bool,
    pub num_switch_frames: i32,
    pub switch_flip_x: bool,
    pub switch_rotation: bool,
    pub offset_anim_frame: bool,
    pub is_beam_particle: bool,
    pub orbit: [f32; 2],
    pub orbit_period: f32,
    pub orbit_scale_variation: f32,
    pub orbit_start: f32,
    pub orbit_skew: f32,
    pub apply_orbit: bool,
    pub is_homing_missile: bool,
    pub parent_offset: [f32; 2],
    pub vel_relative_to_emitter: bool,
    pub ang_relative_to_emitter: bool,
    pub scale_relative_to_emitter: bool,
    /// `eAlignment`.
    pub render_alignment: i32,
    /// Moves the point the picture turns about, in world pixels.
    pub pivot: [f32; 2],
    pub curves: Vec<Curve>,
    pub animations: Vec<Motion>,
}
impl Default for ParticleSettings {
    fn default() -> Self {
        Self {
            initial_velocity: [0.; 2],
            final_velocity: [0.; 2],
            interpolate_velocity: false,
            initial_angle: 0.,
            final_angle: 0.,
            interpolate_angle: false,
            initial_rotation_rate: 0.,
            final_rotation_rate: 0.,
            interpolate_rotation_rate: false,
            texture: None,
            cell: [32.; 2],
            grid: None,
            anim_frames: Vec::new(),
            anim_frame_interval: 0.,
            anim_frame_timer: 0.,
            anim_loop: true,
            anim_frame_index: 0,
            initial_scale: [1.; 2],
            final_scale: [1.; 2],
            interpolate_scale: false,
            pingpong_scale: false,
            pingpong_scale_start: 0.,
            pingpong_scale_end: 0.,
            alpha_with_intermediate_point: false,
            initial_alpha: 1.,
            final_alpha: 1.,
            intermediate_alpha: 0.,
            interpolate_alpha: false,
            pingpong_alpha: false,
            alpha_in_time: false,
            pingpong_alpha_start: 0.,
            pingpong_alpha_end: 0.,
            activation_time: 0.,
            initial_rgb: [1.; 3],
            final_rgb: [1.; 3],
            interpolate_rgb: false,
            gravity_vector: [0.; 2],
            use_gravity: false,
            rotate_with_velocity: false,
            texture_compensate_degree: 0.,
            flip_x: false,
            flip_y: false,
            blending_mode: PREMULTIPLIED,
            pulse_scale: false,
            min_scale_for_pulse: [0.; 2],
            pulse_alpha: false,
            min_alpha_for_pulse: 0.,
            pulse_rgb: false,
            min_rgb_for_pulse: [0.; 3],
            pulse_rate: 1,
            pulse_timer: 0,
            rainbow_shift: false,
            shows_avatar: false,
            life_time: 1.,
            world_pos: [0.; 2],
            target_pos: [0.; 2],
            pos_offset: [0.; 2],
            secondary: Secondary::default(),
            is_background_particle: false,
            in_specific_order: false,
            in_screen_space: false,
            is_switch_particle: false,
            num_switch_frames: 0,
            switch_flip_x: false,
            switch_rotation: false,
            offset_anim_frame: false,
            is_beam_particle: false,
            orbit: [1.; 2],
            orbit_period: 2.,
            orbit_scale_variation: 0.3,
            orbit_start: 0.,
            orbit_skew: 0.,
            apply_orbit: false,
            is_homing_missile: false,
            parent_offset: [0.; 2],
            vel_relative_to_emitter: false,
            ang_relative_to_emitter: false,
            scale_relative_to_emitter: false,
            render_alignment: CENTER,
            pivot: [0.; 2],
            curves: Vec::new(),
            animations: Vec::new(),
        }
    }
}

/// The emitter a particle of a numbered kind carries along or leaves when it ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Secondary {
    pub used: bool,
    pub at_end: bool,
    pub kind: u32,
    pub scale: [f32; 2],
    pub play_sound: bool,
    pub start_pos: Option<[f32; 2]>,
    pub target_pos: Option<[f32; 2]>,
    pub variant: Option<i32>,
    pub update_angle: bool,
}
impl Default for Secondary {
    fn default() -> Self {
        Self {
            used: false,
            at_end: false,
            kind: 0,
            scale: [1.; 2],
            play_sound: false,
            start_pos: None,
            target_pos: None,
            variant: None,
            update_angle: false,
        }
    }
}

/// The particle a recipe's own emitter follows, or that ended and left it behind.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Parent {
    pub angle: f32,
    pub variant: i32,
    pub scale: [f32; 2],
}

/// What a particle's settings may depend on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Birth {
    /// Its place in this emission, from 0.
    pub index: i32,
    /// How many particles the emitter has sent out before it.
    pub counter: i32,
    /// Where the emitter is, with its offset.
    pub emitter: [f32; 2],
    /// Its `m_scaleModifier`.
    pub scale: [f32; 2],
    pub parent: Option<Parent>,
}
impl Default for Birth {
    fn default() -> Self {
        Self { index: 0, counter: 0, emitter: [0.; 2], scale: [1.; 2], parent: None }
    }
}

pub type EmitterFn = Box<dyn Fn(&mut EmitterVars, &mut Rand) + Send + Sync>;
pub type ParticleFn = Box<dyn Fn(&mut ParticleSettings, &Birth, &mut Rand) + Send + Sync>;

/// An emitter that is not only a kind number: the original's callbacks around AddEmitter.
pub struct Recipe {
    /// The kind it starts from, or 0 for one described by the closures alone.
    pub kind: u32,
    /// Runs when the emitter starts and on every frame it is held. After the start, the number,
    /// timing, delay and blending of the emissions keep their first values.
    pub emitter: EmitterFn,
    /// Runs for each new particle BEFORE the settings of a numbered kind, which win where both
    /// write (5.63 EmitParticle `140862070`). For kind 0 what it leaves is final.
    pub particle: ParticleFn,
    /// An emitter that follows each living particle.
    pub secondary: Option<Arc<Recipe>>,
    /// One-off emitters where a particle ends.
    pub on_finish: Vec<Arc<Recipe>>,
    /// Without a hold it goes on until it ends by itself instead of stopping.
    pub runs_on: bool,
}
impl Recipe {
    /// A numbered kind without changes.
    pub fn new(kind: u32) -> Self {
        Self {
            kind,
            emitter: Box::new(|_, _| {}),
            particle: Box::new(|_, _, _| {}),
            secondary: None,
            on_finish: Vec::new(),
            runs_on: false,
        }
    }
}
impl std::fmt::Debug for Recipe {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let mut s = f.debug_struct("Recipe");
        s.field("kind", &self.kind).field("secondary", &self.secondary);
        s.field("on_finish", &self.on_finish).field("runs_on", &self.runs_on).finish()
    }
}
