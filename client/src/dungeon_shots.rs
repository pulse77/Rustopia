//! Shots, slashes and hits of dungeons, described by the installed `GameData/WorldRenderers` files.
//!
//! A shot is a `GlobalRenderObject`: a file's particle systems at a place, aimed at another. The
//! server decides what is hurt; the client flies the particles, ends them where they collide and
//! starts the file's hit systems there.
//!
//! Read in 5.63: AddRenderObject `140ab8090` (the values a shot starts with) and
//! UpdateEmitterCallback `140aa1a30` (`useTargetDir`; only particles that damage get a box). The
//! collisions (CollisionSystem::Update `140b58330`, OnParticleCollision `140b58050`), what makes the
//! box (SetupEntityComponentsForParticle) and the lists `OnCreate`, `Update` and `OnHit`
//! (WorldRenderObject `1410144b0`, `141014130`) are 5.43 only, unverified in 5.63.
use crate::{
    avatar::{CollisionQuery, blocked},
    dungeon::Shot,
    emotes::Rand,
    item_particles::{Context, Emitter, Systems},
    item_renderer::{Node, flag, number, numbers, parse, towards, turned},
    items::ItemDatabase,
    npc_renderers::{folder, setting},
    particle_v2::{Birth, Emit, EmitterVars, Field, Outbox, ParticleSettings, Recipe, System},
    world::World,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Arc, OnceLock},
};

/// `CollisionBoxFlag` (names at 5.63 `1415f6148`; values 5.43 only, unverified in 5.63).
const WORLD_TILES: u8 = 2;
const PROJECTILES: u8 = 4;
const PLAYERS: u8 = 8;
const PROJECTILES_ENEMY: u8 = 16;
const ENEMY_NPC: u8 = 32;
/// The owner of the shots' emitters in the effects system. No avatar has this id.
const OWNER: i32 = i32::MIN;
/// The original has room for 512 particles of all kinds.
const MAX_PIECES: usize = 512;
/// Rewrite limits: pieces of one emission, and the longest move between two collision checks.
const MAX_EMISSION: i32 = 32;
const STEP: f32 = 0.033;

/// The bits of some names. An unknown one has none.
pub(crate) fn flags<'a>(names: impl Iterator<Item = &'a str>) -> u8 {
    let bit = |name: &str| match name.trim().trim_matches('"') {
        "WORLD_TILES" => WORLD_TILES,
        "PROJECTILES" => PROJECTILES,
        "PLAYERS" => PLAYERS,
        "PROJECTILES_ENEMY" => PROJECTILES_ENEMY,
        "ENEMY_NPC" => ENEMY_NPC,
        "LAYER_3" => 64,
        "LAYER_4" => 128,
        "ALL" => 255,
        _ => 0,
    };
    names.fold(0, |all, name| all | bit(name))
}

/// The box of a particle that can hit something.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Shape {
    size: [f32; 2],
    /// What it is, and what it meets.
    kind: u8,
    meets: u8,
    /// `destroyOnCollision`: it ends at the first thing it meets.
    destroy: bool,
}
impl Shape {
    fn read(system: &Node) -> Option<Self> {
        let particle = system.child("Particle")?;
        // No damage, no box.
        if setting(particle, "collisionDamageAmount").is_none_or(|t| number(&t) == 0.) {
            return None;
        }
        let list = |name: &str| {
            let set = particle.children.iter().find(|s| s.tag == "Set" && s.get("name") == Some(name));
            set.map_or(0, |s| flags(s.children.iter().map(|c| c.text.as_str())))
        };
        let size = setting(particle, "collisionSize").and_then(|t| numbers::<2>(&t).ok())?;
        Some(Self {
            size: size.map(|v| v.clamp(0., 1024.)),
            kind: list("collisionType"),
            meets: list("collisionFlag"),
            destroy: setting(particle, "destroyOnCollision").is_none_or(|t| flag(&t)),
        })
    }
}

