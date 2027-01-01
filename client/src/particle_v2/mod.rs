// SPDX-License-Identifier: MIT
//! The original's newer effects system, ParticleSystemV2: emitters that send out particles.
//!
//! Callers describe an emitter with [`Emit`]. A one-off effect goes through [`Outbox::emit`] or
//! [`System::add`]. An effect that lasts as long as something is worn or running goes through
//! [`Outbox::hold`] or [`System::hold`] on every update; when a frame passes without the call, the
//! emitter stops and its living particles finish. Research: `docs/research/parked-particle-v2.md`.
mod engine;
pub mod settings;
mod table;

pub use engine::System;
pub use settings::{Birth, Curve, EmitterVars, Field, Parent, ParticleSettings, Recipe};

use std::{borrow::Borrow, sync::Arc};

/// `ParticleEmitterVars`: what a caller hands to AddEmitter (5.63 `1409d1650`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Emit {
    /// Emitter kind, 1 to 0x71a.
    pub kind: u32,
    /// World position in pixels, and the offset added to it.
    pub at: [f32; 2],
    pub offset: [f32; 2],
    /// Degrees.
    pub angle: f32,
    /// Where homing kinds fly to, in world pixels.
    pub target: [f32; 2],
    pub scale: f32,
    pub variant: i32,
    pub tint: [f32; 3],
    /// Seconds before the first emission.
    pub delay: f32,
    /// Kinds with a sound of their own play it only when this is set.
    pub sound: bool,
    /// The avatar the emitter belongs to, or 0.
    pub net_id: i32,
    pub facing_left: bool,
    /// Drawn behind the avatars instead of over them.
    pub behind: bool,
    /// `m_particlesFrames`: the cell of kinds whose picture the caller chooses. `None` keeps the
    /// kind's own.
    pub frames: Option<[i32; 2]>,
    /// `m_bToggleValue` before the first particle, which already sees the opposite.
    pub toggle: bool,
    /// Sends out one emission at once, whatever the kind's number and timing, and is over.
    pub single: bool,
    /// It was sent once, but what is fixed to it moves with its avatar. `at` is then the middle of
    /// the avatar's feet.
    pub rides: bool,
    /// Held without sending anything (`m_CheckParticleNumToEmit` with nothing left to emit): what
    /// flies already stays with its emitter. Nothing is started for it.
    pub paused: bool,
    /// Held as long as it runs by itself, but not started (again): `OnPunchStart` toggles an
    /// emitter on, and `UpdatePunch` only moves it.
    pub runs_on: bool,
    /// Not started while the avatar's last one of this kind still runs: `ToggleEmitter` with a
    /// handle that is alive. A quick next punch then sends out nothing new.
    pub waits: bool,
}
impl Emit {
    pub fn new(kind: u32, at: [f32; 2]) -> Self {
        Self {
            kind,
            at,
            offset: [0.; 2],
            angle: 0.,
            target: [0.; 2],
            scale: 1.,
            variant: 0,
            tint: [1.; 3],
            delay: 0.,
            sound: false,
            net_id: 0,
            facing_left: false,
            behind: false,
            frames: None,
            toggle: false,
            single: false,
            rides: false,
            paused: false,
            runs_on: false,
            waits: false,
        }
    }
}

/// Which avatar and which of its effects a held emitter is: `(net id, slot)`. A slot is any
/// number the caller chooses; use the item id times 16 plus a small index.
pub type Key = (i32, u32);

/// A call that carries a recipe. Their order matters: a stop may follow a hold.
#[derive(Clone, Debug)]
pub enum Order {
    Emit(Arc<Recipe>, Emit),
    Hold(u32, Arc<Recipe>, Emit),
    Stop(u32),
}

/// What one avatar asks for during its update. The session hands it to the [`System`].
#[derive(Clone, Debug, Default)]
pub struct Outbox {
    pub once: Vec<Emit>,
    pub held: Vec<(u32, Emit)>,
    orders: Vec<Order>,
    /// The middle of the avatar's feet now, for what rides with it.
    pub feet: Option<[f32; 2]>,
}
impl Outbox {
    pub fn emit(&mut self, emit: Emit) {
        self.once.push(emit);
    }
    /// Keeps the emitter in `slot` running for this frame, with these values.
    pub fn hold(&mut self, slot: u32, emit: Emit) {
        self.held.push((slot, emit));
    }
    /// See [`System::add_recipe`].
    pub fn emit_recipe(&mut self, recipe: impl Borrow<Arc<Recipe>>, emit: Emit) {
        let recipe: &Arc<Recipe> = recipe.borrow();
        self.orders.push(Order::Emit(recipe.clone(), emit));
    }
    /// See [`System::hold_recipe`].
    pub fn hold_recipe(&mut self, slot: u32, recipe: impl Borrow<Arc<Recipe>>, emit: Emit) {
        let recipe: &Arc<Recipe> = recipe.borrow();
        self.orders.push(Order::Hold(slot, recipe.clone(), emit));
    }
    /// See [`System::stop`].
    pub fn stop(&mut self, slot: u32) {
        self.orders.push(Order::Stop(slot));
    }
    /// The recipe calls and stops so far.
    pub fn orders(&self) -> &[Order] {
        &self.orders
    }
    /// Adds what another outbox collected, after the own calls.
    pub fn append(&mut self, mut other: Outbox) {
        self.once.append(&mut other.once);
        self.held.append(&mut other.held);
        self.orders.append(&mut other.orders);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    /// `isBackgroundParticle`: over the background tiles and under every shadow and block
    /// (`ParticleSystem::RenderBackground`, 5.43 140fea160).
    Under,
    Behind,
    Front,
    /// Over water, fire and the dark: only `ON_WATER` (5.43 WR.c:10872).
    Above,
}

