//! Pets an ItemRenderers XML draws: 5.63 `ItemConfigRenderObject::RenderPet` 1402246a0, and
//! `ItemConfigRenderObject::UpdatePet` 140239f40, which moves those of class 38. The three
//! movements are `SetPetWalkRunJump` 140a98040, `SetPetFlyWalk` 140a97920 and `SetPetFlySit`
//! 140a97710; the last was read in 5.43 only. `distanceToPet` is measured between the owner's and
//! the pet's bottom centre (140a959b0).
//!
//! In a pet battle the original draws these pets like all others, from the item's own sheet.
use super::{Owner, Pet, Puff, distance, is_pet, length};
use crate::{
    assets::TextureData,
    avatar::{Camera, Player},
    item_particles::{Context, Runner},
    item_renderer::{self, Copied, FlyWalk, Input, Motion, Play, Renderer},
    items::ItemInfo,
    particle_v2::Outbox,
    particles::toward,
    render::Canvas,
};
use std::collections::HashMap;

/// The file of an item, if it draws the pet.
fn renderer(item: &ItemInfo) -> Option<&'static Renderer> {
    item_renderer::installed(&item.item_renderer).filter(|r| is_pet(item) && r.draws_pet())
}
/// Whether a file leaves the pet to its ordinary sheet. A file that cannot be read might not.
pub(super) fn leaves_pet(item: &ItemInfo) -> bool {
    item.item_renderer.is_empty() || item_renderer::installed(&item.item_renderer).is_some_and(|r| !r.draws_pet())
}

/// What the files ask about the owner. The time and the pet itself come later.
pub(super) fn scene(p: &Player, feet: [f32; 2], shoulder: [f32; 2]) -> Input {
    let seat = &p.extra.seat;
    Input {
        feet,
        center: feet,
        shoulder,
        action: crate::clothing::render::action(p),
        punch: p.pose.interaction.as_ref().filter(|a| !a.build).map(|a| a.target),
        hand_open: p.pose.hand_open,
        speed: p.velocity,
        grounded: p.grounded,
        wet: p.pose.medium.wet,
        owner_left: p.facing_left,
        leash: p.extra.leash_pet != 0,
        battling: p.extra.pet_battle,
        invisible: p.invisible,
        transformed: p.state[0] & 0x10000 != 0,
        sitting: seat.sitting.then_some(seat.item),
        in_bed: seat.sitting && seat.bed,
        worn: p.looks(),
        seeds: [[[255; 4]; 2]; 9],
        skin: [255; 4],
        pants_skin: [255; 4],
        arms: p.pose.angles,
        bob: p.pose.bob,
        gates: crate::clothing::custom::gates(p),
        ..Input::default()
    }
}

/// One pet's file at work.
#[derive(Clone, Debug)]
pub(super) struct File {
    play: Play,
    runner: Runner,
    /// How far the punch under way was at the last update.
    punch: Option<f32>,
    /// The variables text the server sent last.
    known: String,
}
impl File {
    pub(super) fn of(item: &ItemInfo) -> Option<Self> {
        let play = Play::new(renderer(item)?);
        Some(Self { play, runner: Runner::default(), punch: None, known: String::new() })
    }
    /// `OnItemVariablesHasChanged`: `id/name/value` between bars, as for clothes.
    pub(super) fn set_variables(&mut self, text: &str) {
        if self.known == text {
            return;
        }
        self.known = text.to_owned();
        for part in text.split('|') {
            let mut fields = part.splitn(3, '/');
            if let (Some(_), Some(name), Some(value)) = (fields.next(), fields.next(), fields.next()) {
                self.play.set_text(name, value);
            }
        }
    }
    pub(super) fn stop(&mut self, item: u16, out: &mut Outbox) {
        self.runner.stop(key(item), out);
    }
    /// The file's clock, and what the pet leaves in the world.
    pub(super) fn step(&mut self, pet: &mut Pet, owner: &Owner, dt: f32, puffs: &mut Vec<Puff>) {
        let elapsed = owner.punch.map(|p| p.1);
        let before = std::mem::replace(&mut self.punch, elapsed);
        let struck = elapsed.is_some_and(|now| before.is_none_or(|before| now < before));
        let input = Input { dt, struck, ..self.input(pet, owner) };
        let tags = self.play.option(input.action, "OnEquipTag").unwrap_or_default();
        self.play.tags = tags.split('|').filter(|t| !t.is_empty()).map(str::to_owned).collect();
        self.runner.before(&mut self.play, struck);
        let out = self.play.step_pet(&input, pet.pos, pet.rotation, pet.class == 0x26, &mut pet.rand);
        if owner.unseen() {
            return self.stop(pet.item, &mut pet.effects);
        }
        puffs.extend(out.legacy.iter().map(|&(kind, at)| Puff { kind, at, angle: 0., value: 0., value2: 0. }));
        let context = Context {
            own: owner.feet,
            hand: (owner.hand(), owner.dir() * owner.arm),
            speed: owner.speed,
            ms: input.ms,
            ..Context::default()
        };
        self.runner.after(&self.play, &out.emissions, &context, key(pet.item), &mut pet.rand, &mut pet.effects);
    }
    fn input(&self, pet: &Pet, owner: &Owner) -> Input {
        let delayed = self.play.renderer.force_face && pet.face_time <= 0.;
        Input {
            ms: (pet.clock * 1000.) as u64,
            velocity: pet.vel,
            pet_left: if delayed { pet.steps[0].left } else { pet.left },
            distance: distance(owner.feet, pet.pos),
            ..owner.scene.clone()
        }
    }
    /// The second pet comes first and at a fixed distance. `copy` draws the owner in one colour,
    /// with their feet at a place.
    pub(super) fn draw(
        &self,
        pet: &Pet,
        owner: &Owner,
        c: &mut Canvas,
        textures: &HashMap<String, TextureData>,
        camera: &Camera,
        mut copy: impl FnMut(&mut Canvas, [f32; 2], [u8; 4]),
    ) {
        let renderer = self.play.renderer;
        let input = self.input(pet, owner);
        let [dx, dy] = renderer.twin.map(|v| v * owner.dir());
        let twin = pet.twin.map(|_| [pet.pos[0] + dx, pet.pos[1] + dy]);
        for at in twin.into_iter().chain([pet.pos]) {
            let (layers, copies) = self.play.layers(&input, at, pet.rotation);
            for layer in layers {
                layer.draw(c, textures, camera, [255; 4]);
            }
            for one in copies {
                if let Copied::Beside { feet, colour } = one {
                    copy(c, feet, colour);
                }
            }
        }
    }

