//! Worn pets: 5.63 `PetRenderData::Setup` 14043fa40, `PetRenderData::Update` 140440620 and
//! `PetRenderer::RenderAPet` 1404056a0. The movement of each class and the frame rules come from
//! the 5.43 bodies; `Update`'s own logic and `RenderAPet`'s constants were compared with 5.63.
//! Pets with a render object of their own (`OWN_RENDERER`) are drawn by `pet_objects` and
//! `pet_sprites`, or by `pet_own` where the object remembers something, pets described by an ItemRenderers XML by `pet_files`,
//! and silkworms by `pet_silkworm`. Fighting pets move in `pet_battle`. Pets still left out are
//! listed in docs/research/parked-pets.md.
use crate::{
    assets::TextureData,
    avatar::{Camera, Player},
    avatar_animation::AnimationState,
    emotes::{Emote, Mood, Rand},
    item_renderer::Input,
    items::{ItemDatabase, ItemInfo},
    particle_v2::Outbox,
    particles::toward,
    render::{Canvas, Rect},
};
use std::{collections::HashMap, time::Duration};

const STEPS: usize = 20;
const STEP_TIME: f32 = 0.016666668;
pub const DRAGON_BODY: &str = "game/ld_back.rttex";
pub const DRAGON_WINGS: &str = "game/ld_parts.rttex";
/// Rayman's Fist shows no pet while OnFlagMay2019 bit 4 is set.
const RAYMANS_FIST: u16 = 0x1568;
/// The class of silkworm pets.
const SILKWORM: u8 = 0x15;
/// Two pets that vanish at their owner's heel.
const HEELED: [u16; 2] = [0x2d94, 0x360a];
/// The hat that shows every pet twice.
const TWIN_HAT: u16 = 0x1cde;

/// Items whose AvatarRenderObject draws the pet itself (5.43 classes with a `RenderPet`). Those
/// that neither `sprites` nor `own` knows stay undrawn.
const OWN_RENDERER: &[u16] = &[
    6756, 7142, 7192, 7384, 7648, 7748, 7754, 8360, 8374, 9654, 10064, 10128, 10288, 10506, 10618, 10686, 10778, 10994, 10996, 10998, 11000, 11078,
    11080, 11082, 11142, 11284, 11354, 11460, 11534, 11562, 11704, 11706, 11764, 11788, 11990, 12178, 12180,
    12232, 12280, 12282, 12284, 12286, 12288, 12290, 12304, 12350, 12372, 12382, 12416, 12640, 12656, 12850,
    12876, 13066, 13116, 13118, 13168, 13220, 13326, 13374, 13402, 13426, 13496, 13686, 14240, 14266, 14292,
    14342, 14960,
];

/// `Setup`: PET, PETANIM and PETCOLORED items are pets.
fn is_pet(item: &ItemInfo) -> bool {
    matches!(item.visual_effect, 6 | 7 | 38)
}
/// The sheet an item names, whoever draws it.
fn named_sheet(item: &ItemInfo) -> Option<&str> {
    std::str::from_utf8(&item.extra_file).ok().filter(|f| is_pet(item) && f.ends_with(".rttex"))
}
/// The 32x32 sheet of a pet this module draws.
pub fn sheet(item: &ItemInfo) -> Option<&str> {
    let own = OWN_RENDERER.contains(&(item.id as u16)) || !files::leaves_pet(item);
    named_sheet(item).filter(|_| !own)
}
/// The sheet of a pet in a battle, where neither render objects nor files draw (5.43
/// `ClientPetBattle` calls `PetRenderer::Render` itself).
pub(crate) fn battle_sheet(item: &ItemInfo) -> Option<&str> {
    if item.audio_volume as u8 == SILKWORM { Some(silkworm::SHEET) } else { named_sheet(item) }
}
/// The sheets `load_item` fetches with a pet item.
pub fn textures(item: &ItemInfo) -> impl Iterator<Item = &str> {
    let (pet, class) = (is_pet(item), item.audio_volume as u8);
    let dragon = sheet(item).is_some() && item.audio_volume == 9;
    let battle = pet.then(|| crate::pet_battle::def(item.id as u16)?.animation.as_ref()).flatten();
    let own = sprites::sheet(item.id as u16).0.filter(|_| pet);
    named_sheet(item).into_iter().chain([DRAGON_BODY, DRAGON_WINGS].into_iter().filter(move |_| dragon))
        .chain((pet && class == SILKWORM).then_some(silkworm::SHEET))
        .chain(own)
        .chain(own::sheet(item.id as u16).filter(|_| pet))
        .chain(battle.map(|a| a.file.as_str()))
}

