// SPDX-License-Identifier: MIT
//! The original's newer effects system, ParticleSystemV2: emitters that send out particles.
//!
//! Callers describe an emitter with [`Emit`]. A one-off effect goes through [`Outbox::emit`] or
//! [`System::add`]. An effect that lasts as long as something is worn or running goes through
//! [`Outbox::hold`] or [`System::hold`] on every update; when a frame passes without the call, the
//! emitter stops and its living particles finish. Research: `docs/research/parked-particle-v2.md`.
pub mod settings;

pub use settings::{Birth, Curve, EmitterVars, Field, Parent, ParticleSettings, Recipe};

use crate::{assets::TextureData, avatar::Camera, render::Canvas};
use std::{borrow::Borrow, collections::HashMap, sync::Arc};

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
    Behind,
    Front,
}

#[derive(Clone, Debug, Default)]
pub struct System {
    /// Sounds started since the session last took them, with their world position.
    pub sounds: Vec<(&'static str, [f32; 2])>,
}
impl System {
    /// AddEmitter. False when the kind is unknown or the system is full.
    pub fn add(&mut self, _emit: Emit) -> bool {
        false
    }
    /// Keeps one emitter running for this frame, starting it when `key` has none.
    pub fn hold(&mut self, _key: Key, _emit: Emit) {}
    /// Like `add`, with an emitter described by a recipe. `emit.kind` does not matter.
    pub fn add_recipe(&mut self, _recipe: impl Borrow<Arc<Recipe>>, _emit: Emit) -> bool {
        false
    }
    /// Like `hold`. The recipe given last is the one in use, so it may be a new one every frame.
    pub fn hold_recipe(&mut self, _key: Key, _recipe: impl Borrow<Arc<Recipe>>, _emit: Emit) {}
    /// Stops an emitter, also one that runs on. Its living particles finish.
    pub fn stop(&mut self, _key: Key) {}
    /// Drops an emitter and every particle it sent out at once.
    pub fn remove(&mut self, _key: Key) {}
    /// Stops every emitter of an avatar that left.
    pub fn leave(&mut self, _net_id: i32) {}
    /// Takes over what an avatar asked for.
    pub fn collect(&mut self, net_id: i32, outbox: &mut Outbox) {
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
                Order::Hold(slot, recipe, emit) => self.hold_recipe((net_id, slot), &recipe, emit),
                Order::Stop(slot) => self.stop((net_id, slot)),
            }
        }
    }
    /// One frame. Emitters that were not held since the last call stop here.
    pub fn advance(&mut self, _dt: f32) {}
    pub fn clear(&mut self) {
        *self = Self::default();
    }
    pub fn draw(&self, _canvas: &mut Canvas, _textures: &HashMap<String, TextureData>, _camera: &Camera, _layer: Layer) {}
}