/// One file.
#[derive(Debug, Default)]
pub struct Effect {
    systems: Arc<Systems>,
    /// The box of each system's particles.
    shapes: Vec<Option<Shape>>,
    /// The systems that run at the start, and where something is hit.
    starts: Vec<usize>,
    hits: Vec<usize>,
}
impl Effect {
    pub fn read(xml: &str) -> Result<Self, String> {
        let root = parse(xml)?;
        let data = root.child("Data").ok_or("an effect without data")?;
        let systems = Systems::of(data)?;
        let nodes = data.found("ParticleSystems").into_iter().flat_map(|n| n.found("ParticleSystem"));
        let shapes = nodes.map(Shape::read).collect();
        let stage = |names: &[&str]| -> Vec<usize> {
            let by_itself = |s: &crate::item_particles::Definition| {
                s.update_stage.as_deref().is_some_and(|stage| names.contains(&stage))
            };
            let mut out: Vec<_> = (0..systems.list.len()).filter(|&i| by_itself(&systems.list[i])).collect();
            let rules = root.child("RenderRules").into_iter().flat_map(|r| &r.children);
            for rule in rules.filter(|r| names.contains(&r.tag.as_str())).flat_map(|r| &r.children) {
                let system = rule.get("name").filter(|_| rule.tag == "ParticleSystemUpdate");
                out.extend(system.and_then(|name| systems.find(name)));
            }
            out.sort_unstable();
            out.dedup();
            out
        };
        let (starts, hits) = (stage(&["OnCreate", "Update"]), stage(&["OnHit"]));
        Ok(Self { systems: Arc::new(systems), shapes, starts, hits })
    }
    /// The systems that run from the start, with their places and this frame's values.
    pub fn running(&self, context: &Arc<Context>, rand: &mut Rand) -> Vec<([f32; 2], Arc<Recipe>)> {
        let mut out = Vec::new();
        for &system in &self.starts {
            let emitter = self.systems.emitter(system, context, rand);
            if emitter.active {
                out.push((emitter.at, self.systems.recipe(system, &emitter, false, context, rand)));
            }
        }
        out
    }
}
/// All installed effects by name, read once; empty without an installed game. A file that cannot
/// be read draws nothing.
fn effects() -> &'static BTreeMap<String, Effect> {
    static FILES: OnceLock<BTreeMap<String, Effect>> = OnceLock::new();
    FILES.get_or_init(|| {
        let files = folder("GameData/WorldRenderers");
        files.iter().map(|f| (f.name("name"), Effect::read(&f.text).unwrap_or_default())).collect()
    })
}
pub fn effect(name: &str) -> Option<&'static Effect> {
    effects().get(name)
}
pub fn sheets() -> impl Iterator<Item = &'static str> {
    effects().values().flat_map(|e| e.systems.files()).collect::<BTreeSet<_>>().into_iter()
}

/// Something a shot can hit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Target {
    /// Its middle.
    pub at: [f32; 2],
    pub size: [f32; 2],
    pub kind: u8,
    pub meets: u8,
}
impl Target {
    /// An avatar by its upper left corner (5.43 NetAvatar, unverified in 5.63).
    pub fn player(corner: [f32; 2], size: [f32; 2]) -> Self {
        let at = [0, 1].map(|i| corner[i] + size[i] * 0.5);
        Self { at, size, kind: PLAYERS, meets: PROJECTILES_ENEMY | ENEMY_NPC }
    }
}