/// What a pet reads from the avatar it follows.
#[derive(Clone, Debug, Default)]
pub struct Owner {
    /// Bottom centre, `m_pos`.
    pub feet: [f32; 2],
    pub size: [f32; 2],
    pub speed: [f32; 2],
    pub left: bool,
    pub grounded: bool,
    pub dead: bool,
    /// Actions 0 and 14: standing or asleep.
    pub resting: bool,
    pub asleep: bool,
    pub dancing: bool,
    /// Punch target and `animTimer`.
    pub punch: Option<([f32; 2], f32)>,
    pub punch_type: u8,
    /// `arm2Angle`, degrees.
    pub arm: f32,
    pub clothing: [u16; 9],
    pub hidden: bool,
    /// The battle pet a Battle Leash shows, and whether the pets are off fighting.
    pub leash_pet: u16,
    pub battling: bool,
    /// OnFlagMay2019 bit 4.
    pub no_fist_pet: bool,
    /// The tenth clothing value.
    pub ances: u16,
    /// The spot of the chair or bed sat on.
    pub chair: Option<[f32; 2]>,
    pub talking: bool,
    pub disguised: bool,
    /// Action 9.
    pub building: bool,
    /// Actions 13 and 33.
    pub dance: bool,
    pub on_bed: bool,
    /// The seat sat on, or 0.
    pub seat: u16,
    /// OnFlagMay2019 bit 12: the owner looks like their pet.
    pub is_pet: bool,
    /// `OnMinokawaWings`.
    pub minokawa: i32,
    pub(crate) wolf: crate::clothing::mask_punches::Wolf,
    /// The same for pets with a file.
    pub(crate) scene: Input,
}
impl Owner {
    pub fn of(p: &Player, no_fist_pet: bool) -> Self {
        let emote = p.pose.emote();
        let punch = p.pose.interaction.as_ref().filter(|a| !a.build).map(|a| (a.target, a.elapsed));
        let feet = [p.position[0] + p.size[0] * 0.5, p.position[1] + p.size[1]];
        let mut owner = Self {
            feet,
            size: p.size,
            speed: p.velocity,
            left: p.facing_left,
            grounded: p.grounded,
            dead: p.dead,
            resting: !p.dead
                && p.pose.interaction.is_none()
                && (p.pose.state == AnimationState::Idle || emote == Some(Emote::Sleep)),
            asleep: emote == Some(Emote::Sleep),
            // Mask 0xa8042a000 of UpdatePartyClown; actions 0x16 and 0x1f are not identified.
            dancing: matches!(emote, Some(Emote::Dance | Emote::Yes | Emote::Cheer | Emote::Floss | Emote::March)),
            punch,
            // What the punch turned out to be, once it has begun.
            punch_type: p.pose.interaction.as_ref().filter(|a| a.begun).map_or(p.extra.punch_type, |a| a.weapon.kind),
            arm: p.pose.angles[1],
            clothing: p.clothing,
            hidden: p.invisible,
            leash_pet: p.extra.leash_pet,
            battling: p.extra.pet_battle,
            no_fist_pet,
            ances: p.custom.other,
            chair: crate::furniture::chair_position(p),
            // TALKING and TALKING2.
            talking: p.pose.mood.left > 0. && matches!(p.pose.mood.kind, Mood::TALKING | 7),
            disguised: p.extra.disguise != 0,
            building: p.pose.interaction.as_ref().is_some_and(|a| a.build),
            dance: matches!(emote, Some(Emote::Dance | Emote::Floss)),
            on_bed: crate::furniture::sleeping_on_bed(p),
            seat: if p.extra.seat.sitting { p.extra.seat.item } else { 0 },
            is_pet: p.body.may_2019 & 1 << 12 != 0,
            minokawa: p.custom.minokawa,
            wolf: p.clothing_punches.wolf,
            scene: Input::default(),
        };
        owner.scene = files::scene(p, feet, owner.shoulder());
        owner
    }
    /// Nobody sees the pet, nor what it leaves behind.
    fn unseen(&self) -> bool {
        self.hidden || self.battling || self.disguised
    }
    fn dir(&self) -> f32 {
        if self.left { -1. } else { 1. }
    }
    /// `GetOwnerCenter` without a render object's own offset.
    fn heel(&self) -> [f32; 2] {
        [self.feet[0] - 16. * self.dir(), self.feet[1]]
    }
    fn top(&self) -> f32 {
        self.feet[1] - self.size[1]
    }
    /// `handSpot` (5.63 1403e5207): the shoulder of the arm that holds the item.
    fn shoulder(&self) -> [f32; 2] {
        [self.feet[0] - 7. * self.dir(), self.feet[1] - 12.]
    }
    /// `GetHandSpot(true, 0)`.
    fn hand(&self) -> [f32; 2] {
        let along = (self.dir() * self.arm + 90.).to_radians();
        let across = along - self.dir() * std::f32::consts::FRAC_PI_2;
        let s = self.shoulder();
        [s[0] + along.cos() * 6. + across.cos() * 4., s[1] + along.sin() * 6. + across.sin() * 4.]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Step {
    pos: [f32; 2],
    speed: [f32; 2],
    grounded: bool,
    left: bool,
}

/// A `ParticleSystem::Add` call.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Puff {
    pub kind: i32,
    pub at: [f32; 2],
    pub angle: f32,
    pub value: f32,
    pub value2: f32,
}

#[derive(Clone, Debug, Default)]
pub struct Pet {
    pub item: u16,
    class: u8,
    /// Bottom centre.
    pub pos: [f32; 2],
    pub(crate) vel: [f32; 2],
    pub(crate) left: bool,
    pub(crate) scale: f32,
    pub(crate) rotation: f32,
    bounce: f32,
    bounce_speed: f32,
    face_time: f32,
    pub(crate) attack_time: f32,
    idle_time: f32,
    pub(crate) tick: f32,
    since_step: f32,
    special: f32,
    frame: i32,
    /// `steps[0]` is the oldest, the point walking pets head for.
    steps: [Step; STEPS],
    valid: bool,
    hop_to: [f32; 2],
    hop_speed: f32,
    climbing: bool,
    last_heel: [f32; 2],
    /// The second pet of `TWIN_HAT`.
    twin: Option<[f32; 2]>,
    /// Seconds that the pet and its second have rested, for the render objects that count them.
    calm: [f32; 2],
    own: own::Own,
    file: Option<Box<files::File>>,
    /// What the file's particle systems ask of the newer effects system.
    effects: Outbox,
    clock: f32,
    rand: Rand,
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
fn length(v: [f32; 2]) -> f32 {
    v[0].hypot(v[1])
}

impl Pet {
    #[cfg(test)]
    pub(crate) fn worn(item: u16) -> Self {
        Self { item, ..Self::default() }
    }
    /// Moves the pet for one frame and returns the particles it makes.
    pub fn update(&mut self, owner: &Owner, db: &ItemDatabase, dt: f32) -> Vec<Puff> {
        let mut puffs = Vec::new();
        self.setup(owner, db, &mut puffs);
        if self.item != 0 {
            self.advance(owner, dt, &mut puffs);
            self.follow_twin(owner, dt);
            self.with_file(|file, pet| file.step(pet, owner, dt, &mut puffs));
        }
        if owner.hidden || owner.battling {
            puffs.clear();
        }
        puffs
    }
    fn with_file(&mut self, run: impl FnOnce(&mut files::File, &mut Self)) {
        if let Some(mut file) = self.file.take() {
            run(&mut *file, &mut *self);
            self.file = Some(file);
        }
    }
    pub(crate) fn take_effects(&mut self) -> Outbox {
        std::mem::take(&mut self.effects)
    }
    /// The variables the server set for an item (`OnItemVariablesHasChanged`).
    pub(crate) fn set_variables(&mut self, item: u16, text: &str) {
        if let Some(file) = self.file.as_mut().filter(|_| item == self.item) {
            file.set_variables(text);
        }
    }

    fn setup(&mut self, owner: &Owner, db: &ItemDatabase, puffs: &mut Vec<Puff>) {
        let worn = owner.clothing.iter().chain([&owner.ances]).filter_map(|&id| db.records.get(id as usize));
        let worn = worn.into_iter().find(|i| is_pet(i) || i.id == u32::from(crate::pet_battle::LEASH));
        let worn = match worn {
            Some(leash) if leash.id == u32::from(crate::pet_battle::LEASH) => {
                db.records.get(usize::from(owner.leash_pet)).filter(|i| i.id != 0)
            }
            worn => worn,
        };
        let item = worn.map_or(0, |i| i.id as u16);
        let item = if item == RAYMANS_FIST && owner.no_fist_pet { 0 } else { item };
        if item == self.item {
            return;
        }
        if let Some(mut file) = self.file.take() {
            file.stop(self.item, &mut self.effects);
        }
        if item == 0 {
            // 5.63 14043fd59.
            if HEELED.contains(&self.item) {
                self.pos = owner.heel();
            }
            self.item = 0;
            self.twin = None;
        } else {
            *self = Self {
                item,
                class: worn.map_or(0, |i| i.audio_volume as u8),
                pos: owner.heel(),
                scale: 0.01,
                left: owner.left,
                rand: std::mem::take(&mut self.rand),
                file: worn.and_then(files::File::of).map(Box::new),
                effects: std::mem::take(&mut self.effects),
                ..Self::default()
            };
        }
        puffs.push(Puff { kind: 1, at: [self.pos[0], self.pos[1] - 16.], angle: 0., value: 1., value2: 0. });
    }

    /// `Attack`, and `ForceFacing` towards a target.
    pub(crate) fn attack(&mut self, time: f32, target: Option<[f32; 2]>) {
        self.attack_time = time;
        // ForceFacing leaves the pets that eat you and the footballs alone.
        if let Some(target) = target.filter(|_| !matches!(self.class, 6 | 0x12)) {
            self.face_time = 0.1;
            self.left = target[0] < self.pos[0];
        }
    }

    fn force_pos(&mut self, at: [f32; 2], left: bool) {
        let x = at[0] - if left { -16. } else { 16. };
        self.pos = [x, at[1]];
        self.steps = [Step { pos: self.pos, speed: [0.; 2], grounded: true, left }; STEPS];
        self.valid = true;
    }

