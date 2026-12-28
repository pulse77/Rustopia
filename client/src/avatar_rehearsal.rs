//! Trying moves out before making them. A [`Rehearsal`] is a copy of the local avatar that
//! runs the ordinary controller, [`Player::step`], without looks or sounds. It can go back to
//! any earlier [`MoveState`], so a route planner can try many moves from one place.
use super::{DoubleTap, Input, Player, controls, swimming};
use crate::items::ItemDatabase;
use crate::world::World;
use std::time::Duration;

/// Everything about an avatar that decides how it moves next. What the server grants, the
/// clothes and the menu settings are not part of it: they stay the same during a rehearsal.
#[derive(Clone, Copy, Debug)]
pub struct MoveState {
    pub position: [f32; 2],
    pub velocity: [f32; 2],
    pub remainder: [f32; 2],
    pub grounded: bool,
    pub facing_left: bool,
    pub jump_held: bool,
    dead: bool,
    frozen: bool,
    freeze_state: u8,
    air_jump: bool,
    bonus_jumps: u8,
    drop_jump_ready: bool,
    drop_jump_falling: bool,
    jump_dropped: bool,
    jump_charge: f32,
    hurt_control: bool,
    wall_hang: bool,
    footing: swimming::Footing,
    slingshot: Option<f32>,
    jelly: f32,
    shown_fall: f32,
    belt_time: f32,
    dash: DoubleTap,
    pub clock_ms: u64,
    keys_held: [bool; 2],
    key_pressed_at: [u64; 2],
    key_released: [bool; 2],
}

impl MoveState {
    /// The parts that change what the same keys do, apart from position and speed.
    pub fn mode(&self) -> u32 {
        [
            self.grounded,
            self.jump_held,
            self.jump_dropped,
            self.air_jump,
            self.drop_jump_ready,
            self.drop_jump_falling,
            self.hurt_control,
            self.wall_hang,
            self.footing.slick,
            self.footing.sticky,
            self.slingshot.is_some(),
            self.dash.busy(),
        ]
        .into_iter()
        .fold(0, |bits, on| bits << 1 | u32::from(on))
            | ((self.jump_charge * 8.) as u32 & 0xf) << 16
            | u32::from(self.bonus_jumps.min(3)) << 20
    }
    /// Whether the avatar stands still when no key is pressed. On ice it never stops for good,
    /// so a speed that takes many seconds to get anywhere counts as standing.
    pub fn resting(&self) -> bool {
        let slow = if self.footing.slick { 4. } else { 0. };
        self.grounded && !self.wall_hang && self.velocity[1] == 0. && self.velocity[0].abs() <= slow
    }
    /// Nothing about the avatar changes while it stands here with no key pressed.
    pub fn calm(&self) -> bool {
        self.resting() && self.velocity == [0.; 2] && !self.dash.busy()
    }
    /// The last update changed nothing, so the same keys will not change anything either.
    pub fn stuck_since(&self, before: &MoveState) -> bool {
        let moving = |s: &MoveState| [s.position, s.velocity, s.remainder];
        // A board sinks after a while.
        moving(self) == moving(before) && self.mode() == before.mode() && !self.footing.floating()
    }
    /// Whether the jump key is down and counts: after a bumper it has to be pressed again.
    pub fn holding(&self) -> bool {
        self.jump_held && !self.jump_dropped
    }
    /// Air jumps of every kind that are left; `u8::MAX` means no limit.
    pub fn air_jumps(&self) -> u8 {
        self.bonus_jumps.saturating_add(u8::from(self.air_jump || self.drop_jump_ready))
    }
}

/// Facts about the whole map that the controller looks up on every update.
#[derive(Clone, Copy, Debug)]
pub(super) struct Surroundings {
    pub wells: bool,
    pub antigravity: bool,
    pub stompers: bool,
}

/// It throws an avatar that falls fast enough into it back up; `Session::walk_in_contact`.
const STEAM_STOMPER: u16 = 3270;