/// A flying particle with a box. The effects system draws it; this follows the same path.
#[derive(Debug)]
struct Piece {
    slot: u32,
    shot: u32,
    effect: &'static Effect,
    context: Arc<Context>,
    shape: Shape,
    settings: ParticleSettings,
    at: [f32; 2],
    life: f32,
    /// It may start the hit systems.
    marks: bool,
}
impl Piece {
    /// The path of ParticleV2::Update (5.43 `140fede90`, unverified in 5.63), as far as the files use it.
    fn velocity(&self) -> [f32; 2] {
        let s = &self.settings;
        let share = self.life / s.life_time;
        let curve = s.curves.iter().find(|c| c.field == Field::Velocity);
        let from = curve.map_or(s.initial_velocity, |c| along(&c.keys, share));
        [0, 1].map(|i| {
            let slide = if s.interpolate_velocity { (s.final_velocity[i] - from[i]) * share } else { 0. };
            let fall = if s.use_gravity { s.gravity_vector[i] * self.life } else { 0. };
            from[i] + slide + fall
        })
    }
    /// False when its life is over.
    fn fly(&mut self, dt: f32) -> bool {
        self.life += dt;
        let velocity = self.velocity();
        self.at = [0, 1].map(|i| self.at[i] + velocity[i] * dt);
        self.life < self.settings.life_time
    }
    /// The middle of its box, half the size, and the angle in degrees.
    fn shape(&self) -> ([f32; 2], [f32; 2], f32) {
        let s = &self.settings;
        let angle = if s.rotate_with_velocity {
            towards([0.; 2], self.velocity())
        } else {
            s.initial_angle + s.initial_rotation_rate * self.life
        };
        let half = [0, 1].map(|i| (self.shape.size[i] * s.initial_scale[i].abs() * 0.5).min(1024.));
        // `eAlignment`: which point of the box is the particle's place.
        let side = match s.render_alignment {
            0 | 4 | 6 => half[0],
            3 | 7 | 8 => -half[0],
            _ => 0.,
        };
        let down = match s.render_alignment {
            0 | 3 | 5 => half[1],
            2 | 4 | 7 => -half[1],
            _ => 0.,
        };
        let by = turned([side, down], angle);
        ([self.at[0] + by[0], self.at[1] + by[1]], half, angle)
    }
    fn touches(&self, world: &World, items: &ItemDatabase, targets: &[Target]) -> bool {
        let (middle, half, angle) = self.shape();
        let (sin, cos) = angle.to_radians().sin_cos();
        // Tiles stop only what ends on them. They are tested with the bounds of the turned box.
        if self.shape.destroy && self.shape.meets & WORLD_TILES != 0 {
            let reach = [half[0] * cos.abs() + half[1] * sin.abs(), half[0] * sin.abs() + half[1] * cos.abs()];
            let corner = [middle[0] - reach[0], middle[1] - reach[1]];
            // Nothing moves here, so jump-through, jump-down and one-way tiles never collide.
            let size = reach.map(|v| v * 2.);
            if blocked(world, items, corner, size, [0.; 2], CollisionQuery::Support, None).unwrap_or(false) {
                return true;
            }
        }
        let both = |t: &&Target| t.kind & self.shape.meets != 0 && t.meets & self.shape.kind != 0;
        targets.iter().filter(both).any(|t| {
            // Two boxes are apart when they are apart along one of their sides.
            let way = [t.at[0] - middle[0], t.at[1] - middle[1]];
            [[1., 0.], [0., 1.], [cos, sin], [-sin, cos]].iter().all(|side| {
                let on = |v: [f32; 2]| (v[0] * side[0] + v[1] * side[1]).abs();
                let own = half[0] * on([cos, sin]) + half[1] * on([-sin, cos]);
                let other = (t.size[0] * side[0].abs() + t.size[1] * side[1].abs()) * 0.5;
                on(way) < own + other
            })
        })
    }
}
/// Straight lines between the keys.
fn along(keys: &[(f32, [f32; 4])], time: f32) -> [f32; 2] {
    let next = keys.iter().position(|k| k.0 >= time).unwrap_or(keys.len().saturating_sub(1));
    let (Some(a), Some(b)) = (keys.get(next.saturating_sub(1)), keys.get(next)) else { return [0.; 2] };
    let share = if b.0 > a.0 { ((time - a.0) / (b.0 - a.0)).clamp(0., 1.) } else { 1. };
    [0, 1].map(|i| a.1[i] + (b.1[i] - a.1[i]) * share)
}