    fn advance(&mut self, owner: &Owner, dt: f32, puffs: &mut Vec<Puff>) {
        self.clock += dt;
        self.scale = (self.scale + dt).min(1.);
        if self.face_time > 0. && self.class != 0x12 {
            self.face_time -= dt;
        }
        if self.attack_time > 0. {
            self.attack_time -= dt;
        }
        if !self.valid {
            self.force_pos(owner.feet, owner.left);
        }
        self.tick += dt;
        self.sprite_clocks(owner, dt);
        if self.since_step < STEP_TIME {
            self.since_step += dt;
            if self.since_step < STEP_TIME {
                return;
            }
        }
        self.since_step = 0.;
        let still = owner.resting && owner.speed == [0.; 2];
        let heel = owner.heel();
        let mut target = heel;
        if self.class == 0x21 {
            let hand = owner.shoulder();
            let near = distance(self.pos, hand) < 15. || distance(self.pos, heel) < 10.;
            if self.climbing {
                if near && still {
                    target = hand;
                } else {
                    self.climbing = false;
                    self.force_pos(self.last_heel, false);
                    target = self.last_heel;
                }
            } else if near && self.idle_time > 1. && still {
                self.climbing = true;
                target = hand;
            }
        } else if self.class == 5 && self.item == 0x1de0 && self.idle_time > 10. {
            self.tick += dt * 2.;
        }
        self.last_heel = heel;
        self.steps.rotate_left(1);
        self.steps[STEPS - 1] = Step { pos: target, speed: owner.speed, grounded: owner.grounded, left: owner.left };
        self.idle_time = if still { self.idle_time + dt } else { 0. };
        match self.class {
            1 | 3 | 9 | 0x17 | 0x19 | 0x1b => self.fly(owner, dt),
            2 | 0xd => {
                let dx = self.steps[0].pos[0] - self.pos[0];
                self.roll(dx, dt);
                self.walk(dt, 60.);
            }
            4 | 0x1e => self.kite(owner, dt),
            5 => self.fly_sleep(owner, dt, false, puffs),
            0x23 => self.fly_sleep(owner, dt, true, puffs),
            6 => self.eat(owner, dt),
            0xa => self.beard(owner, dt),
            0xf => {
                self.walk(dt, 60.);
                self.special += dt;
                if self.special > 0.2 {
                    puffs.push(Puff { kind: 0x7f, at: self.pos, angle: 0., value: 0., value2: 0. });
                    self.special -= self.rand.float(0.1, 0.2);
                }
            }
            0x11 => {
                if self.special <= 0. {
                    self.walk(dt, 250.);
                } else {
                    self.special -= dt;
                    self.fly(owner, dt);
                }
                if !owner.grounded {
                    self.special = 2.;
                }
                if owner.dead && (self.tick / 0.1) as i32 & 1 != 0 {
                    let angle = self.rand.float(0., 360.);
                    puffs.push(Puff { kind: 0x2b, at: self.pos, angle, value: 20., value2: 0. });
                }
            }
            0x12 => self.football(owner, dt),
            0x1c | 0x1d => self.hop(dt),
            0x20 => {
                self.hover(owner, dt, 180.);
                self.hover(owner, dt, 90.);
            }
            0xb | 0x1f => self.hover(owner, dt, 90.),
            0x22 => self.drone(owner, dt),
            0x24 => self.clown(owner, dt, puffs),
            0x25 => self.ufo(owner, dt),
            0x21 => {
                if self.climbing && self.idle_time > 7. && self.special < self.clock {
                    self.special = self.clock + 2.;
                    self.snore(puffs);
                }
                self.walk(dt, 60.);
            }
            0 | 7 | 8 | 0xc | 0xe | 0x10 | 0x13..=0x16 | 0x18 | 0x1a => self.walk(dt, 60.),
            // The render object's `UpdatePet`; only the files have one that is known.
            0x26 => self.with_file(|file, pet| file.travel(pet, owner, dt)),
            _ => {}
        }
        self.advance_own(owner, dt);
    }
    /// What the `RenderPet` bodies keep between frames.
    fn sprite_clocks(&mut self, owner: &Owner, dt: f32) {
        if !sprites::knows(self.item) {
            return;
        }
        let rests = sprites::rests(self, owner);
        self.calm = std::array::from_fn(|i| if rests[i] { self.calm[i] + dt } else { 0. });
        if sprites::turns(self, owner) {
            self.face_time = 0.2;
            self.left = owner.left;
        }
    }

    fn snore(&self, puffs: &mut Vec<Puff>) {
        let at = [self.pos[0], self.pos[1] - 16.];
        puffs.push(Puff { kind: 5, at, angle: f32::from(u8::from(self.left)), value: 0., value2: 0. });
    }
    fn jitter(&mut self, amount: f32, dt: f32) {
        for axis in 0..2 {
            self.vel[axis] += self.rand.float(-amount, amount) * dt;
        }
    }
    fn limit(&mut self, limit: f32) {
        self.vel = self.vel.map(|v| v.clamp(-limit, limit));
    }
    fn coast(&mut self, dt: f32) {
        for axis in 0..2 {
            self.pos[axis] += self.vel[axis] * dt;
        }
    }
    fn face_velocity(&mut self) {
        if self.face_time <= 0. && self.vel[0].abs() > 5. {
            self.left = self.vel[0] < 0.;
        }
    }
    /// Snaps a pet that is too far away; past 100 px the original nudges it further along.
    fn leash(&mut self, target: [f32; 2], limit: f32, push: [f32; 2], dt: f32) {
        let far = distance(target, self.pos);
        if far > limit {
            self.pos = target;
        } else if far > 100. {
            for axis in 0..2 {
                self.pos[axis] += (self.pos[axis] - target[axis]) / far * push[axis] * dt;
            }
        }
    }
    fn settle(&mut self, owner: &Owner, amount: [f32; 2], dt: f32) {
        if length(owner.speed) < 1. {
            for axis in 0..2 {
                if self.vel[axis].abs() > 40. {
                    toward(&mut self.vel[axis], 0., dt * 100.);
                }
                self.vel[axis] += self.rand.float(-amount[axis], amount[axis]) * dt;
            }
        }
    }
    /// Accelerates toward a box of 32 px around the target.
    fn steer(&mut self, target: [f32; 2], step: f32) {
        for axis in 0..2 {
            if self.pos[axis] < target[axis] - 32. {
                self.vel[axis] += step;
            } else if self.pos[axis] > target[axis] + 32. {
                self.vel[axis] -= step;
            }
        }
    }