    /// Moves a pet of class 38.
    pub(super) fn travel(&mut self, pet: &mut Pet, owner: &Owner, dt: f32) {
        if !self.play.moves() {
            return;
        }
        let renderer = self.play.renderer;
        match &renderer.motion {
            Motion::Class => {}
            Motion::WalkRunJump { least, per_pixel } => run(pet, *least, *per_pixel, dt),
            Motion::FlyWalk(way) => self.fly_walk(way, pet, owner, dt),
            Motion::FlySit { speed, offset, fly_time } => {
                if self.play.flight >= *fly_time {
                    sit(pet, owner, *speed, *offset, dt);
                } else {
                    pet.fly(owner, dt);
                }
                if owner.scene.action != 0 {
                    self.play.flight = 0.;
                }
                self.play.flight += dt;
            }
        }
    }
    fn fly_walk(&mut self, way: &FlyWalk, pet: &mut Pet, owner: &Owner, dt: f32) {
        let step = pet.steps[0];
        let dir = owner.dir();
        let flying = self.play.flight > 0.;
        let (mut landing, mut takeoff) = (false, false);
        if flying {
            self.play.flight -= dt;
            landing = self.play.flight < way.landing;
            takeoff = self.play.flight > way.takeoff;
            if landing {
                approach(pet, step.pos, way.landing_speed * dt);
            } else {
                let heel = owner.heel();
                soar(pet, [heel[0] + dir * way.fly_offset[0], heel[1] + way.fly_offset[1] - 40.], way, dt);
            }
        } else {
            let [x, y] = way.walk_offset;
            approach(pet, [step.pos[0] + dir * x, step.pos[1] + y], way.walk_speed * dt);
        }
        if owner.speed[1] > 0.1 {
            self.play.flight = way.duration;
        }
        for (name, value) in [
            ("PetFlyWalk.IsFlying", flying),
            ("PetFlyWalk.IsLanding", landing),
            ("PetFlyWalk.IsTakeoff", takeoff),
            ("PetFlyWalk.IsPunching", owner.punch.is_some()),
            ("PetFlyWalk.IsWalking", !flying && step.speed[0].abs() > 0.1),
        ] {
            self.play.set(name, value);
        }
    }
}
/// Tells the particle systems of a pet from those its item's file starts among the clothes.
fn key(item: u16) -> u16 {
    item | 1 << 15
}

fn approach(pet: &mut Pet, to: [f32; 2], by: f32) {
    for axis in 0..2 {
        toward(&mut pet.pos[axis], to[axis], by);
    }
}
fn run(pet: &mut Pet, least: f32, per_pixel: f32, dt: f32) {
    let step = pet.steps[0];
    let far = distance(step.pos, pet.pos);
    let speed = least.max(far * per_pixel);
    pet.vel = std::array::from_fn(|i| if far > 0. { (step.pos[i] - pet.pos[i]) / far * speed } else { 0. });
    approach(pet, step.pos, speed * dt);
    pet.left = step.left;
}
/// The airborne part of `SetPetFlyWalk`.
fn soar(pet: &mut Pet, goal: [f32; 2], way: &FlyWalk, dt: f32) {
    let far = distance(goal, pet.pos);
    if far > way.warp_distance {
        pet.pos = goal;
    }
    for axis in 0..2 {
        let (aim, by) = if far > 16. { ((goal[axis] - pet.pos[axis]) * 2., way.fly_speed) } else { (0., 5.) };
        toward(&mut pet.vel[axis], aim, by * dt);
        pet.vel[axis] += pet.rand.float(-10., 10.);
    }
    pet.coast(dt);
}
/// `SetPetFlySit` once it has flown long enough.
fn sit(pet: &mut Pet, owner: &Owner, speed: f32, offset: [f32; 2], dt: f32) {
    let to = [owner.feet[0] + owner.dir() * offset[0], owner.feet[1] + offset[1]];
    let delta = [to[0] - pet.pos[0], to[1] - pet.pos[1]];
    approach(pet, to, speed * dt);
    if length(delta) >= 1. {
        pet.vel = delta.map(|v| v * speed);
        pet.left = delta[0] < 0.;
    } else {
        pet.vel = [0.; 2];
        pet.left = owner.left;
    }
}

#[cfg(test)]
#[path = "pet_files_tests.rs"]
mod tests;