/// Every shot in the world.
#[derive(Debug, Default)]
pub struct Shots {
    pieces: Vec<Piece>,
    next_slot: u32,
    next_shot: u32,
    outbox: Outbox,
    /// Pieces whose picture ends at once.
    gone: Vec<u32>,
    rand: Rand,
}
impl Shots {
    /// Shots from the server. Those of the local player were shown when they were fired, so the
    /// original passes over them (`140ab8090`). An unknown number draws nothing.
    pub fn receive(&mut self, shots: &[Shot], local: Option<i32>, find: impl Fn(u8) -> Option<&'static Effect>) {
        for shot in shots.iter().filter(|s| local != Some(s.parent.into())) {
            if let Some(effect) = find(shot.kind) {
                self.start(effect, shot);
            }
        }
    }
    pub fn start(&mut self, effect: &'static Effect, shot: &Shot) {
        let [from, to] = [shot.from, shot.to].map(|p| p.map(f32::from));
        let way = [to[0] - from[0], to[1] - from[1]];
        let length = way[0].hypot(way[1]);
        let aim = way.map(|v| if length > 0. { v / length } else { 0. });
        let context = Arc::new(Context { at: from, own: from, left: shot.left, target: to, aim, ..Context::default() });
        // The seed makes repeats alike. It does not give the numbers the original would draw.
        let mut rand = Rand::seeded(shot.seed.into());
        self.next_shot = self.next_shot.wrapping_add(1);
        for &system in &effect.starts {
            let emitter = effect.systems.emitter(system, &context, &mut rand);
            // Marks of weapons on tiles run until they are stopped; a shot has nobody to do that.
            if !emitter.active || emitter.vars.on("infLifeTime") && !emitter.vars.on("checkParticleNumToEmit") {
                continue;
            }
            let recipe = effect.systems.recipe(system, &emitter, false, &context, &mut rand);
            let emit = Emit { target: to, facing_left: shot.left, ..Emit::new(0, emitter.at) };
            match effect.shapes[system] {
                Some(shape) => self.launch(effect, shape, &context, &emitter, &recipe, emit, &mut rand),
                None => self.outbox.emit_recipe(&recipe, emit),
            }
        }
    }
    /// The files send out everything that can hit in one emission. Each particle becomes an emitter
    /// of its own, so that it can be ended alone, with values drawn here, so that its path is known.
    #[allow(clippy::too_many_arguments)]
    fn launch(
        &mut self,
        effect: &'static Effect,
        shape: Shape,
        context: &Arc<Context>,
        emitter: &Emitter,
        recipe: &Recipe,
        emit: Emit,
        rand: &mut Rand,
    ) {
        for index in 0..(emitter.vars.get("particlesPerEmission") as i32).clamp(0, MAX_EMISSION) {
            if self.pieces.len() >= MAX_PIECES {
                return;
            }
            let mut settings = ParticleSettings::default();
            let birth = Birth { index, counter: index, emitter: emitter.at, ..Birth::default() };
            (recipe.particle)(&mut settings, &birth, rand);
            if !(settings.life_time > 0. && settings.world_pos.iter().all(|v| v.is_finite())) {
                continue;
            }
            let drawn = settings.clone();
            let one = Arc::new(Recipe {
                kind: 0,
                emitter: Box::new(|out: &mut EmitterVars, _: &mut Rand| {
                    (out.particles_per_emission, out.particles_to_emit) = (1, 1);
                }),
                particle: Box::new(move |out: &mut ParticleSettings, _: &Birth, _: &mut Rand| *out = drawn.clone()),
                secondary: recipe.secondary.clone(),
                on_finish: recipe.on_finish.clone(),
                runs_on: true,
            });
            let slot = self.next_slot;
            self.next_slot = self.next_slot.wrapping_add(1);
            self.outbox.hold_recipe(slot, &one, Emit { single: true, ..emit });
            self.pieces.push(Piece {
                slot,
                shot: self.next_shot,
                effect,
                context: context.clone(),
                shape,
                at: settings.world_pos,
                settings,
                life: 0.,
                marks: true,
            });
        }
    }
    /// Moves everything on and ends what hit something.
    pub fn advance(&mut self, seconds: f32, world: &World, items: &ItemDatabase, targets: &[Target]) {
        let mut left = seconds.clamp(0., 1.);
        while left > 0. && !self.pieces.is_empty() {
            let dt = left.min(STEP);
            left -= dt;
            let (mut hits, mut spent) = (Vec::new(), Vec::new());
            self.pieces.retain_mut(|piece| {
                if !piece.fly(dt) {
                    return false;
                }
                if !piece.touches(world, items, targets) {
                    return true;
                }
                if piece.marks {
                    hits.push((piece.effect, piece.context.clone(), piece.at));
                }
                // A slash goes on. The original marks what it touches again and again; here once.
                piece.marks = false;
                if piece.shape.destroy {
                    self.gone.push(piece.slot);
                    spent.push(piece.shot);
                }
                !piece.shape.destroy
            });
            // The first piece that ends takes the shot's object along: the others end without a mark.
            for piece in self.pieces.iter_mut().filter(|p| spent.contains(&p.shot)) {
                piece.marks = false;
            }
            for (effect, context, at) in hits {
                self.hit(effect, &context, at);
            }
        }
    }
    fn hit(&mut self, effect: &Effect, context: &Context, at: [f32; 2]) {
        let context = Arc::new(Context { at, own: at, ..context.clone() });
        for &system in &effect.hits {
            let emitter = effect.systems.emitter(system, &context, &mut self.rand);
            if emitter.active {
                let recipe = effect.systems.recipe(system, &emitter, false, &context, &mut self.rand);
                let emit = Emit { target: context.target, facing_left: context.left, ..Emit::new(0, emitter.at) };
                self.outbox.emit_recipe(&recipe, emit);
            }
        }
    }
    /// Hands the new emitters to the effects system and takes the ended ones out.
    pub fn show(&mut self, system: &mut System) {
        system.collect(OWNER, &mut self.outbox);
        for slot in self.gone.drain(..) {
            system.remove((OWNER, slot));
        }
    }
}

#[cfg(test)]
#[path = "dungeon_shots_tests.rs"]
mod tests;