    /// UpdateWalkJump.
    fn walk(&mut self, dt: f32, snap: f32) {
        let target = self.steps[0].pos;
        for axis in 0..2 {
            toward(&mut self.pos[axis], target[axis], dt * 350.);
        }
        self.vel = [0.; 2];
        if distance(self.pos, target) > snap {
            self.pos = target;
        }
    }
    /// UpdateSpinner, without the walk.
    fn roll(&mut self, dx: f32, dt: f32) {
        self.rotation = (self.rotation + dx * 300. * dt).rem_euclid(360.);
        self.bounce += self.bounce_speed * dt;
        self.bounce_speed += dt * 400.;
        if self.bounce >= 0. {
            self.bounce = 0.;
            if dx != 0. {
                self.bounce_speed = -60.;
            }
        }
    }
    /// UpdateFlyer.
    fn fly(&mut self, owner: &Owner, dt: f32) {
        let (target, near, cross) = (owner.feet, dt * 800., dt * 80.);
        if self.pos[0] > target[0] + 32. {
            self.vel[1] += cross;
            self.vel[0] -= near;
        }
        if self.pos[0] < target[0] - 32. {
            self.vel[0] += near;
            self.vel[1] -= cross;
        }
        if self.pos[1] < target[1] - 32. {
            self.vel[1] += near;
            self.vel[0] += cross;
        }
        if self.pos[1] > target[1] + 32. {
            self.vel[1] -= near;
            self.vel[0] -= cross;
        }
        self.jitter(30., dt);
        self.limit(250.);
        self.coast(dt);
        self.face_velocity();
        self.leash(target, 350., [20.; 2], dt);
        self.settle(owner, [60.; 2], dt);
    }
    /// The slow approach to a resting place, shared by three of the updates.
    fn approach(&mut self, target: [f32; 2], dt: f32) {
        for axis in 0..2 {
            if self.pos[axis] < target[axis] {
                self.vel[axis] += dt * 300.;
            } else if self.pos[axis] > target[axis] {
                self.vel[axis] -= dt * 300.;
            }
        }
        // The original takes the length of the world position here, not of the distance.
        self.limit((length(target) * 10.).min(50.));
        self.coast(dt);
        self.face_velocity();
        for axis in 0..2 {
            toward(&mut self.pos[axis], target[axis], dt * 5.);
        }
    }
    /// CalculateUpdateFlyBeardPos.
    fn beard_spot(owner: &Owner) -> [f32; 2] {
        let sag = if owner.asleep { 2. } else { 0. };
        [owner.feet[0] + 3. * owner.dir(), owner.top() + 37. + sag]
    }
    fn beard(&mut self, owner: &Owner, dt: f32) {
        if self.idle_time < 2. {
            self.frame = 0;
            return self.fly(owner, dt);
        }
        let target = Self::beard_spot(owner);
        if self.frame < 1 {
            if distance(target, self.pos) >= 4. {
                self.approach(target, dt);
            } else {
                self.pos = target;
                self.frame = 3;
                self.special = 0.;
                self.left = owner.left;
            }
        } else if self.frame < 5 {
            self.special += dt;
            self.pos = [target[0], target[1] + (self.frame - 3) as f32];
            if self.special > 1. {
                self.frame += 1;
                self.special -= 1.;
            }
        } else {
            self.special += dt;
            self.pos = [target[0], target[1] + 2.];
            self.left = owner.left;
            if self.frame == 6 {
                if self.special > 2.2 {
                    self.frame = 5;
                    self.special -= self.rand.float(0.1, 4.);
                }
            } else if self.special >= 2. {
                self.frame = 6;
            }
        }
    }
    fn fly_sleep(&mut self, owner: &Owner, dt: f32, shoulder: bool, puffs: &mut Vec<Puff>) {
        let mut target = match self.item {
            _ if shoulder => {
                let heel = owner.heel();
                [heel[0] + 6. * owner.dir(), heel[1] - 8.]
            }
            0x1de0 => [owner.feet[0] - 15. * owner.dir(), owner.feet[1] - 10.],
            0x3010 => [owner.feet[0] - 9. * owner.dir(), owner.feet[1] - 15.],
            _ => [owner.feet[0], owner.top() + 5.],
        };
        if owner.asleep {
            target[1] += 2.;
        }
        if owner.clothing[0] == 0 {
            target[1] += 2.;
        }
        if self.item == 0x9b4 {
            target[1] -= 4.;
        }
        if self.idle_time < 2. {
            self.frame = 0;
            self.fly(owner, dt);
        } else if self.idle_time >= 10. {
            self.frame = 2;
            self.pos = target;
            let odd = self.tick as i32 & 1 == 1;
            if odd && self.special == 0. {
                self.special = 1.;
                if !matches!(self.item, 0x1de0 | 0x3010) {
                    self.snore(puffs);
                }
            } else if !odd {
                self.special = 0.;
            }
        } else if distance(target, self.pos) >= 4. {
            self.approach(target, dt);
        } else {
            if self.item == 0x9b4 {
                self.left = owner.left;
            }
            self.frame = 1;
            self.pos = target;
        }
    }
    /// UpdateEatsYou.
    fn eat(&mut self, owner: &Owner, dt: f32) {
        self.special -= dt;
        self.pos = [owner.feet[0] + self.vel[0], owner.feet[1] - owner.size[1] * 0.5 + self.vel[1]];
        if self.special <= 0. {
            let [w, h] = owner.size;
            self.vel = [self.rand.float(-w * 0.5, w * 0.5), self.rand.float(-h * 0.5, h * 0.3)];
            self.rotation = self.rand.float(0., 90.);
            if self.vel[0] > 0. {
                self.rotation += 90.;
            }
            if self.vel[1] > 0. {
                self.rotation = 360. - self.rotation;
            }
            self.left = self.rand.next() % 2 == 0;
            if self.left {
                self.rotation = -self.rotation;
            }
            self.special = self.rand.float(0.1, 1.);
        }
    }
    fn hop(&mut self, dt: f32) {
        self.special -= dt;
        if self.special > 0. {
            self.bounce = (self.special * std::f32::consts::TAU).sin() * -(self.hop_speed * 0.2);
            for axis in 0..2 {
                toward(&mut self.pos[axis], self.hop_to[axis], self.hop_speed * dt);
            }
            self.vel = [0.; 2];
            return;
        }
        let next = self.steps[0];
        if self.attack_time <= 0. && (self.pos[0] - next.pos[0]).abs() > 1. {
            self.left = self.pos[0] > next.pos[0];
        }
        self.bounce = 0.;
        let far = distance(self.pos, next.pos);
        if far >= 5. && next.grounded {
            self.special = 0.5;
            self.hop_to = next.pos;
            self.hop_speed = far * 2.;
        }
    }
    fn hover(&mut self, owner: &Owner, dt: f32, strength: f32) {
        let heel = owner.heel();
        let target = [heel[0], heel[1] - 8.];
        let far = distance(target, self.pos);
        if far > 800. {
            self.pos = target;
        }
        let mut limit = far.max(90.);
        for axis in 0..2 {
            toward(&mut self.vel[axis], 0., dt * 40.);
        }
        if far <= 16. {
            limit = 32.;
            self.jitter(120., dt);
        } else {
            let angle = (target[1] - self.pos[1]).atan2(target[0] - self.pos[0]);
            toward(&mut self.vel[0], angle.cos() * limit, dt * strength);
            toward(&mut self.vel[1], angle.sin() * limit, dt * strength);
        }
        self.limit(limit);
        if self.face_time <= 0. {
            self.left = if length(self.pos) >= 5. { owner.feet[0] < self.pos[0] } else { owner.left };
            self.face_time = 0.5;
        }
        self.coast(dt);
    }
    fn kite(&mut self, owner: &Owner, dt: f32) {
        let [back, up] = if self.class == 0x1e { [32., 64.] } else { [96., 96.] };
        let target = [owner.feet[0] - back * owner.dir(), owner.feet[1] - up];
        self.steer(target, dt * 200.);
        self.jitter(90., dt);
        self.limit(250.);
        self.coast(dt);
        if self.face_time <= 0. && (self.pos[0] - owner.feet[0]).abs() > 32. {
            self.left = self.pos[0] < owner.feet[0];
        }
        self.leash(target, 700., [20.; 2], dt);
        self.settle(owner, [60.; 2], dt);
    }
    /// UpdateRemoteDrone.
    fn drone(&mut self, owner: &Owner, dt: f32) {
        let target = [owner.feet[0] - 48. * owner.dir(), owner.feet[1] - 48.];
        self.steer(target, dt * 200.);
        self.jitter(90., dt);
        self.limit(250.);
        self.coast(dt);
        if self.vel[0] >= 6. {
            self.left = false;
        } else if self.vel[0] <= -6. {
            self.left = true;
        }
        if let Some((at, _)) = owner.punch {
            self.left = at[0] < self.pos[0];
        }
        self.leash(target, 700., [20.; 2], dt);
        self.settle(owner, [60.; 2], dt);
    }
    /// UpdatePartyClown.
    fn clown(&mut self, owner: &Owner, dt: f32, puffs: &mut Vec<Puff>) {
        if self.steps[0].speed[0].abs() > 0.1 {
            let y = (self.rand.next() % 12 - 10) as f32;
            puffs.push(Puff { kind: 0x46, at: [self.pos[0], self.pos[1] + y], angle: 0., value: 0., value2: 0.5 });
        }
        self.walk(dt, 60.);
        if owner.dancing && !owner.hidden {
            if self.special >= 0. {
                for _ in 0..12 + self.rand.next() % 3 {
                    let angle = (self.rand.next() % 60 - 120) as f32;
                    puffs.push(Puff { kind: 0xd5, at: self.pos, angle, value: 0., value2: 0. });
                }
                self.special -= self.rand.float(7., 11.);
            }
            self.special += dt;
        }
    }
    /// UpdateSoccer; `face_time` holds the height of the ground.
    fn football(&mut self, owner: &Owner, dt: f32) {
        if let Some((target, elapsed)) = owner.punch {
            let t = (elapsed * 4.).clamp(0., 1.);
            for axis in 0..2 {
                self.pos[axis] = t * target[axis] + (1. - t) * owner.feet[axis];
            }
            self.special = -10.;
            self.vel = [-owner.dir() * self.rand.float(40., 300.), self.rand.float(-400., -20.)];
            self.face_time = target[1];
        } else if self.special < -1. {
            self.special = 1.;
        } else if self.special <= 0. {
            let target = owner.feet;
            self.roll(target[0] - self.pos[0], dt);
            for axis in 0..2 {
                toward(&mut self.pos[axis], target[axis], dt * 700.);
            }
            self.vel = [0.; 2];
            if distance(self.pos, target) > 200. {
                self.pos = target;
            }
            if distance(self.pos, target) < 4. && length(owner.speed) > 50. {
                self.special = 1.5;
                self.vel = [self.rand.float(160., 240.) * owner.dir(), owner.speed[1] * 0.25 - 100.];
                self.face_time = owner.feet[1] + 2.;
            }
        } else {
            self.special = (self.special - dt).max(0.);
            self.coast(dt);
            self.vel[1] += dt * 400.;
            toward(&mut self.vel[0], 0., dt * 100.);
            self.rotation = (self.rotation + self.vel[0] * 3. * dt).rem_euclid(360.);
            self.face_time = self.face_time.max(owner.feet[1]);
            if self.face_time < self.pos[1] && self.vel[1] > 0. {
                self.vel[1] = -self.vel[1];
            }
            let [dx, dy] = [self.pos[0] - owner.feet[0], owner.feet[1] - self.pos[1]];
            if self.special < 1.25 && dx.abs() <= 10. && dy > 0. && dy < 30. {
                self.special = 0.;
            }
        }
    }
    fn ufo(&mut self, owner: &Owner, dt: f32) {
        let heel = owner.heel();
        if self.idle_time < 2. {
            let target = [heel[0], heel[1] - 48.];
            self.steer(target, dt * 800.);
            self.limit(250.);
            self.vel[0] += self.rand.float(-30., 30.) * dt;
            self.coast(dt);
            let mut tilt = 0.;
            if self.vel[0].abs() >= 6. {
                self.left = self.vel[0] < 0.;
                tilt = if self.left { -10. } else { 10. };
            }
            toward(&mut self.rotation, tilt, dt * 180.);
            self.leash(target, 700., [20., 5.], dt);
            self.settle(owner, [60., 5.], dt);
            return;
        }
        let mut target = [heel[0] + 16. * owner.dir(), owner.top() - 10.];
        if owner.asleep {
            target = [(owner.feet[0] / 32.).floor() * 32. + 16., target[1] - 6.];
        }
        if let Some([x, y]) = owner.chair {
            target = [x - if owner.left { 2. } else { 10. }, y - 40.];
        }
        toward(&mut self.rotation, if self.left { -10. } else { 10. }, dt * 180.);
        if distance(target, self.pos) >= 4. {
            self.approach(target, dt);
            toward(&mut self.rotation, 0., dt * 2.);
        } else {
            self.pos = target;
            self.rotation = 0.;
            self.vel = [0.; 2];
        }
    }