impl Surroundings {
    pub fn of(world: &World) -> Self {
        Self {
            wells: world.tiles.iter().any(|t| t.foreground == super::GRAVITY_WELL && t.flags & 0x40 != 0),
            antigravity: crate::jammers::antigravity_on(world),
            stompers: world.tiles.iter().any(|t| t.foreground == STEAM_STOMPER),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Fine,
    /// Something hurt the avatar and threw it back.
    Hurt,
    Dead,
}

pub struct Rehearsal {
    body: Player,
}

impl Rehearsal {
    /// A copy of `player`. The tiles of `world` must stay as they are while it is used.
    pub fn new(player: &Player, world: &World) -> Self {
        let mut body = player.clone();
        body.rehearsal = Some(Surroundings::of(world));
        body.script = None;
        body.controls.fly = None;
        body.controls.steer = None;
        body.down_key = false;
        Self { body }
    }
    pub fn body(&self) -> &Player {
        &self.body
    }
    pub fn move_state(&self) -> MoveState {
        self.body.move_state()
    }
    pub fn go_back(&mut self, m: &MoveState) {
        let p = &mut self.body;
        p.position = m.position;
        p.velocity = m.velocity;
        p.remainder = m.remainder;
        p.grounded = m.grounded;
        p.facing_left = m.facing_left;
        p.jump_held = m.jump_held;
        p.dead = m.dead;
        p.frozen = m.frozen;
        p.freeze_state = m.freeze_state;
        p.air_jump = m.air_jump;
        p.bonus_jumps = m.bonus_jumps;
        p.drop_jump_ready = m.drop_jump_ready;
        p.drop_jump_falling = m.drop_jump_falling;
        p.jump_dropped = m.jump_dropped;
        p.jump_charge = m.jump_charge;
        p.hurt_control = m.hurt_control;
        p.wall_hang = m.wall_hang;
        p.footing = m.footing;
        p.slingshot = m.slingshot;
        p.jelly = m.jelly;
        p.shown_fall = m.shown_fall;
        p.belt_time = m.belt_time;
        p.dash = m.dash;
        p.clock_ms = m.clock_ms;
        p.keys_held = m.keys_held;
        p.key_pressed_at = m.key_pressed_at;
        p.key_released = m.key_released;
    }
    /// Downward pull in open air. Zero if the avatar can keep rising: in another gravity, as a
    /// ghost, or near a machine that pulls it up.
    fn gravity(&self, world: &World) -> f32 {
        let p = &self.body;
        let pulled = p.rehearsal.is_some_and(|s| s.wells || s.antigravity);
        if pulled || p.state[0] & 1 != 0 || p.controls.noclip {
            return 0.;
        }
        (p.pace()[1] * p.controls.tuning.gravity_scale * self.mars(world)).max(0.)
    }
    fn mars(&self, world: &World) -> f32 {
        if crate::world_view::active_weather(world) == 7 { self.body.controls.tuning.mars_scale.min(1.) } else { 1. }
    }
    /// How high `speed` upwards takes the avatar in open air, at most. The first update of a
    /// jump moves at full speed.
    pub fn rise(&self, speed: f32, world: &World, dt: f32) -> f32 {
        let gravity = self.gravity(world);
        if gravity > 0. { speed * speed / (2. * gravity) + speed * dt } else { f32::INFINITY }
    }
    /// How high being hurt throws the avatar, with the jump key held or not.
    pub fn hurt_rise(&self, world: &World, dt: f32) -> f32 {
        let (tuning, gravity) = (&self.body.controls.tuning, self.gravity(world));
        let extra = tuning.hurt_gravity.min(tuning.release_gravity).max(0.) * self.mars(world);
        let lift = tuning.knockback_lift;
        if gravity > 0. { lift * lift / (2. * (gravity + extra)) + lift * dt } else { f32::INFINITY }
    }
    /// How high the fastest fall onto a jelly throws the avatar.
    pub fn jelly_rise(&self, world: &World, dt: f32) -> f32 {
        let tuning = &self.body.controls.tuning;
        let jelly = (tuning.fall_limit / 400.).powi(2);
        self.thrown(tuning.spring_speed * (1.5 * jelly).max(0.67), jelly, world, dt)
    }
    /// A jelly cancels gravity for the first few updates of the rise.
    fn thrown(&self, speed: f32, jelly: f32, world: &World, dt: f32) -> f32 {
        self.rise(speed + 2.3 * jelly * self.gravity(world) * dt, world, dt)
    }
    /// How much higher the avatar gets from `m` without another jump.
    pub fn rise_from(&self, m: &MoveState, world: &World, dt: f32) -> f32 {
        self.thrown((-m.velocity[1]).max(0.), m.jelly, world, dt)
    }
    /// Upward speed of the best jump off the ground.
    pub fn jump_speed(&self) -> f32 {
        self.body.controls.tuning.jump_speed * if self.body.charge_jump { 1.25 } else { 1. }
    }
    /// Air jumps that every landing gives.
    pub fn granted_air_jumps(&self) -> u8 {
        let p = &self.body;
        p.controls.air_jumps.saturating_add(u8::from(p.state[0] & 2 != 0)).saturating_add(u8::from(p.drop_jump))
    }
    /// Whether pressing jump now does something.
    pub fn can_jump(&self, world: &World) -> bool {
        let p = &self.body;
        p.grounded || p.state[0] & 1 != 0 || self.move_state().air_jumps() > 0 || self.swims(world)
    }
    /// The middle of the avatar is where it can jump again and again without a floor.
    pub fn swims(&self, world: &World) -> bool {
        let p = &self.body;
        p.rehearsal.is_some_and(|s| s.antigravity)
            || swimming::center_tile(world, p).is_some_and(|t| {
                t.flags & crate::tile_visuals::WATER != 0 && !p.controls.surfaces.ignore_water
                    || matches!(t.foreground, 0x1f10 | 0x1a5c)
            })
    }
    /// Whether holding the jump key does something besides a higher jump.
    pub fn holds_jump(&self) -> bool {
        let p = &self.body;
        p.charge_jump
            || p.state[0] & 1 != 0
            || p.controls.noclip
            || p.state[1] & (1 << 18) != 0
            || swimming::glides(&p.clothing)
            || p.clothing[0] == swimming::LEAF_PROPELLER
    }
    /// Something worn keeps the avatar running, so it never stands still.
    pub fn runs_on(&self) -> bool {
        self.body.clothing[4] == super::AUTORUN_FACE || self.body.clothing[3] == super::AUTORUN_FEET
    }
    /// Being hurt does not throw the avatar back, but the server hears of it.
    pub fn absorbs(&self) -> bool {
        self.body.controls.contact.hurt == controls::HurtResponse::Absorb
    }
    pub fn climbs(&self, items: &ItemDatabase) -> bool {
        swimming::climbs(items, &self.body.clothing, self.body.state[1])
    }
    /// What touching a dangerous tile does to this avatar.
    pub fn suffers(&self, danger: super::Danger) -> super::Danger {
        let (contact, state) = (self.body.controls.contact, self.body.state[0]);
        let harmless = self.body.controls.noclip
            || state & 1 != 0
            || match danger {
                super::Danger::Lethal => !contact.lethal || state & (1 << 10) != 0,
                super::Danger::Hurt => contact.hurt == controls::HurtResponse::Ignore || state & (1 << 9) != 0,
                super::Danger::Bounce => !contact.springs && !contact.bumpers,
                super::Danger::None => true,
            };
        if harmless { super::Danger::None } else { danger }
    }
    /// Runs one update of `dt` seconds.
    pub fn step(&mut self, input: Input, world: &World, items: &ItemDatabase, dt: f32) -> Outcome {
        let p = &mut self.body;
        p.hurt_flash = 0.;
        p.springs.clear();
        p.v2 = Default::default();
        if p.step(input, world, items, dt, Duration::ZERO).is_err() || p.dead {
            return Outcome::Dead;
        }
        let stomped = p.rehearsal.is_some_and(|s| s.stompers) && p.velocity[1] > 300.;
        if stomped
            && swimming::center_tile(world, p).is_some_and(|t| t.foreground == STEAM_STOMPER && t.damage.amount == 0)
        {
            p.velocity[1] = -225.;
        }
        if p.hurt_flash > 0. { Outcome::Hurt } else { Outcome::Fine }
    }
}

impl Player {
    pub fn move_state(&self) -> MoveState {
        MoveState {
            position: self.position,
            velocity: self.velocity,
            remainder: self.remainder,
            grounded: self.grounded,
            facing_left: self.facing_left,
            jump_held: self.jump_held,
            dead: self.dead,
            frozen: self.frozen,
            freeze_state: self.freeze_state,
            air_jump: self.air_jump,
            bonus_jumps: self.bonus_jumps,
            drop_jump_ready: self.drop_jump_ready,
            drop_jump_falling: self.drop_jump_falling,
            jump_dropped: self.jump_dropped,
            jump_charge: self.jump_charge,
            hurt_control: self.hurt_control,
            wall_hang: self.wall_hang,
            footing: self.footing,
            slingshot: self.slingshot,
            jelly: self.jelly,
            shown_fall: self.shown_fall,
            belt_time: self.belt_time,
            dash: self.dash,
            clock_ms: self.clock_ms,
            keys_held: self.keys_held,
            key_pressed_at: self.key_pressed_at,
            key_released: self.key_released,
        }
    }
}