    /// `PetRenderer::Render`: where the second pet belongs, and CalculateDuplicatedPetPosition.
    fn follow_twin(&mut self, owner: &Owner, dt: f32) {
        if owner.clothing[0] != TWIN_HAT {
            self.twin = None;
            return;
        }
        let side = |left: bool| if left { -1. } else { 1. };
        let target = match self.class {
            // The free hand; its exact spot (CalulateHandPosV2) is approximated.
            0x21 if self.climbing => [owner.feet[0] - 7. * owner.dir(), owner.feet[1]],
            0xa if (1..=6).contains(&self.frame) => {
                let spot = Self::beard_spot(owner);
                [spot[0] - 2. * owner.dir(), spot[1] + (self.frame.min(5) - 6) as f32]
            }
            5 | 0x23 if self.idle_time >= 2. => [self.pos[0] - 5. * side(self.left), self.pos[1]],
            _ => [self.pos[0] - 34. * owner.dir(), self.pos[1]],
        };
        // The original starts from its last position; a new twin starts in place here.
        let at = self.twin.unwrap_or(target);
        let delta = [target[0] - at[0], target[1] - at[1]];
        self.twin = Some(if length(delta) >= 7.6 {
            [at[0] + delta[0] * dt * 7.6, at[1] + delta[1] * dt * 7.6]
        } else {
            target
        });
    }

    fn face_step(&self) -> bool {
        if self.face_time <= 0. { self.steps[0].left } else { self.left }
    }

    /// The frame switch at the top of RenderAPet.
    fn look(&self, owner: &Owner, ms: u64, ghosts: bool) -> Look {
        const WALK: [i32; 4] = [0, 1, 0, 2];
        const IDLE: [i32; 4] = [0, 1, 2, 1];
        let every = |period: f32| (self.tick / period) as i32;
        let walk = |period: f32| WALK[(every(period) & 3) as usize];
        let step = self.steps[0];
        let falling = i32::from(step.speed[1] >= 0.);
        let moving = step.speed[0].abs() >= 0.1;
        let attack = self.attack_time > 0.;
        let punching = owner.punch.is_some();
        let mut look = Look { frame: 0, wing: 0, at: self.pos, left: self.left, rotation: self.rotation };
        // Classes that turn with the owner's delayed step.
        if matches!(self.class, 0 | 7 | 8 | 0xd | 0xf | 0x10 | 0x13..=0x16 | 0x18 | 0x1a | 0x21 | 0x24)
            || self.class == 0x11 && !attack && self.special <= 0.
        {
            look.left = self.face_step();
        }
        look.frame = match self.class {
            0 | 0xf => {
                let point = owner.punch.filter(|_| self.item == 0xe98 && owner.punch_type == 41);
                if let Some((target, elapsed)) = point {
                    let mut t = (elapsed * 5.).max(0.);
                    if t > 1. {
                        t = 1. - (1.25 - t.min(1.25)) * 4.;
                    }
                    look.at = std::array::from_fn(|i| t * target[i] + (1. - t) * self.pos[i]);
                }
                if attack || point.is_some() || self.class == 0xf && punching {
                    5
                } else if !step.grounded {
                    3 + falling
                } else if moving {
                    walk(0.1)
                } else {
                    0
                }
            }
            1 => {
                let frame = match (attack, self.item) {
                    (true, 0x2426 | 0x2e62) => 3 + (every(0.2) & 1),
                    (true, _) => 3,
                    (_, 0x10f4) => walk(0.2),
                    (_, 0x11b0) => walk(0.01),
                    _ => walk(0.1),
                };
                frame + if self.item == 0x1e46 && !ghosts { 8 } else { 0 }
            }
            3 if attack => 4,
            0x1c if attack => 3,
            0x1c if self.special > 0. => 1 + i32::from(self.special < 0.25),
            3 | 0x1c | 0x1d => every(0.1) & 3,
            4 | 0x1e if attack => 3,
            5 | 0x23 => match self.frame {
                _ if attack => 6,
                1 | 2 if owner.clothing[6] == 0x3010 => every(0.4) % 3 + 3,
                1 => 3,
                2 => 4 + (self.tick as i32 & 1),
                _ => walk(0.1),
            },
            6 => walk(0.05),
            7 if attack => 5,
            7 if !step.grounded => 3 + falling,
            7 if moving => every(0.1) % 3,
            8 | 0x24 => {
                let punches = matches!(self.item, 0x3308 | 0x376c | 0x3b2c | 0x2d64)
                    || self.item % 2 == 0 && (0x2968..=0x2976).contains(&self.item);
                if attack {
                    if self.item == 0x23e8 && every(0.2) & 1 == 1 { 0 } else { 8 }
                } else if punching && punches {
                    8
                } else if !step.grounded {
                    6 + falling
                } else if moving {
                    3 + every(0.15) % 3
                } else {
                    let period = match self.item {
                        0x1568 => 1.2,
                        0x2dc0 => 0.18,
                        _ => 0.12,
                    };
                    IDLE[(every(period) & 3) as usize]
                }
            }
            9 => {
                look.wing = walk(0.2);
                if attack { 3 } else { look.wing }
            }
            0xa if attack => 7,
            0xa if self.frame >= 1 => self.frame,
            0xd if attack => 4,
            0xd if !step.grounded => 2 + falling,
            0xd => i32::from(moving),
            0x10 => {
                look.rotation = 0.;
                if let Some((target, elapsed)) = owner.punch.filter(|_| owner.punch_type == 41) {
                    let t = (elapsed * 4.).clamp(0., 1.);
                    look.at = std::array::from_fn(|i| t * target[i] + (1. - t) * self.pos[i]);
                    look.rotation = Rand::clone(&self.rand).float(0., 360.);
                    4
                } else if attack {
                    4
                } else if !step.grounded {
                    3 - falling
                } else if moving {
                    every(0.1) & 3
                } else {
                    0
                }
            }
            0x11 if attack => 7,
            0x11 if self.special > 0. || !step.grounded && step.speed[1] != 0. => 5 + (every(0.05) & 1),
            0x11 if step.grounded && moving => match walk(0.05) {
                0 => 0,
                frame => frame + 2,
            },
            0x11 => every(0.1) % 3,
            0x12 if owner.clothing[3] == 0x1a0e => 8,
            0x12 => i32::from(owner.clothing[3] == 0xb40),
            0x13 if attack => 5,
            0x13 if !step.grounded => 3 + falling,
            0x13 if moving => IDLE[(every(0.1) & 3) as usize],
            0x14 if attack && self.item == 0x1116 => 3 + Rand::clone(&self.rand).next() % 2,
            0x14 if attack => 5,
            0x14 if !step.grounded => 3 + (every(0.05) & 1),
            0x14 if moving => walk(0.1),
            0x16 if attack => 6 + (every(0.05) & 1),
            0x16 if !step.grounded => 4 + (every(0.1) & 1),
            0x16 if moving => match walk(0.1) {
                0 => 0,
                frame => frame + 1,
            },
            0x16 => every(0.1) & 1,
            0x17 if attack => 2,
            0x17 => every(0.1) & 1,
            0x18 if attack => 3,
            0x18 if !step.grounded => 1 + falling,
            0x18 if moving => walk(0.1),
            0x1a if attack => 0,
            0x1a if !step.grounded => 1 + falling,
            0x1a if moving => walk(0.1),
            0x1b if self.item == 0x236a && punching => 3 + (every(0.2) & 1),
            0x1b if attack => 2,
            0x1b => every(0.2) & 1,
            0x1f if owner.clothing[5] == 0x1e48 => every(0.2) & 7,
            0x1f => every(0.2) & 1,
            0x21 if self.climbing && self.idle_time > 5. => 4 + (ms / 1000 & 1) as i32,
            0x21 if !step.grounded => if falling == 0 { 3 } else { 0 },
            0x21 if !moving => 3,
            0x22 if attack || punching => 4 + (ms / 100 & 1) as i32,
            4 | 0x1e | 0xa | 0x19 | 0x21 | 0x22 => walk(0.1),
            _ => 0,
        };
        look
    }

    /// Draws the pet, and its twin, over its owner.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        c: &mut Canvas,
        textures: &HashMap<String, TextureData>,
        camera: &Camera,
        player: &Player,
        db: &ItemDatabase,
        viewer_face: u16,
        time: Duration,
    ) {
        let Some(item) = db.records.get(self.item as usize).filter(|_| self.item != 0 && self.valid) else { return };
        if player.invisible || player.extra.pet_battle || player.extra.disguise != 0 || player.dead && self.class == 0x11 {
            return;
        }
        let owner = Owner::of(player, false);
        if self.class == SILKWORM {
            for at in std::iter::once(self.pos).chain(self.twin) {
                self.draw_worm(c, textures, camera, at, &owner, db, None, time);
            }
            return;
        }
        if let Some(file) = &self.file {
            return file.draw(self, &owner, c, textures, camera, |c, feet, colour| {
                crate::avatar_render::draw_tinted(c, textures, camera, player, db, feet, colour, time);
            });
        }
        if own::knows(self.item) {
            return self.draw_own(c, textures, camera, player, db, &owner, time);
        }
        if sprites::knows(self.item) {
            // OnFlagMay2019 bit 12: the owner is the ship.
            if self.item != sprites::PIRATE_SHIP || player.body.may_2019 & 1 << 12 == 0 {
                self.draw_sprites(c, textures, camera, item, &owner, time);
            }
            return;
        }
        let ghosts = crate::npcs::sees_ghosts(viewer_face);
        let look = self.look(&owner, time.as_millis() as u64, ghosts);
        for at in std::iter::once(None).chain(self.twin.map(Some)) {
            let look = Look { at: at.unwrap_or(look.at), ..look };
            // Gemini Ring and Mini-You draw their owner again.
            if matches!(self.class, 0xc | 0xe) && item.item_renderer.is_empty() {
                let scale = if self.class == 0xe { 0.4 } else { 1. };
                crate::avatar_render::draw_copy(c, textures, camera, player, db, look.at, scale, time);
                continue;
            }
            let Some(texture) = sheet(item).and_then(|name| textures.get(name)) else { return };
            let art = Art { textures, texture, camera, seed: db.records.get(self.item as usize + 1), tint: [255; 4] };
            self.draw_one(c, &art, look, &owner, ghosts, time);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_own(
        &self,
        c: &mut Canvas,
        textures: &HashMap<String, TextureData>,
        camera: &Camera,
        player: &Player,
        db: &ItemDatabase,
        owner: &Owner,
        time: Duration,
    ) {
        let named = db.records.get(self.item as usize).and_then(named_sheet);
        for part in self.own_parts(owner, time.as_millis() as u64) {
            match part {
                own::Drawn::Cell(p) => {
                    let Some(texture) = p.file.or(named).and_then(|name| textures.get(name)) else { continue };
                    let additive = std::mem::replace(&mut c.additive, p.additive);
                    Sprite {
                        texture,
                        size: [p.size; 2],
                        cell: p.cell,
                        at: p.at,
                        anchor: if p.centred { Anchor::Centre } else { Anchor::Bottom },
                        scale: 1.,
                        tint: [255, 255, 255, (p.alpha * 255.) as u8],
                        angle: p.angle,
                        left: p.left,
                    }
                    .draw(c, camera);
                    c.additive = additive;
                }
                own::Drawn::String(from, to) => string(c, camera, from, to, 2, [235, 235, 235, 255]),
                own::Drawn::Pet(look) => {
                    let Some(texture) = named.and_then(|name| textures.get(name)) else { continue };
                    let seed = db.records.get(self.item as usize + 1);
                    let art = Art { textures, texture, camera, seed, tint: [255; 4] };
                    self.draw_one(c, &art, look, owner, false, time);
                }
                own::Drawn::Owner => {
                    crate::avatar_render::draw_copy(c, textures, camera, player, db, owner.feet, 1., time);
                }
            }
        }
    }

    fn draw_sprites(
        &self,
        c: &mut Canvas,
        textures: &HashMap<String, TextureData>,
        camera: &Camera,
        item: &ItemInfo,
        owner: &Owner,
        time: Duration,
    ) {
        let (own, size) = sprites::sheet(self.item);
        let Some(texture) = own.or_else(|| named_sheet(item)).and_then(|name| textures.get(name)) else { return };
        for part in sprites::parts(self, owner, time.as_millis() as u64) {
            let (bounce, angle) = if part.plain { (self.bounce, self.rotation) } else { (0., 0.) };
            Sprite {
                texture,
                size: [size; 2],
                cell: part.cell,
                at: [part.at[0], part.at[1] + bounce],
                anchor: Anchor::Bottom,
                scale: 1.,
                tint: [255, 255, 255, (part.alpha * 255.) as u8],
                angle,
                left: part.left,
            }
            .draw(c, camera);
        }
    }

    /// The silkworm branch of RenderAPet (5.63 140406bb8). `style` is given in a battle.
    #[allow(clippy::too_many_arguments)]
    fn draw_worm(
        &self,
        c: &mut Canvas,
        textures: &HashMap<String, TextureData>,
        camera: &Camera,
        at: [f32; 2],
        owner: &Owner,
        db: &ItemDatabase,
        style: Option<&crate::pet_battle::Style>,
        time: Duration,
    ) {
        let Some(texture) = textures.get(silkworm::SHEET) else { return };
        let body = db.records.get(usize::from(self.item) + 1);
        let body = body.map_or([255; 4], |seed| crate::avatar_render::color(seed.seed_color));
        let worm = self.worm(owner, style);
        let at = [at[0], at[1] + self.bounce - if worm.dead { 0. } else { 16. }];
        let forced = style.map(|s| s.tint).filter(|&tint| tint != [255; 4]);
        silkworm::draw(c, texture, camera, &worm, at, body, forced, time);
    }
    /// `m_steps[0].m_velocity`: how fast its owner went where the pet now walks.
    pub(crate) fn led_speed(&self) -> [f32; 2] {
        self.steps[0].speed
    }
    #[cfg(test)]
    pub(crate) fn set_led_speed(&mut self, speed: [f32; 2]) {
        self.steps[0].speed = speed;
    }
    fn worm(&self, owner: &Owner, style: Option<&crate::pet_battle::Style>) -> silkworm::Worm {
        use silkworm::Pose;
        let [vx, vy] = self.steps[0].speed;
        let pose = if owner.dancing && style.is_none_or(|s| s.waits) {
            Pose::Dance
        } else if self.attack_time > 0. || vy < -80. {
            Pose::Rise
        } else if vy > 80. {
            Pose::Fall
        } else {
            Pose::Crawl
        };
        silkworm::Worm {
            dead: style.is_some_and(|s| s.dead),
            sick: style.is_some_and(|s| s.sick),
            left: self.face_step(),
            pose,
            scale: self.scale * 0.5,
            speed: if pose == Pose::Dance || vx.abs() > 20. { 1.5 } else { 0.5 },
            ..silkworm::Worm::pet()
        }
    }

    /// `SetupWithoutAvatar`: a pet of a battle, not of an avatar's clothes.
    pub(crate) fn fighter(item: &ItemInfo, feet: [f32; 2]) -> Self {
        Self {
            item: item.id as u16,
            class: item.audio_volume as u8,
            pos: feet,
            scale: 0.01,
            ..Self::default()
        }
    }
    pub(crate) fn class(&self) -> u8 {
        self.class
    }
    /// The classes `SetAction` lifts off the ground.
    pub(crate) fn flyer(&self) -> bool {
        self.class == 0x25 || self.class < 0x24 && 0xd_4080_0e3a_u64 >> self.class & 1 != 0
    }
    /// The part of UpdateInBattle every action shares.
    pub(crate) fn fight(&mut self, to: [f32; 2], owner: &Owner, dt: f32) {
        if self.face_time > 0. && self.class != 0x12 {
            self.face_time -= dt;
        }
        if self.attack_time > 0. {
            self.attack_time -= dt;
        }
        if !self.valid {
            self.force_pos(to, false);
        }
        self.vel = [to[0] - self.pos[0], to[1] - self.pos[1]];
        self.pos = to;
        self.left = owner.left;
        self.tick += dt;
        self.steps[0] = Step { pos: to, speed: self.vel, grounded: owner.grounded, left: owner.left };
        self.idle_time = if owner.resting && owner.speed == [0.; 2] { self.idle_time + dt } else { 0. };
    }
    /// Whether the step it heads for is on the ground.
    pub(crate) fn on_ground(&self) -> bool {
        self.steps[0].grounded
    }
    /// Seconds without moving.
    pub(crate) fn idle_for(&self) -> f32 {
        self.idle_time
    }
    /// `GetCenter`.
    pub(crate) fn centre(&self) -> [f32; 2] {
        [self.pos[0], self.pos[1] - if self.item == 0x9b4 { 21. } else { 16. }]
    }
    /// `GetMouthPosition`.
    pub(crate) fn mouth(&self) -> [f32; 2] {
        let [dx, dy] = match (self.class, self.item) {
            (9, _) => [48., -13.],
            (0xa, _) | (_, 0x8b0 | 0x119c..=0x11a2) => [8., -24.],
            (_, 0xe0c) => [11., -16.],
            (0x15, _) => [4., -10.],
            (_, 0xed8 | 0xf2e) => [8., -21.],
            (_, 0xe60 | 0x1238) | (0x1d, _) => [0., self.bounce - 8.],
            (0x22, 0x1d96) => [2., -8.],
            (0x22, _) => [2., -10.],
            (_, 0x2366) => [-9., -16.],
            (_, 0x2af6) => [0., -6.],
            _ => [8., -16.],
        };
        [self.pos[0] + if self.left { -dx } else { dx }, self.pos[1] + dy]
    }
    /// `RenderAPet` for a battle.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw_fighter(
        &self,
        c: &mut Canvas,
        textures: &HashMap<String, TextureData>,
        camera: &Camera,
        owner: &Owner,
        db: &ItemDatabase,
        style: &crate::pet_battle::Style,
        ghosts: bool,
        time: Duration,
    ) {
        let Some(item) = db.records.get(usize::from(self.item)) else { return };
        let seed = db.records.get(usize::from(self.item) + 1);
        let mut look = self.look(owner, time.as_millis() as u64, ghosts);
        if style.first_frame {
            (look.frame, look.wing) = (0, 0);
        }
        if let Some((file, cell)) = style.cell {
            let Some(texture) = textures.get(file) else { return };
            Sprite {
                texture,
                size: [32.; 2],
                cell,
                at: look.at,
                anchor: Anchor::Bottom,
                scale: self.scale,
                tint: style.tint,
                angle: look.rotation,
                left: look.left,
            }
            .draw(c, camera);
        } else if self.class == SILKWORM {
            self.draw_worm(c, textures, camera, self.pos, owner, db, Some(style), time);
        } else if let Some(texture) = battle_sheet(item).and_then(|name| textures.get(name)) {
            self.draw_one(c, &Art { textures, texture, camera, seed, tint: style.tint }, look, owner, ghosts, time);
        }
        if let Some(target) = style.punch.filter(|_| self.item != 0x1a64) {
            self.draw_arm(c, textures, camera, target);
        }
    }

    /// `RenderPetArm`: the arm a pet punches with.
    fn draw_arm(
        &self,
        c: &mut Canvas,
        textures: &HashMap<String, TextureData>,
        camera: &Camera,
        target: [f32; 2],
    ) {
        let Some(arm) = textures.get("game/player_puncharm.rttex") else { return };
        let [x, y] = self.centre();
        let from = [x + if self.left { -2. } else { 2. }, y + 9.];
        let [dx, dy] = [target[0] - from[0], target[1] - from[1]];
        let grown = 0.25 - self.attack_time;
        let [w, h] = if grown >= 0. {
            [(grown * 6.).max(0.01), (grown * 4. * dx.hypot(dy) / 48.).max(0.01)]
        } else {
            [0.1; 2]
        };
        let pivot = camera.project(from);
        let [w, h] = [20. * w * camera.zoom, 48. * h * camera.zoom];
        // `140401a69`: the Living Dead Remote's pet has an arm of its own colour.
        let tint = crate::avatar_render::color(if self.item == 4332 { 0xd5bb_bfff } else { 0xc0d1_6aff });
        let dst = Rect { x: pivot[0] - w * 0.5, y: pivot[1], w, h };
        let src = Rect { x: 180., y: 0., w: 20., h: 48. };
        c.blit_rotated(arm, src, dst, tint, false, dy.atan2(dx).to_degrees() - 90., pivot);
    }

    fn draw_one(&self, c: &mut Canvas, art: &Art, look: Look, owner: &Owner, ghosts: bool, time: Duration) {
        const WHITE: [u8; 4] = [255; 4];
        let seed_tint = art.seed.map_or(WHITE, |s| crate::avatar_render::color(s.seed_color));
        let mut scale = self.scale;
        if matches!(self.class, 0xb | 0x1f | 0x20) {
            let percent = art.seed.map_or(100, |s| s.grow_time);
            scale *= if (21..=150).contains(&percent) { percent as f32 / 100. } else { 1. };
        }
        let [x, y] = look.at;
        let bounced = y + self.bounce * scale;
        let cell = [look.frame % 8, look.frame / 8];
        let base = Sprite {
            texture: art.texture,
            size: [32., 32.],
            cell,
            at: [x, bounced],
            anchor: Anchor::Bottom,
            scale,
            tint: WHITE,
            angle: look.rotation,
            left: look.left,
        };
        let centre = [x, y - (1. - scale) * 16. + (self.bounce - 8.) * scale];
        let mut put = |mut s: Sprite| {
            s.tint = std::array::from_fn(|i| (u16::from(s.tint[i]) * u16::from(art.tint[i]) / 255) as u8);
            s.draw(c, art.camera);
        };
        match self.class {
            // Two-colour wings: the row is the shape, cells 6 and 7 the head.
            0x19 | 0x1a => {
                let kind = (i32::from(self.item) - 0xf70) / 2;
                let shape = kind % 4;
                let [mut dx, mut dy] =
                    [[6., -14.], [12., -23.], [8., -22.], [7., -9.]].get(shape as usize).copied().unwrap_or([0., 0.]);
                if look.left {
                    dx = -dx;
                }
                match look.frame {
                    1 => dy += 1.,
                    2 => dy -= 1.,
                    _ => {}
                }
                let (sin, cos) = look.rotation.to_radians().sin_cos();
                let head = [x + (cos * dx - sin * dy) * scale, bounced + (cos * dy + sin * dx) * scale];
                put(Sprite { cell: [look.frame, shape], tint: seed_tint, ..base });
                put(Sprite { cell: [look.frame + 3, shape], ..base });
                let head = Sprite { at: head, anchor: Anchor::Centre, ..base };
                put(Sprite { cell: [6, kind / 4 % 4], tint: seed_tint, ..head });
                put(Sprite { cell: [7, kind / 4 % 4], ..head });
            }
            9 => {
                let (Some(wings), Some(body)) = (art.textures.get(DRAGON_WINGS), art.textures.get(DRAGON_BODY)) else {
                    return;
                };
                let side = if look.left { -scale } else { scale };
                let anchor = if look.wing == 1 { Anchor::Top } else { Anchor::Bottom };
                let wing = Sprite { texture: wings, size: [40., 32.], cell: [look.wing, 0], anchor, ..base };
                put(Sprite { at: [x + 11. * side, bounced - 17. * scale], tint: [200, 200, 200, 255], ..wing });
                put(Sprite { texture: body, size: [128., 32.], cell: [look.frame % 2, look.frame / 2], ..base });
                put(Sprite { at: [x + 5. * side, bounced - 16. * scale], ..wing });
            }
            0x17 if !ghosts => {}
            0x17 => put(Sprite { at: [x, y + self.bounce * scale * 0.5], scale: scale * 0.5, ..base }),
            0x1d => {
                put(Sprite { tint: seed_tint, ..base });
                put(Sprite { cell: [4, 0], ..base });
            }
            _ if (0x119c..=0x11a2).contains(&self.item) => {
                put(Sprite { tint: seed_tint, ..base });
                put(Sprite { cell: [look.frame % 8, 1], ..base });
            }
            2 | 6 | 0x12 => put(Sprite { at: centre, anchor: Anchor::Centre, left: false, ..base }),
            // The ball, then its rider upright on it.
            0xd => {
                let ball = Sprite { at: centre, anchor: Anchor::Centre, ..base };
                let rider = look.frame + 1;
                put(Sprite { cell: [0, 0], left: false, ..ball });
                put(Sprite { cell: [rider % 8, rider / 8], angle: 0., ..ball });
            }
            0x1e => {
                let sway = (time.as_millis() % 4000) as f32 / 4000. * std::f32::consts::TAU;
                let angle = sway.sin() * 20.;
                let y = y - (1. - scale) * 16.;
                put(Sprite { at: [x, y + self.bounce * scale], anchor: Anchor::Centre, angle, ..base });
                let end = (angle + if look.left { 45. } else { 135. }).to_radians();
                string(c, art.camera, [x + end.cos() * 16. * scale, y + end.sin() * 15. * scale], owner.hand(), 1, STRING);
            }
            0x22 => {
                let row = match self.item {
                    0x1d90 => 1,
                    0x1d94 => 2,
                    0x1d96 => 3,
                    _ => 0,
                };
                put(Sprite { cell: [look.frame % 8, row], ..base });
            }
            _ => {
                // CalculateRainbowShift(400): twice the renderer's hue clock.
                let rainbow = self.item == 0x1be0;
                let tint = if rainbow { crate::tile_visuals::rainbow_color(0, 0, time * 2) } else { WHITE };
                put(Sprite { tint, ..base });
                if self.class == 4 {
                    let cos = look.rotation.to_radians().cos();
                    let side = if look.left { 1. } else { -1. };
                    let from = [x + side * cos * 4. * scale, y - cos * (self.bounce + 16.) * scale];
                    string(c, art.camera, from, owner.hand(), 1, STRING);
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Look {
    frame: i32,
    /// Dragon wings only.
    wing: i32,
    at: [f32; 2],
    left: bool,
    rotation: f32,
}
struct Art<'a> {
    textures: &'a HashMap<String, TextureData>,
    texture: &'a TextureData,
    camera: &'a Camera,
    seed: Option<&'a ItemInfo>,
    /// Multiplies every sprite.
    tint: [u8; 4],
}
#[derive(Clone, Copy)]
enum Anchor {
    Top,
    Centre,
    Bottom,
}
#[derive(Clone, Copy)]
struct Sprite<'a> {
    texture: &'a TextureData,
    size: [f32; 2],
    cell: [i32; 2],
    at: [f32; 2],
    anchor: Anchor,
    scale: f32,
    tint: [u8; 4],
    angle: f32,
    left: bool,
}
impl Sprite<'_> {
    fn draw(self, c: &mut Canvas, camera: &Camera) {
        let [w, h] = self.size;
        let src = Rect { x: self.cell[0] as f32 * w, y: self.cell[1] as f32 * h, w, h };
        if src.x + w > self.texture.width as f32 || src.y + h > self.texture.height as f32 {
            return;
        }
        let pivot = camera.project(self.at);
        let [w, h] = [w, h].map(|v| v * self.scale * camera.zoom);
        let up = match self.anchor {
            Anchor::Top => 0.,
            Anchor::Centre => 0.5,
            Anchor::Bottom => 1.,
        };
        let dst = Rect { x: pivot[0] - w * 0.5, y: pivot[1] - h * up, w, h };
        c.blit_rotated(self.texture, src, dst, self.tint, self.left, self.angle, pivot);
    }
}
/// DrawLine(0xb4b4b4ff) of one screen pixel, from a kite to the hand.
const STRING: [u8; 4] = [180, 180, 180, 255];
/// `DrawLine` between two world points.
pub(crate) fn string(c: &mut Canvas, camera: &Camera, from: [f32; 2], to: [f32; 2], width: i32, colour: [u8; 4]) {
    let (a, b) = (camera.project(from), camera.project(to));
    let steps = (b[0] - a[0]).abs().max((b[1] - a[1]).abs()).clamp(1., 4096.) as i32;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let (x, y) = ((a[0] + (b[0] - a[0]) * t) as i32, (a[1] + (b[1] - a[1]) * t) as i32);
        for i in 0..width * width {
            c.pixel(x + i % width, y + i / width, colour);
        }
    }
}

#[path = "pet_files.rs"]
mod files;
#[path = "pet_objects.rs"]
mod objects;
#[path = "pet_own.rs"]
mod own;
#[path = "pet_silkworm.rs"]
pub(crate) mod silkworm;
#[path = "pet_sprites.rs"]
mod sprites;

#[cfg(test)]
#[path = "pet_tests.rs"]
mod tests;
