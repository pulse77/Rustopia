// SPDX-License-Identifier: MIT
//! ParticleV2 emitters of worn items whose render class starts them in its own code
//! (`AddClothingParticles`, `OnJump`, `OnLanding`, ... of 5.43 `code/game/AvatarRenderObjects`),
//! and of `AvatarRenderData::AddClothingParticles` (5.63 1403a90f0). Items described by an XML file
//! are in `item_particles`, punches in `punch_emitters`, hand items in `clothing::hand_emitters`.
//!
//! [`ROWS`] says which item runs which kind, when, and where beside its wearer. The kinds
//! themselves belong to `particle_v2`. A held emitter is asked for again on every update, so it
//! stops when its condition ends, the item comes off or the wearer is hidden (5.43
//! `ParticleSystem::ToggleEmitter`; 5.63 1409d36a0).
//!
//! Evidence. The conditions, places and intervals were read in 5.43. `AddClothingParticles` of these
//! items was then read in 5.63 (at +0x180 of the class) and agrees with their rows in when and
//! where: 5020, 9760, 10182, 10330, 10332, 10492, 10648, 10804, 10806, 10878, 10890, 10892, 10914,
//! 10990, 11008 (but not its respawn), 11050, 11132, 11134, 11164, 11168, 11290, 11294, 11302,
//! 11318, 11320, 11386, 11462, 11532, 11660, 11662, 11670, 11708, 11714, 11722, 11770, 11784,
//! 11870, 11904, 11988, 11996, 12042, 12182, 12190, 12234, 12236, 12268, 12372, 12632, 12636,
//! 12638, 12640 (0x58b and 0x58c), 12842, 12848, 12858, 12890, 12994, 13022, 13024, 13164, 13266,
//! 13372, 13394, 13432, 13434, 13580 and 13644; of 11288 the stamp only. Also 7196, 7214, 8588,
//! 9064, 9210, 9338, 9344, 10212, 10690, 10748, 11480, 11482, 12630, 13428, 13430, 13592, 13830 and
//! 14080. The numbers of the kinds
//! stand in that code only for 5020, 9760, 10182, 10330, 10332, 10492, 10648, 10804, 10806,
//! 10878, 10890, 11670, 11988, 7196, 7214, 8588, 9064, 9210, 9338, 9344, 10212, 10690 and 10748. For the others the kinds are 5.43 only, and so are all callbacks.
//!
//! Everything else is 5.43 only, unverified in 5.63. For these items the bytes of 5.63 1403a90f0
//! still hold the item number and the kind number, which says nothing about when or where: 4946,
//! 4948, 5264, 7296, 7298, 7350, 7396, 7412, 7584, 7650, 7652, 7734, 7834, 7912, 7918, 7948, 8356,
//! 8480, 8834, 8914, 9132, 9174, 9178, 9182, 9252, 9254, 9314, 9342, 9742 and 10184. Nothing here
//! was compared with the running game.
use crate::clothing::ancestral;
use crate::{
    avatar::Player,
    clothing::particles::Wearer,
    emotes::Rand,
    particle_v2::{
        Birth, Curve, Emit, EmitterVars, Field, Outbox, ParticleSettings, Recipe,
        settings::{ADDITIVE, PREMULTIPLIED, ParticleFn},
    },
};
use std::{
    f32::consts::TAU,
    sync::{Arc, LazyLock},
};

const HAT: usize = 0;
const SHIRT: usize = 1;
const PANTS: usize = 2;
const SHOES: usize = 3;
const FACE: usize = 4;
const LEGENDARY_OWL: u16 = 11142;
/// Kinds of ordered particles, which the system leaves to the item's class: it draws these in
/// `RenderAura`, `RenderBehind` or `RenderBackpack`, so behind the wearer. Only 0x285, 0x3d3 and
/// the front one of 0x5a0 and 0x5a1 are drawn in `RenderInFront`. Read from 5.43.
#[rustfmt::skip]
pub const UNDER: &[u32] = &[
    0x229, 0x2c2, 0x2f1, 0x2f2, 0x2f6, 0x309, 0x356, 0x364, 0x368, 0x3c0, 0x3d8, 0x3dd, 0x3fc, 0x3fd, 0x412, 0x45d,
    0x463, 0x472, 0x4b5, 0x51d, 0x51e, 0x536, 0x581, 0x58c, MATRIX_BACK, 0x5cb, 0x5ea, 0x67d, 0x696, 0x697,
    0x69b, 0x6bb, 0x6bf, 0x6c0, 0x6cd, 0x6fb, 0x6fc, 0x70c, 0x713, 0x714,
    // The mystic bows, the soul cannon, a trail of the lightning boots, Master Magic, and three pets.
    0x3f7, 0x3fb, 0x45e, 0x520, 0x544, 0x4ba, 0x5a9, 0x623,
];
const MATRIX_BACK: u32 = 0x5a0;
const HAND: usize = 5;
const BACK: usize = 6;
const HAIR: usize = 7;
const CHEST: usize = 8;
/// The tenth item's place in `Body::worn`.
const TENTH: usize = 9;

const RIFT_CAPE: u16 = crate::clothing::custom::RIFT_CAPE;
const RIFT_WINGS: u16 = crate::clothing::custom::RIFT_WINGS;
const DRAGON_AMULET: u16 = 9254;
/// The kinds whose class adds `m_offset`, the height of what carries the wearer, to their place.
/// The others stay on the ground (every `AddClothingParticles` of 5.43 and its emitter settings).
const LIFTED: &[u32] = &[
    0xe, 0xf, 0x10, 0x2d, 0x7c, 0x84, 0x95, 0xae, 0xc8, 0xdd, 0xfa, 0xfb, 0x101, 0x105, 0x106, 0x107, 0x108,
    0x113, 0x12e, 0x140, 0x142, 0x146, 0x14a, 0x18a, 0x18b, 0x1cc, 0x1cd, 0x1ce, 0x1d0, 0x1da, 0x1ea, 0x1eb,
    0x1f7, 0x1f8, 0x1f9, 0x1fa, 0x1fe, 0x1ff, 0x203, 0x204, 0x20f, 0x216, 0x217, 0x228, 0x229, 0x266, 0x267,
    0x268, 0x26c, 0x26d, 0x26e, 0x285, 0x295, 0x2c0, 0x2c1, 0x2c2, 0x2c3, 0x2de, 0x2df, 0x2e0, 0x2e1,
    0x2f6, 0x34b, 0x34c, 0x36f, 0x371, 0x373, 0x374, 0x3d1, 0x3d3, 0x3d4, 0x3d5, 0x3d7, 0x3d8, 0x3da, 0x3dd,
    0x3de, 0x40d, 0x45d, 0x462, 0x463, 0x464, 0x467, 0x469, 0x46b, 0x46c, 0x472, 0x482, 0x483, 0x489, 0x48a,
    0x48c, 0x495, 0x4b2, 0x4b3, 0x4b4, 0x4d2, 0x4ef, 0x4f0, 0x4fc, 0x519, 0x51d, 0x51e, 0x543, 0x565, 0x566,
    0x5a0, 0x5a1, 0x5d7, 0x5dd, 0x5e9, 0x5ea, 0x5eb, 0x5ed, 0x5ee, 0x619, 0x641, 0x643, 0x652, 0x653,
    0x66a, 0x66c, 0x66d, 0x675, 0x67a, 0x67c, 0x67d, 0x683, 0x695, 0x699, 0x6c4, 0x6c5, 0x6c6, 0x6c7, 0x6cd,
    0x6d5, 0x70b, 0x70c, 0x70d,
];
/// The kinds that run in `clothingParticleEmitters`, one for each slot. Whatever place their class
/// gives them, `AvatarRenderData` (5.43 140a24cd0) puts them where the wearer is drawn before they
/// emit, or 8 below the middle of the tile under somebody who sits or lies in bed; only
/// `m_offset` stays. Classes with `NeedParticleEmitterPositionOverride` (5.63 slot 0x200) keep
/// theirs and are not here. 0x294 takes the lift back itself.
const SLOT: &[u32] = &[
    0xa, 0xc, 0x10, 0x19, 0x1a, 0x20, 0x27, 0x29, 0x2a, 0x2d, 0x3b, 0x46, 0x7c, 0x7f, 0x8b, 0x95, 0x97, 0xa3,
    0xc4, 0xd5, 0xd6, 0xe4, 0xe5, 0x100, 0x101, 0x102, 0x103, 0x105, 0x106, 0x107, 0x108, 0x113, 0x127, 0x133,
    0x140, 0x144, 0x14e, 0x18b, 0x1cc, 0x1cd, 0x1ce, 0x1ea, 0x1f9, 0x203, 0x20f, 0x224, 0x228, 0x2a8, 0x2de,
    0x40d,
];
const WYVERN_WINGS: u16 = 11288;
const IMMORTAL_WINGS: u16 = 11588;
const STAR_AURA: u16 = 11352;
const PUMPKIN: u16 = 10166;
const PHOENIX_SICKLES: u16 = 13572;
const DYNAMITE_SPARKS: u16 = 13112;
/// `WINTER_ARMOUR`: trousers, shoes, hand and back that belong to shirt 9178.
const WINTER_ARMOUR: [(usize, u16); 4] = [(PANTS, 9180), (SHOES, 9174), (HAND, 9176), (BACK, 9172)];
/// The glow of Pure Being makes way for these.
const AURAS: &[(usize, u16)] = &[(SHIRT, 10810), (BACK, 10892), (BACK, 10644), (BACK, 9712), (BACK, 5020)];
/// The Tactical Stealth Espionage Device hides these.
const STEALTHY: &[(usize, u16)] = &[(SHIRT, 0x2740)];
const FIGHTERS: &[(usize, u16)] = &[(SHOES, 9136), (SHOES, 9138)];
/// The Soulforge Wings send nothing with this face.
const MASKED: &[(usize, u16)] = &[(FACE, 4288)];
/// Slots of `particle_v2::Key`: other effects use item ids times 16, or the top bit.
const SLOTS: u32 = 1 << 24;
const ARTIFACT: u32 = SLOTS + 0xffff;
const FLAGGED: u32 = SLOTS + 0xfffe;
/// The variant is the item's own id.
const ITEM: i32 = i32::MIN;
/// The variant is 1 while the wearer punches and 0 otherwise; the emitter stays the same one.
const PUNCHES: i32 = ITEM + 1;
/// The original rolls some odds once a frame; they are taken as sixty a second.
const FRAME: f32 = 1. / 60.;
/// The ticks `AddClothingParticles` gets from its caller.
const FAST: f32 = 0.1;
const SLOW: f32 = 0.3;

#[derive(Clone, Copy, Debug, PartialEq)]
enum When {
    // Held while true.
    Always,
    Moving,
    Still,
    /// Faster than this to either side.
    Sideways(f32),
    /// The same, once the wearer has neither risen, fallen nor landed for so many seconds.
    SidewaysAfter(f32, f32),
    /// Until then.
    Afloat(f32),
    /// The same, on the ground.
    Walking(f32),
    /// The same, and not in a punch.
    WalkingCalm(f32),
    Vertical,
    SidewaysOrAir,
    InAir,
    /// In the air in the pose of a jump, which swimming takes away.
    InDryAir,
    /// In the air with the cape or the wings open.
    Gliding,
    OnGround,
    Rising,
    NotRising,
    Punching,
    NotPunching,
    Dancing,
    DancingOrPunching,
    MovingOrDancing,
    WalkingStill,
    /// Standing idle for at least so many seconds.
    Rested(f32),
    /// For so many seconds after a respawn, and at any other time.
    Respawning(f32),
    Alive(f32),
    /// In the air after a jump, or moving faster than this to either side.
    SidewaysOrJump(f32),
    /// The same with any movement, and until the second this last gave is over.
    MovingOrJump,
    InJump,
    /// Anywhere but walking on the ground.
    StillOrAir,
    /// For so many seconds after a jump, and after one in the air.
    JumpedFor(f32),
    AirJumpedFor(f32),
    PunchingOrAirJumpedFor(f32),
    /// Held for the one update of an airborne jump: `m_bDoubleJumpActive` lives until the next
    /// step of gravity.
    Stamp,
    // Sent off each time it happens.
    DoubleJump,
    Jump,
    Landed,
    /// Not in the first second after a respawn.
    LandedAlive,
    /// On another block than the last one this was sent from; the place is the middle of the block.
    Step,
    /// The same, but only while its wearer walks.
    StepWalking,
    /// The first punch of a row, and every one of them.
    PunchStart,
    EachPunch,
    Respawned,
    /// The first movement after standing still, and the first step on the ground.
    Started,
    StartedWalking,
    /// Every so many seconds.
    Each(f32),
    /// The same, only while walking.
    EachWalking(f32),
    EachMoving(f32),
    /// The same, only in the air, moving to a side, standing still or punching.
    EachInAir(f32),
    EachSideways(f32),
    EachStill(f32),
    EachPunching(f32),
    /// One in so many frames.
    Chance(i32),
    ChanceWalking(i32),
    ChanceSidewaysOrAir(i32),
    ChanceInAir(i32),
    /// At the end of every second line of the typewriter, each 0.4 seconds of movement.
    Typed,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Turn {
    /// This, or its negative when looking left.
    Facing(f32),
    To(f32),
    /// Looking right, looking left.
    Side(f32, f32),
    /// Half a degree each millisecond.
    Spin,
    /// One of the nine planets of the Crown of the Cosmos, negative when looking right.
    Planet,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Speed {
    No,
    /// `m_scaleModifier` is the wearer's speed.
    Scale,
    /// `m_speedRef` is the direction of the speed.
    Reference,
    /// `m_speedRef` is the speed.
    Plain,
    /// `m_speedUpParticlesValue` is the direction times four.
    Orbit,
}
/// The settings a class writes with a callback of its own, for a direction and a speed.
type Own = fn(f32, [f32; 2]) -> ParticleFn;
/// The life a class writes into an endless emitter on every update, for a speed.
type Renewed = fn([f32; 2], &mut Rand) -> f32;

#[derive(Clone, Copy)]
struct Row {
    slot: usize,
    items: &'static [u16],
    kind: u32,
    when: When,
    /// From the middle of the feet. X points forward unless `fixed`.
    at: [f32; 2],
    fixed: bool,
    /// A random part of it is added to the place every time.
    jitter: [f32; 2],
    /// The place trails the speed by this share, at most 36 pixels.
    trail: [f32; 2],
    turn: Turn,
    /// From the place.
    target: Option<[f32; 2]>,
    variant: i32,
    /// The variant is 1 looking right and -1 looking left.
    sided: bool,
    feathered: bool,
    size: f32,
    tint: [f32; 3],
    /// Up to this many seconds pass before it starts.
    gap: f32,
    loud: bool,
    frames: Option<[i32; 2]>,
    /// One of that many pictures from there on, by chance.
    pictures: i32,
    interval: Option<[f32; 2]>,
    count: Option<i32>,
    /// A random number of particles instead; the upper end is left out.
    counts: Option<[i32; 2]>,
    emissions: Option<i32>,
    life: Option<f32>,
    renewed: Option<Renewed>,
    endless: bool,
    /// When it is not wanted it sends nothing more, but what it has sent stays with the wearer.
    pauses: bool,
    /// It repeats, or with `single` sends one emission, until its life ends.
    lasting: bool,
    single: bool,
    speed: Speed,
    own: Option<Own>,
    with: Option<(usize, u16)>,
    also: Option<(usize, u16)>,
    /// Not with any of these.
    without: &'static [(usize, u16)],
    /// Bits of the second state word: which are looked at, and what they must be.
    bits: [u32; 2],
    /// The same for `charFlagsMay2019`.
    may: [u32; 2],
    standing: bool,
    /// Only next to an artifact of the last level.
    ascended: bool,
    over: f32,
    /// `ToggleEmitter`: nothing is sent while the last one is still alive.
    waits: bool,
}
const fn row(slot: usize, items: &'static [u16], kind: u32, when: When, at: [f32; 2]) -> Row {
    Row {
        slot,
        items,
        kind,
        when,
        at,
        fixed: false,
        jitter: [0.; 2],
        trail: [0.; 2],
        turn: Turn::Facing(1.),
        target: None,
        variant: 0,
        sided: false,
        feathered: false,
        size: 1.,
        tint: [1.; 3],
        gap: 0.,
        loud: false,
        frames: None,
        pictures: 1,
        interval: None,
        count: None,
        counts: None,
        emissions: None,
        life: None,
        renewed: None,
        endless: false,
        pauses: false,
        lasting: false,
        single: false,
        speed: Speed::No,
        own: None,
        with: None,
        also: None,
        without: &[],
        bits: [0; 2],
        may: [0; 2],
        standing: false,
        waits: false,
        ascended: false,
        over: 0.,
    }
}
impl Row {
    const fn pauses(mut self) -> Self {
        self.pauses = true;
        self
    }
    const fn fixed(mut self) -> Self {
        self.fixed = true;
        self
    }
    const fn jitter(mut self, x: f32, y: f32) -> Self {
        self.jitter = [x, y];
        self
    }
    const fn trail(mut self, x: f32, y: f32) -> Self {
        self.trail = [x, y];
        self
    }
    const fn facing(mut self, by: f32) -> Self {
        self.turn = Turn::Facing(by);
        self
    }
    const fn to(mut self, angle: f32) -> Self {
        self.turn = Turn::To(angle);
        self
    }
    const fn side(mut self, right: f32, left: f32) -> Self {
        self.turn = Turn::Side(right, left);
        self
    }
    const fn spin(mut self) -> Self {
        self.turn = Turn::Spin;
        self
    }
    const fn planet(mut self) -> Self {
        self.turn = Turn::Planet;
        self
    }
    /// One of the two feathers of the Wings of Glory.
    const fn feathered(mut self) -> Self {
        self.feathered = true;
        self
    }
    const fn target(mut self, x: f32, y: f32) -> Self {
        self.target = Some([x, y]);
        self
    }
    const fn variant(mut self, id: i32) -> Self {
        self.variant = id;
        self
    }
    const fn sided(mut self) -> Self {
        self.sided = true;
        self
    }
    const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
    const fn tint(mut self, tint: [f32; 3]) -> Self {
        self.tint = tint;
        self
    }
    /// It starts with odds of one in `frames` each frame.
    const fn gap(mut self, frames: f32) -> Self {
        self.gap = 2. * frames * FRAME;
        self
    }
    const fn loud(mut self) -> Self {
        self.loud = true;
        self
    }
    const fn of(mut self, pictures: i32) -> Self {
        self.pictures = pictures;
        self
    }
    const fn frames(mut self, x: i32, y: i32) -> Self {
        self.frames = Some([x, y]);
        self
    }
    const fn every(mut self, low: f32, high: f32) -> Self {
        self.interval = Some([low, high]);
        self
    }
    const fn count(mut self, particles: i32) -> Self {
        self.count = Some(particles);
        self
    }
    const fn counts(mut self, low: i32, high: i32) -> Self {
        self.counts = Some([low, high]);
        self
    }
    /// One emission of so many particles, from an emitter that lives so long.
    const fn burst(mut self, particles: i32, seconds: f32) -> Self {
        self.single = true;
        self.lasting = true;
        self.count = Some(particles);
        self.life = Some(seconds);
        self
    }
    /// So many particles each interval, from an emitter that lives so long.
    const fn steady(mut self, particles: i32, wait: f32, seconds: f32) -> Self {
        self.lasting = true;
        self.count = Some(particles);
        self.interval = Some([wait, wait]);
        self.life = Some(seconds);
        self
    }
    /// So many particles each interval, without an end.
    const fn stream(mut self, particles: i32, wait: f32) -> Self {
        self.endless = true;
        self.count = Some(particles);
        self.interval = Some([wait, wait]);
        self
    }
    const fn emissions(mut self, number: i32) -> Self {
        self.emissions = Some(number);
        self
    }
    const fn life(mut self, seconds: f32) -> Self {
        self.life = Some(seconds);
        self
    }
    /// The emitter goes on; its particles take this life.
    const fn renewed(mut self, life: Renewed) -> Self {
        self.renewed = Some(life);
        self
    }
    const fn endless(mut self) -> Self {
        self.endless = true;
        self
    }
    const fn speed(mut self, speed: Speed) -> Self {
        self.speed = speed;
        self
    }
    const fn own(mut self, own: Own) -> Self {
        self.own = Some(own);
        self
    }
    const fn with(mut self, slot: usize, id: u16) -> Self {
        self.with = Some((slot, id));
        self
    }
    const fn also(mut self, slot: usize, id: u16) -> Self {
        self.also = Some((slot, id));
        self
    }
    const fn without(mut self, others: &'static [(usize, u16)]) -> Self {
        self.without = others;
        self
    }
    const fn bits(mut self, looked_at: u32, set: u32) -> Self {
        self.bits = [looked_at, set];
        self
    }
    const fn may(mut self, looked_at: u32, set: u32) -> Self {
        self.may = [looked_at, set];
        self
    }
    /// Not on a seat.
    const fn ascended(mut self) -> Self {
        self.ascended = true;
        self
    }
    /// The original never switches this one off: once started it runs out its life of so many
    /// seconds, and only then is the condition asked again.
    const fn over(mut self, seconds: f32) -> Self {
        self.over = seconds;
        self
    }
    const fn waits(mut self) -> Self {
        self.waits = true;
        self
    }
    const fn standing(mut self) -> Self {
        self.standing = true;
        self
    }
    /// Whether the emitter needs more than an [`Emit`] can say.
    fn special(&self) -> bool {
        self.frames.is_some()
            || self.interval.is_some()
            || self.count.is_some()
            || self.counts.is_some()
            || self.emissions.is_some()
            || self.life.is_some()
            || self.endless
            || self.moves()
    }
    /// Whether that depends on the wearer's speed.
    fn moves(&self) -> bool {
        self.speed != Speed::No || self.own.is_some() || self.renewed.is_some()
    }
    /// What the callbacks handed to `UpdateEmitterVars` write.
    fn adjust(&self, dir: f32, velocity: [f32; 2], vars: &mut EmitterVars, rand: &mut Rand) {
        if let Some([x, y]) = self.frames {
            let more = if self.pictures > 1 { rand.int(0, self.pictures) } else { 0 };
            vars.particles_frames = [x + more, y];
        }
        if let Some([low, high]) = self.interval {
            vars.randomize_interval = low != high;
            vars.emission_interval = low;
            (vars.interval_min, vars.interval_max) = (low, high);
        }
        if let Some(count) = self.count {
            vars.particles_per_emission = count;
        }
        if let Some(number) = self.emissions {
            vars.particles_to_emit = number;
            vars.inf_particles = false;
        }
        if let Some(life) = self.life {
            vars.life_time = life;
            vars.inf_life_time = false;
        }
        if let Some(renewed) = self.renewed {
            vars.life_time = renewed(velocity, rand);
        }
        if self.lasting {
            vars.inf_particles = true;
        }
        if self.single {
            (vars.check_particle_num_to_emit, vars.particles_to_emit) = (true, 1);
        }
        if self.endless {
            vars.inf_particles = true;
            vars.inf_life_time = true;
        }
        match self.speed {
            Speed::No => {}
            Speed::Scale => vars.scale_modifier = velocity,
            Speed::Plain => vars.speed_ref = velocity,
            Speed::Orbit => (vars.speed_up_particles, vars.speed_up_particles_value) = (true, 4. * dir),
            Speed::Reference => {
                let length = velocity[0].hypot(velocity[1]);
                vars.speed_ref = if length > 0. { velocity.map(|v| v / length) } else { [0.; 2] };
            }
        }
    }
    fn recipe(&self, dir: f32, velocity: [f32; 2]) -> Arc<Recipe> {
        let row = *self;
        let mut recipe = Recipe::new(self.kind);
        recipe.emitter = Box::new(move |vars, rand| {
            row.adjust(dir, velocity, vars, rand);
            if let Some([low, high]) = row.counts {
                vars.particles_per_emission = rand.int(low, high);
            }
        });
        if let Some(own) = self.own {
            recipe.particle = own(dir, velocity);
        }
        Arc::new(recipe)
    }
}

use crate::clothing::emitter_callbacks as look;
use Speed::{Orbit, Plain, Reference, Scale};
use When::*;

// The robot of the Bumble shoes; bits 6 to 8 are the three looks of 10044.
const ROBOT: u32 = 1 << 19;
const GOLD: u32 = 1 << 23;
const TEAL: u32 = 1 << 24;
const CHARGED: u32 = 1 << 21;
/// The Super Speeder at its fastest, in `charFlagsMay2019`.
const SPEEDING: u32 = 1 << 24;

static ROWS: &[Row] = &[
    // ---- Shoes ----
    // `RidingWorldLockRenderObject` and `DefaultVehicleRenderObject` (made at 5.63 14047c7c2), 5.43.
    row(SHOES, &[8898], 0x106, Moving, [0., 0.]).side(0., 180.),
    row(SHOES, &[8900], 0x107, Moving, [0., 0.]).side(0., 180.),
    row(SHOES, &[8902], 0x105, Moving, [0., 0.]).side(0., 180.),
    row(SHOES, &[8904], 0x108, Moving, [0., 0.]).side(0., 180.),
    row(SHOES, &[5422], 0x2d, Moving, [0., 0.]).side(0., 180.),
    row(SHOES, &[7432], 0x95, Moving, [0., 0.]).side(0., 180.),
    row(SHOES, &[7654], 0x95, Moving, [0., 0.]).side(0., 180.).count(2),
    row(SHOES, &[12042], 0x303, Sideways(0.1), [-4., -4.]),
    row(SHOES, &[10990], 0x303, Sideways(0.1), [-29., -4.]),
    row(SHOES, &[11356], 0x303, SidewaysAfter(0.1, 5.), [-10., -4.]),
    row(SHOES, &[11356], 0x3dd, Afloat(5.), [4., -6.]),
    row(SHOES, &[11356], 0x3dd, Afloat(5.), [-6., -6.]),
    row(SHOES, &[11356], 0x3dd, Afloat(5.), [23., -6.]),
    row(SHOES, &[11356], 0x3dd, Afloat(5.), [14., -6.]),
    row(SHOES, &[11356], 0x3de, Afloat(5.), [4., -1.]),
    row(SHOES, &[11356], 0x3de, Afloat(5.), [-6., -1.]),
    row(SHOES, &[11356], 0x3de, Afloat(5.), [23., -1.]),
    row(SHOES, &[11356], 0x3de, Afloat(5.), [14., -1.]),
    row(SHOES, &[8018, 9034], 0xdd, ChanceWalking(2), [0., 0.]).to(0.).speed(Scale),
    row(SHOES, &[9174], 0x128, EachWalking(FAST), [0., 0.]).to(0.).speed(Scale),
    row(SHOES, &[11168], 0x366, Sideways(0.1), [10., -4.]),
    row(SHOES, &[11784], 0x48b, Sideways(0.), [0., 0.]).facing(-1.).every(0.05, 0.2).count(2),
    row(SHOES, &[11468], 0x416, Sideways(0.), [-18., 2.]).without(&[(SHIRT, 5088)]),
    row(SHOES, &[11468], 0x415, Sideways(0.), [-18., 2.]).without(&[(SHIRT, 5088)]),
    row(SHOES, &[12888], 0x5d1, Step, [0., 0.]).to(0.),
    row(SHOES, &[10678], 0x295, Step, [0., 0.]).to(0.),
    row(SHOES, &[10678], 0x294, Walking(0.), [0., 0.]),
    row(SHOES, &[11700], 0x46b, Sideways(0.1), [-4., -11.]).jitter(0., 12.).every(0.05, 0.1),
    row(SHOES, &[11700], 0x46c, Sideways(0.1), [-4., -11.]).jitter(0., 12.),
    row(SHOES, &[12890], 0x5d7, Always, [9., 3.]).every(0.03, 0.1).count(2).endless().standing(),
    row(SHOES, &[11722], 0x46d, Always, [0., 10.]),
    row(SHOES, &[11722], 0x46e, Sideways(0.), [-18., 2.]),
    row(SHOES, &[11532], 0x426, Always, [-2., 8.]).standing(),
    row(SHOES, &[11532], 0x427, Dancing, [-2., 8.]).standing(),
    row(SHOES, &[11828], 0x4b1, Moving, [1., 0.]).frames(11, 18),
    row(SHOES, &[11830], 0x4b1, Moving, [1., 0.]).frames(11, 19),
    row(SHOES, &[11832], 0x4b1, Moving, [1., 0.]).frames(11, 20),
    row(SHOES, &[11834], 0x4b1, Moving, [1., 0.]).frames(13, 18),
    row(SHOES, &[11164], 0x364, Walking(0.), [-12., 0.]),
    row(SHOES, &[12878], 0x5cb, Walking(0.), [-16., 0.]).stream(1, 0.05).frames(22, 27).of(3),
    row(SHOES, &[11670], 0x46a, Landed, [0., 0.]).fixed().target(16., 0.),
    row(SHOES, &[11670], 0x46a, Landed, [0., 0.]).fixed().target(-16., 0.),
    row(SHOES, &[11670], 0x469, Walking(0.), [-20., -5.]).every(0.1, 0.1),
    row(SHOES, &[10688], 0x2a9, Landed, [0., 0.]).fixed().target(16., 0.),
    row(SHOES, &[10688], 0x2a9, Landed, [0., 0.]).fixed().target(-16., 0.),
    row(SHOES, &[10688], 0x2aa, Walking(0.), [-20., -5.]).every(0.1, 0.1),
    row(SHOES, &[12238], 0x4fd, Walking(0.1), [-32., 1.]).speed(Scale),
    row(SHOES, &[10492, 11382], 0x266, Walking(0.), [0., 0.]).variant(ITEM),
    row(SHOES, &[12268], 0x511, Moving, [-24., -4.]).without(&[(SHIRT, 5088)]),
    row(SHOES, &[12268], 0x510, Started, [-24., -4.]).without(&[(SHIRT, 5088)]),
    row(SHOES, &[12268], 0x512, Moving, [14., -16.]).without(&[(FACE, 4288)]),
    row(SHOES, &[11708], 0x483, Always, [0., 0.]),
    row(SHOES, &[11708], 0x482, Always, [0., 0.]),
    row(SHOES, &[7762], 0xc8, Chance(3), [0., 0.]).to(0.),
    row(SHOES, &[10878, 11904], 0x2e6, Walking(0.1), [0., 0.]).variant(ITEM),
    row(SHOES, &[10878, 11904], 0x2e7, Walking(0.1), [-16., 0.]).variant(ITEM),
    row(SHOES, &[13258, 13260], 0x62b, Walking(0.), [6., -5.]).every(0.1, 0.1).count(1),
    row(SHOES, &[13258], 0x62a, Jump, [-16., 0.]).variant(0),
    row(SHOES, &[13258], 0x62a, DoubleJump, [-16., 0.]).variant(0),
    row(SHOES, &[13260], 0x62a, Jump, [-16., 0.]).variant(1),
    row(SHOES, &[13260], 0x62a, DoubleJump, [-16., 0.]).variant(1),
    row(SHOES, &[10044], 0x1cc, Always, [0., 0.]).bits(1 << 6, 1 << 6),
    row(SHOES, &[10044], 0x1ce, Always, [0., 0.]).bits(1 << 7, 1 << 7),
    row(SHOES, &[10044], 0x1cd, Always, [0., 0.]).bits(1 << 8, 1 << 8),
    row(SHOES, &[10044], 0x1d0, EachWalking(FRAME), [0., 0.]).to(1.).frames(3, 11).bits(1 << 6, 1 << 6),
    row(SHOES, &[10044], 0x1d0, EachWalking(FRAME), [0., 0.]).to(2.).frames(10, 11).bits(1 << 7, 1 << 7),
    row(SHOES, &[10044], 0x1d0, EachWalking(FRAME), [0., 0.]).to(4.).frames(8, 10).bits(1 << 8, 1 << 8),
    row(SHOES, &[11628], 0x45d, Sideways(0.1), [8., 0.]),
    row(SHOES, &[10890], 0x2f6, Sideways(0.1), [-25., -5.]),
    row(SHOES, &[11140], 0x36f, Walking(0.), [-12., 0.]),
    row(SHOES, &[11140], 0x371, Walking(0.), [-8., 30.]),
    row(SHOES, &[11140], 0x373, Walking(0.), [-26., 19.]).facing(-1.),
    row(SHOES, &[11140], 0x374, StartedWalking, [0., -29.]),
    row(SHOES, &[12636], 0x581, Sideways(0.), [-20., -5.]).may(SPEEDING, 0).standing().without(&[(PANTS, 3464)]),
    row(SHOES, &[12636], 0x582, Always, [-16., -8.]).may(SPEEDING, SPEEDING).standing().without(&[(PANTS, 3464)]),
    row(SHOES, &[12636], 0x582, Always, [16., -8.]).may(SPEEDING, SPEEDING).standing().without(&[(PANTS, 3464)]),
    // `LightningBootsRenderObject::AddClothingParticles`, 5.43 1407d33a0: two trails of light.
    // Both Clam Cruisers, 5.43 `ClamCruiserRenderObject::AddClothingParticles`.
    row(SHOES, &[11306, 11308], 0x3b1, Walking(0.), [8., 2.]).variant(ITEM).speed(Plain).without(STEALTHY).standing(),
    row(SHOES, &[11306, 11308], 0x3af, Landed, [0., 0.]).variant(ITEM).without(STEALTHY).standing(),
    row(SHOES, &[11306, 11308], 0x3b0, Landed, [0., 0.]).variant(ITEM).without(STEALTHY).standing(),
    row(SHOES, &[12344, 12346], 0x51d, Moving, [0., -16.]).variant(ITEM).speed(Plain),
    row(SHOES, &[12344, 12346], 0x51e, Moving, [0., -16.]).variant(ITEM).speed(Plain),
    row(SHOES, &[13644], 0x695, Walking(0.1), [0., -8.]).jitter(0., 6.).every(0.05, 0.1).count(2).endless().own(snow_spray),
    row(SHOES, &[14076], 0x6fa, EachMoving(0.1), [0., 0.]).emissions(1).count(1).speed(Plain).own(chill),
    row(SHOES, &[7384], 0x8b, Moving, [-13., -6.]).side(270., 90.).bits(ROBOT, 0).without(&[(PANTS, 3464)]),
    row(SHOES, &[7384], 0x8b, Moving, [-13., 0.]).side(270., 90.).bits(ROBOT, 0).with(PANTS, 3464),
    row(SHOES, &[8356], 0xe5, Always, [0., 0.]).side(0., 180.).tint([1., 1., 0.]),
    row(SHOES, &[8834], 0x103, Always, [0., 0.]),
    row(SHOES, &[4948], 0xa, Moving, [-13., -5.]).side(270., 90.),
    row(SHOES, &[9252], 0x133, Moving, [-15., 0.]).side(270., 90.),
    row(SHOES, &[7298], 0x7e, Always, [0., 0.]).side(90., 270.).standing(),
    row(SHOES, &[7296], 0x7f, Always, [0., 0.]).side(90., 270.).standing(),
    row(SHOES, &[7918], 0x7f, Always, [34., 2.]).side(43., 42.).standing(),
    row(SHOES, &[13564], 0x67b, SidewaysOrJump(0.1), [-10., -4.]).facing(-1.).stream(2, 0.05).own(look::fabulous_puff),
    row(SHOES, &[13564], 0x67a, Always, [0., 0.]).stream(2, 0.7).own(look::fabulous_rays),
    row(SHOES, &[13966], 0x6d2, SidewaysOrJump(0.1), [-10., -4.]).facing(-1.).stream(2, 0.05).own(look::koach_puff),
    row(SHOES, &[13940, 13942], 0x6c8, LandedAlive, [0., 0.]).burst(3, 0.5).counts(3, 5).own(look::waves),
    row(SHOES, &[13498], 0x675, Sideways(0.), [-12., -6.]).stream(1, 0.03).own(look::fruit_trail),
    row(SHOES, &[13604], 0x683, Walking(0.), [-20., 0.]).stream(3, 0.1).own(look::wake),
    row(SHOES, &[13604], 0x684, Landed, [6., 0.]).fixed().to(1.).burst(5, 0.5).own(look::splash::<true>),
    row(SHOES, &[13604], 0x684, Landed, [-6., 0.]).fixed().to(-1.).burst(5, 0.5).own(look::splash::<false>),
    row(SHOES, &[13642], 0x692, Walking(0.), [-15., -4.]).facing(-1.).stream(2, 0.05).own(look::lembuswana_puff),
    row(SHOES, &[13642], 0x694, InJump, [0., -22.]).stream(1, 0.5).own(look::back_rays::<10, 2, 11>),
    row(SHOES, &[14048], 0x6ed, StillOrAir, [0., 0.]).stream(2, 0.1).own(look::throne_sparkles),
    row(SHOES, &[14048], 0x6ee, InAir, [-2., -13.5]).jitter(4., 0.).fixed().stream(2, 0.025).own(look::throne_embers),
    row(SHOES, &[13406], 0x654, MovingOrJump, [23., -27.]).steady(1, 0.3, 1.).own(look::train_smoke),
    // ---- Trousers ----
    row(PANTS, &[4946], 0xc, OnGround, [0., 0.]).side(90., 270.).standing(),
    row(PANTS, &[10914], 0x2f9, Walking(0.), [2., -16.]),
    row(PANTS, &[10914], 0x2fa, Walking(0.), [2., -16.]),
    row(PANTS, &[10914], 0x2f8, Always, [0., -16.]).without(AURAS),
    // ---- Hand ----
    row(HAND, &[12176], 0x4e3, WalkingCalm(0.), [-32., 0.]),
    // Ice Dragon Scythe, 5.63 1401e2d10 with the kind from 1401b97d0.
    row(HAND, &[11464], 0x409, OnGround, [0., 0.]),
    // ---- Back ----
    row(TENTH, &[13680], 0x69b, Always, [0., 0.]).stream(1, 0.4).own(look::eldritch_flame),
    row(BACK, &[9428], 0x14e, Always, [0., 0.]),
    row(BACK, &[10754], 0x2d5, DoubleJump, [0., 24.]),
    row(BACK, &[12306], 0x51b, Stamp, [0., 0.]),
    row(BACK, &[12638], 0x58a, Stamp, [0., -12.]),
    row(BACK, &[11664, 11666], 0x465, DoubleJump, [0., 0.]),
    row(BACK, &[12414], 0x552, Stamp, [0., 0.]).over(1.1),
    row(BACK, &[12848], 0x599, Stamp, [0., 0.]),
    row(BACK, &[12848], 0x59a, Stamp, [0., 0.]),
    row(BACK, &[12174], 0x4e0, Always, [0., 0.]),
    row(BACK, &[13266], 0x624, InAir, [0., 0.]),
    row(BACK, &[12234], 0x504, DoubleJump, [0., 0.]).fixed().target(20., -30.).count(6).emissions(1),
    row(BACK, &[12234], 0x504, DoubleJump, [0., 0.]).fixed().target(-20., -30.).count(6).emissions(1),
    row(BACK, &[12354], 0x536, Always, [0., 0.]).to(0.),
    row(BACK, &[12406], 0x543, Moving, [0., -16.]),
    row(BACK, &[10892], 0x2f1, Always, [0., -22.]),
    row(BACK, &[10892], 0x2f2, Always, [0., -8.]),
    row(BACK, &[11386], 0x3fc, EachPunch, [0., -24.]),
    row(BACK, &[11386], 0x3fd, Punching, [0., -4.]),
    row(BACK, &[12376], 0x52c, Moving, [-20., 0.]),
    row(BACK, &[12376], 0x52c, InAir, [20., 0.]),
    row(BACK, &[11350, 12856], 0x3db, Moving, [-15., -10.]).variant(ITEM),
    row(BACK, &[11350, 12856], 0x3db, Vertical, [15., -10.]).variant(ITEM),
    row(BACK, &[11350, 12856], 0x3dc, Stamp, [0., 0.]).variant(ITEM),
    row(BACK, &[11870, 13434], 0x4b6, Moving, [-15., -10.]).variant(ITEM),
    row(BACK, &[11870, 13434], 0x4b6, Vertical, [15., -10.]).variant(ITEM),
    row(BACK, &[11870, 13434], 0x4b7, Stamp, [0., 0.]).variant(ITEM),
    row(BACK, &[13140], 0x600, Moving, [-15., -10.]),
    row(BACK, &[13140], 0x601, Stamp, [0., 0.]),
    row(BACK, &[10182], 0x203, MovingOrDancing, [0., 0.]),
    row(BACK, &[10182], 0x204, DoubleJump, [0., 0.]),
    row(BACK, &[13228], 0x618, Stamp, [0., -6.]).frames(6, 5).steady(1, 0.5, 1.).over(1.),
    row(BACK, &[13228], 0x619, Moving, [0., -16.]).every(0.15, 0.15).count(2).endless(),
    // As the wings look before a message of the server changes them.
    row(BACK, &[13106], 0x5f8, Stamp, [0., -6.]).frames(0, 4).steady(1, 0.5, 0.75).over(0.75),
    row(BACK, &[13106], 0x5f9, DoubleJump, [0., -6.]).every(0.5, 0.5).count(8).emissions(8).life(0.4).feathered(),
    row(BACK, &[11992], 0x4d2, Moving, [-16., -16.]).fixed().spin(),
    row(BACK, &[11314], 0x3c0, Rested(5.), [-8., -38.]).to(0.).every(0.25, 0.25).over(0.8),
    row(BACK, &[9408], 0x146, Always, [0., -6.]).to(0.),
    row(BACK, &[9408], 0x14a, Jump, [0., 0.]).to(0.),
    // From `RenderBehind`, which runs for the shadow and for the wearer.
    row(BACK, &[10054], 0x1da, EachWalking(FRAME), [0., 0.]).to(0.),
    row(BACK, &[10054], 0x1da, EachWalking(FRAME), [0., 0.]).to(0.),
    // The original waits 450 ms give or take 200, or 100 ms and -50 to 100 more.
    // The figure of Diamond Dust, 5.43 `DiamondDustRenderObject::AddClothingParticles`. Its shine
    // starts anew each time it ends.
    row(CHEST, &[10412], 0x244, Each(1.), [0., 0.]).to(0.).may(1 << 10, 1 << 10),
    row(CHEST, &[10412], 0x243, Moving, [0., 0.]).side(0., 1.).may(1 << 10, 1 << 10),
    row(CHEST, &[10412], 0x261, Moving, [0., 0.]).side(0., 1.).may(1 << 10, 1 << 10),
    row(BACK, &[10426], 0x247, EachWalking(0.45), [0., 0.]).facing(-1.).without(&[(SHOES, 9136)]),
    row(BACK, &[10426], 0x248, EachWalking(0.125), [0., 0.]).facing(-1.).without(&[(SHOES, 9136)]),
    row(BACK, &[10426], 0x249, EachWalking(0.125), [0., 0.]).facing(-1.).without(&[(SHOES, 9136)]),
    // `CoveredCapeRenderObject`, 5.43.
    row(BACK, &[8576, 8578, 8580, 8582], 0x101, Gliding, [0., 0.]).to(0.),
    row(BACK, &[10426], 0x24e, EachStill(0.125), [0., 0.]).without(&[(SHOES, 9136)]),
    row(BACK, &[10426], 0x24c, EachPunching(0.225), [-10., -60.]).to(0.).without(&[(SHOES, 9136)]),
    row(BACK, &[10426], 0x24c, EachPunching(0.225), [-30., -42.]).to(0.).without(&[(SHOES, 9136)]),
    row(BACK, &[10426], 0x24c, EachPunching(0.225), [-40., -12.]).to(0.).without(&[(SHOES, 9136)]),
    row(BACK, &[11462], 0x412, Stamp, [0., 0.]),
    row(BACK, &[11462], 0x413, Stamp, [0., 0.]),
    row(BACK, &[11462], 0x414, Moving, [0., -24.]),
    row(BACK, &[12996], 0x5dc, InAir, [0., -6.]),
    row(BACK, &[12864], 0x5a1, Sideways(0.), [0., -12.]),
    row(BACK, &[12864], 0x5a0, Sideways(0.), [0., -12.]),
    row(BACK, &[11790], 0x489, Stamp, [0., -12.]),
    row(BACK, &[11790], 0x48a, Stamp, [0., -12.]),
    row(BACK, &[11766], 0x495, Sideways(0.), [16., -14.]).facing(-1.).every(0.05, 0.3),
    row(BACK, &[11050], 0x31a, Always, [0., -16.]),
    row(BACK, &[11050], 0x319, Always, [0., -16.]),
    row(BACK, &[11050], 0x31b, DoubleJump, [0., -16.]),
    row(BACK, &[11050], 0x31c, DoubleJump, [0., -16.]),
    row(BACK, &[12892], 0x5d5, Stamp, [0., -16.]),
    row(BACK, &[12892], 0x5d4, Stamp, [0., -16.]),
    row(BACK, &[12892], 0x5d3, Moving, [-9., -8.]).speed(Reference),
    row(BACK, &[12892], 0x5d2, Moving, [-9., -8.]),
    row(BACK, &[11588], 0x457, InAir, [0., -20.]),
    row(BACK, &[12418], 0x565, Moving, [-48., -8.]),
    row(BACK, &[12418], 0x566, Moving, [-16., 0.]),
    row(BACK, &[10188], 0x1f7, Always, [0., 0.]),
    row(BACK, &[10188], 0x1f8, Always, [0., 0.]),
    row(BACK, &[10188], 0x1f9, Moving, [0., 0.]),
    row(BACK, &[10188], 0x1fa, Stamp, [0., 0.]),
    row(BACK, &[10684], 0x2a3, Moving, [-12., -32.]),
    row(BACK, &[10684], 0x2a4, Moving, [-12., -32.]),
    row(BACK, &[7734], 0xc4, DoubleJump, [0., 0.]),
    row(BACK, &[7834], 0xa3, DoubleJump, [0., 0.]),
    row(BACK, &[7412], 0xa0, SidewaysOrAir, [-6., 0.]),
    row(BACK, &[9182], 0x12c, SidewaysOrAir, [-6., 0.]),
    row(BACK, &[8914], 0xe4, Always, [0., 0.]).side(0., 180.).tint([1., 1., 0.]),
    row(BACK, &[9172], 0x127, Moving, [0., 7.]).side(180., 0.).trail(-0.3, -0.3),
    row(BACK, &[10148], 0x1ea, Moving, [0., 11.]).side(180., 0.).trail(-0.2, -0.2).variant(ITEM),
    row(BACK, &[10148], 0x1eb, Moving, [0., 11.]).side(180., 0.).trail(-0.2, -0.2).variant(ITEM),
    row(BACK, &[11378], 0x40d, Moving, [0., 11.]).side(180., 0.).trail(-0.2, -0.2).variant(ITEM),
    row(BACK, &[11378], 0x1eb, Moving, [0., 11.]).side(180., 0.).trail(-0.2, -0.2).variant(ITEM),
    row(BACK, &[10184], 0x207, Each(SLOW), [-20., 0.]).jitter(40., -30.).to(0.).target(0., -60.),
    row(BACK, &[9760], 0x18b, InDryAir, [0., 0.]).to(0.),
    row(BACK, &[9760], 0x18a, Jump, [-30., -52.]).fixed().to(1.),
    row(BACK, &[9760], 0x18a, Jump, [30., -52.]).fixed().to(0.),
    row(BACK, &[10180], 0x1fe, Jump, [-30., -52.]).fixed().to(1.),
    row(BACK, &[10180], 0x1fe, Jump, [30., -52.]).fixed().to(0.),
    // Every 100 to 200 ms.
    row(BACK, &[10180], 0x1ff, EachWalking(0.15), [16., -16.]).fixed().to(0.),
    row(BACK, &[10180], 0x1ff, EachInAir(0.15), [32., 0.]).fixed().to(0.),
    row(BACK, &[5020], 0x10, Always, [0., 0.]).to(0.),
    row(BACK, &[5020], 0xe, Jump, [0., 0.]).to(90.).loud(),
    row(BACK, &[5020], 0xf, Jump, [0., 0.]).to(90.).loud(),
    row(BACK, &[10726], 0x2d6, Sideways(0.), [0., 0.]).facing(-1.).every(0.05, 0.2).count(2),
    row(BACK, &[10332], 0x228, Always, [0., 0.]),
    row(BACK, &[10332], 0x229, Always, [0., 0.]),
    row(BACK, &[12842], 0x5ad, Stamp, [0., 0.]),
    row(BACK, &[11660, 11662], 0x45a, Always, [0., 0.]).variant(ITEM),
    row(BACK, &[11660, 11662], 0x458, OnGround, [0., 0.]).to(0.).variant(ITEM),
    row(BACK, &[11660, 11662], 0x45b, Jump, [0., 0.]).to(0.).variant(ITEM),
    row(BACK, &[11662], 0x45b, DoubleJump, [0., 0.]).to(1.).variant(ITEM).life(1.).count(7).emissions(1),
    row(BACK, &[11662], 0x459, DoubleJump, [0., 0.]).variant(ITEM),
    row(BACK, &[11288], 0x395, Stamp, [0., -12.]),
    // Both run only during the air jump.
    row(BACK, &[10534], 0x267, Stamp, [-8., -16.]),
    row(BACK, &[10534], 0x268, Stamp, [0., -16.]),
    row(BACK, &[10806, 13432], 0x2de, Still, [0., 0.]).variant(ITEM),
    row(BACK, &[10806, 13432], 0x2e1, Moving, [0., 0.]).side(0., 1.).variant(ITEM).pauses(),
    row(BACK, &[10806, 13432], 0x2df, Moving, [0., 0.]).side(0., 1.).variant(ITEM).pauses(),
    row(BACK, &[10806, 13432], 0x2e0, DoubleJump, [0., 0.]).variant(ITEM),
    row(BACK, &[12640], 0x58b, OnGround, [0., 6.]),
    row(BACK, &[13062], 0x5f5, DoubleJump, [0., 0.]),
    row(BACK, &[12640], 0x58c, DoubleJump, [0., -16.]),
    row(BACK, &[11300], 0x3aa, Stamp, [0., 0.]),
    row(BACK, &[11300], 0x3ab, Stamp, [0., 0.]),
    row(BACK, &[13408], 0x656, Always, [0., -16.]),
    row(BACK, &[11294], 0x39f, WalkingStill, [0., 0.]),
    row(BACK, &[11294], 0x39d, WalkingStill, [0., 0.]),
    row(BACK, &[11294], 0x3a0, Moving, [0., 0.]),
    row(BACK, &[11294], 0x39e, Moving, [0., 0.]).frames(5, 10),
    row(BACK, &[11294], 0x3a1, Stamp, [0., 0.]),
    row(BACK, &[10718], 0x2c0, NotRising, [14., -12.]),
    row(BACK, &[10718], 0x2c0, NotRising, [-16., -12.]),
    row(BACK, &[10718], 0x2c1, NotRising, [14., -6.]),
    row(BACK, &[10718], 0x2c1, NotRising, [-16., -6.]),
    row(BACK, &[10718], 0x2c2, Rising, [14., -12.]),
    row(BACK, &[10718], 0x2c2, Rising, [-16., -12.]),
    row(BACK, &[10718], 0x2c3, Jump, [16., 8.]),
    row(BACK, &[10718], 0x2c3, Jump, [-16., 8.]),
    row(BACK, &[11290], 0x396, Punching, [0., -18.]),
    row(BACK, &[11290], 0x397, Punching, [0., -10.]),
    row(BACK, &[11290], 0x398, Moving, [-16., -14.]).every(0.05, 0.1),
    row(BACK, &[13960], 0x6cb, Jump, [0., -8.]).emissions(1).count(1).life(1.5).own(halo),
    row(BACK, &[13960], 0x6cc, DoubleJump, [0., -32.]).emissions(1).count(30).life(0.4).own(feathers),
    row(BACK, &[13372], 0x653, Stamp, [0., -16.]).own(bolts),
    row(BACK, &[13372], 0x652, DoubleJump, [0., -16.]).own(flash),
    row(BACK, &[13408], 0x657, Always, [0., -32.]).own(look::slow_rays::<13, 7>),
    row(BACK, &[13714], 0x697, Moving, [0., -12.]).stream(8, 0.025).own(look::light_trail),
    row(BACK, &[13692], 0x698, InAir, [0., -6.]).steady(1, 0.5, 0.75).own(look::back_rays::<10, 15, 10>),
    // Without an interval, so once a frame.
    row(BACK, &[13692], 0x699, InAir, [0., 0.]).stream(1, 0.).own(look::dune_sparkles),
    row(BACK, &[13898, 13900], 0x6be, Stamp, [0., -16.]).burst(1, 0.75).own(look::back_rays::<11, 2, 7>),
    row(BACK, &[13898], 0x6bd, Stamp, [0., -16.]).burst(1, 1.5).own(look::petal_stamp::<0>),
    row(BACK, &[13900], 0x6bd, Stamp, [0., -16.]).burst(1, 1.5).own(look::petal_stamp::<1>),
    row(BACK, &[13898, 13900], 0x6bc, InAir, [0., -16.]).stream(1, 0.5).own(look::back_rays::<11, 2, 7>),
    row(BACK, &[13898], 0x6bb, SidewaysOrAir, [4., -4.])
        .jitter(-8., -24.)
        .steady(1, 0.05, 0.8)
        .own(look::petals::<1>),
    row(BACK, &[13900], 0x6bb, SidewaysOrAir, [4., -4.])
        .jitter(-8., -24.)
        .steady(1, 0.05, 0.8)
        .own(look::petals::<2>),
    row(BACK, &[13938], 0x6c4, JumpedFor(1.), [-24., 0.]).fixed().burst(1, 1.1).own(look::forge_line).without(MASKED),
    row(BACK, &[13938], 0x6c4, JumpedFor(1.), [24., 0.]).fixed().burst(1, 1.1).own(look::forge_line).without(MASKED),
    row(BACK, &[13938], 0x6c5, JumpedFor(1.), [0., 0.]).burst(1, 1.1).own(look::forge_thrust).without(MASKED),
    row(BACK, &[13938], 0x6c6, JumpedFor(0.68), [0., 4.]).steady(1, 0.15, 0.7).own(look::forge_trail).without(MASKED),
    row(BACK, &[13938], 0x6c7, AirJumpedFor(0.35), [0., -14.]).burst(1, 0.4).own(look::forge_circle).without(MASKED),
    row(BACK, &[13458], 0x66c, Jump, [-24., -40.]).fixed().to(0.).own(look::spirit_flash::<false, 8>),
    row(BACK, &[13458], 0x66c, Jump, [26., -40.]).fixed().to(-1.).own(look::spirit_flash::<true, 8>),
    row(BACK, &[13458], 0x66d, Jump, [-8., -32.]).fixed().to(0.).own(look::spirit_smoke::<false, 24>),
    row(BACK, &[13458], 0x66d, Jump, [8., -32.]).fixed().to(-1.).own(look::spirit_smoke::<true, 24>),
    row(BACK, &[13458], 0x66a, Jump, [-16., 0.]).fixed().to(0.).own(look::spirit_ground::<false, 25>),
    row(BACK, &[13458], 0x66a, Jump, [12., 0.]).fixed().to(-1.).own(look::spirit_ground::<true, 25>),
    row(BACK, &[13460], 0x66c, Jump, [-24., -40.]).fixed().to(0.).own(look::spirit_flash::<false, 10>),
    row(BACK, &[13460], 0x66c, Jump, [26., -40.]).fixed().to(-1.).own(look::spirit_flash::<true, 10>),
    row(BACK, &[13460], 0x66d, Jump, [-8., -32.]).fixed().to(0.).own(look::spirit_smoke::<false, 26>),
    row(BACK, &[13460], 0x66d, Jump, [8., -32.]).fixed().to(-1.).own(look::spirit_smoke::<true, 26>),
    row(BACK, &[13460], 0x66a, Jump, [-16., 0.]).fixed().to(0.).own(look::spirit_ground::<false, 27>),
    row(BACK, &[13460], 0x66a, Jump, [12., 0.]).fixed().to(-1.).own(look::spirit_ground::<true, 27>),
    row(BACK, &[14004], 0x6df, Moving, [-10., -22.])
        .fixed()
        .stream(1, 0.2)
        .every(0.2, 0.25)
        .own(look::bat_feathers::<16>),
    row(BACK, &[14006], 0x6df, Moving, [-10., -22.])
        .fixed()
        .stream(1, 0.2)
        .every(0.2, 0.25)
        .own(look::bat_feathers::<18>),
    row(BACK, &[14288], 0x713, Always, [0., -12.]).steady(1, 1.3, 3.).own(look::tendril_aura::<3>),
    row(BACK, &[14290], 0x713, Always, [0., -12.]).steady(1, 1.3, 3.).own(look::tendril_aura::<0>),
    row(BACK, &[14288], 0x714, InAir, [0., -12.]).steady(1, 0.5, 0.75).own(look::tendril_rays::<4>),
    row(BACK, &[14290], 0x714, InAir, [0., -12.]).steady(1, 0.5, 0.75).own(look::tendril_rays::<1>),
    row(BACK, &[7196], 0x84, SidewaysOrAir, [-6., 0.]).target(0., 0.).to(0.),
    row(BACK, &[7214], 0x7c, SidewaysOrAir, [0., 0.]).target(0., 0.).to(0.),
    row(BACK, &[9064], 0x113, Moving, [0., 7.]).side(180., 0.).trail(-0.3, -0.3),
    row(BACK, &[9210], 0x12e, Always, [0., -16.]).to(0.),
    row(BACK, &[11482], 0x423, Punching, [0., -8.]).without(STEALTHY),
    // ---- Hat ----
    row(HAT, &[12188], 0x4fe, Always, [0., -16.]),
    row(HAT, &[12372], 0x53c, Moving, [0., -32.]),
    row(HAT, &[11244], 0x380, StepWalking, [0., -16.]).to(0.),
    row(HAT, &[11672], 0x467, Sideways(0.), [-6., -32.]),
    row(HAT, &[11996], 0x4d4, Walking(0.1), [0., 0.]).speed(Scale).with(SHIRT, 11998),
    row(HAT, &[12632], 0x587, Punching, [0., -12.]).standing(),
    row(HAT, &[12632], 0x588, Punching, [0., -10.]).standing(),
    row(HAT, &[12632], 0x589, Stamp, [0., 0.]).standing(),
    row(HAT, &[13164], 0x60e, Moving, [-5., -20.]).variant(ITEM).steady(8, 0.02, 0.5),
    row(HAT, &[12994], 0x5dd, Always, [0., -52.]),
    row(HAT, &[13580], 0x67c, Punching, [0., -30.]).over(1.01),
    row(HAT, &[13580], 0x67d, Punching, [0., -30.]).over(1.01),
    row(HAT, &[8486], 0xfa, Always, [-4., -40.]).to(30.),
    row(HAT, &[8486], 0xfb, Chance(9), [-4., -40.]).to(0.),
    row(HAT, &[11320], 0x3c6, Moving, [-29., 0.]),
    row(HAT, &[11320], 0x3c7, Moving, [-29., 0.]),
    row(HAT, &[11466], 0x40f, Always, [0., -8.]),
    row(HAT, &[11466], 0x40e, Punching, [0., -48.]),
    row(HAT, &[11626], 0x462, Punching, [0., -32.]).over(1.01),
    row(HAT, &[11626], 0x463, Punching, [0., -32.]).over(1.01),
    row(HAT, &[11626], 0x464, EachPunch, [0., -32.]).waits(),
    row(HAT, &[13050], 0x5e9, Punching, [0., -32.]).over(1.01),
    row(HAT, &[13050], 0x5ea, Punching, [0., -32.]).over(1.01),
    row(HAT, &[13050], 0x5eb, EachPunch, [0., -32.]).waits(),
    row(HAT, &[10804], 0x2dd, Sideways(0.), [0., 0.]).facing(-1.).every(0.05, 0.2).count(2),
    row(HAT, &[11132], 0x34d, Moving, [0., -45.]).side(0., 180.),
    row(HAT, &[10330], 0x224, Always, [0., -21.]),
    row(HAT, &[10330], 0x241, Moving, [-8., 0.]),
    row(HAT, &[10330], 0x242, Moving, [-8., 0.]),
    row(HAT, &[11116], 0x350, Walking(0.1), [-29., 0.]),
    // These three count from where the crown was drawn, `crownPos`.
    row(HAT, &[11116], 0x354, Walking(0.1), [0., -16.]),
    row(HAT, &[11116], 0x353, WalkingStill, [0., -16.]),
    row(HAT, &[11116], 0x355, Always, [0., -32.]),
    row(HAT, &[11116], 0x356, Landed, [0., 0.]),
    row(HAT, &[11116], 0x357, Landed, [0., 0.]),
    row(HAT, &[11116], 0x358, Landed, [0., 0.]),
    // These three count from where the hat was drawn, 16 pixels above the feet (`hatPos`).
    row(HAT, &[12182], 0x4e2, SidewaysOrAir, [0., -24.]),
    row(HAT, &[12182], 0x4e1, Always, [0., -32.]),
    row(HAT, &[13068], 0x5f7, Punching, [0., -16.]),
    row(HAT, &[13068], 0x1a0, Respawned, [0., -26.]),
    row(HAT, &[13068], 0x1a2, Respawned, [0., -26.]),
    row(HAT, &[13068], 0x1a3, Respawned, [0., -26.]),
    row(HAT, &[13068], 0x1a1, Respawned, [0., -26.]),
    row(HAT, &[12884], 0x5c4, WalkingStill, [0., -26.]),
    row(HAT, &[12884], 0x5c5, Walking(0.1), [0., -26.]),
    // Every second time that its four pictures of 100 ms begin again.
    row(HAT, &[12298], 0x519, Typed, [0., -48.]).to(0.).sided(),
    // The delays are 200, 200 and 100 ms and -50 to 100 more.
    // `RenderInFront` sets its slot's emitter up anew when more than 99 ms are over.
    row(BACK, &[9712], 0x171, Each(0.1), [0., 0.]),
    row(HAT, &[10496], 0x263, Each(0.225), [-14., -46.]).jitter(28., 14.).fixed().to(0.),
    row(HAT, &[10496], 0x262, EachSideways(0.225), [0., 0.]).jitter(0., -32.).planet(),
    row(HAT, &[10496], 0x263, EachSideways(0.125), [0., 0.]).jitter(0., -38.).facing(-1.),
    row(HAT, &[9132], 0x87, ChanceSidewaysOrAir(9), [-16., -30.]).jitter(32., 10.).fixed().to(0.01),
    row(HAT, &[6300], 0x46, Dancing, [0., 0.]).to(30.),
    row(HAT, &[6300], 0x47, Dancing, [0., 0.]).to(0.),
    row(HAT, &[13716], 0x696, PunchingOrAirJumpedFor(0.4), [0., -20.]).stream(1, 0.4).own(look::sound_flash::<14>),
    row(HAT, &[13718], 0x696, PunchingOrAirJumpedFor(0.4), [0., -20.]).stream(1, 0.4).own(look::sound_flash::<15>),
    // Until a punch sends the leaves off.
    row(HAT, &[13424], 0x65e, NotPunching, [0., 0.])
        .stream(1, 0.15)
        .every(0.15, 0.2)
        .own(look::orbit_leaves)
        .without(&[(SHIRT, 1780)]),
    row(HAT, &[13964], 0x6d5, Always, [0., 0.]).stream(4, 1.48).speed(Orbit).own(look::orbit_ghosts),
    row(HAT, &[14194], 0x70b, Punching, [-2., -40.]).over(1.01).own(look::azure_aura),
    row(HAT, &[14194], 0x70c, Punching, [-2., -40.]).over(1.01).own(look::azure_behind),
    row(HAT, &[14194], 0x70d, EachPunch, [-2., -40.]).waits().own(look::azure_boom),
    row(HAT, &[13370, 14022], 0x645, Walking(0.1), [0., 2.]).count(2).emissions(1).own(look::ear_dust),
    row(HAT, &[13500], 0x671, Stamp, [0., -24.]).burst(8, 0.75).own(look::seeds),
    // ---- Hair ----
    row(HAIR, &[13320], 0x634, Always, [0., -16.]).own(look::slow_rays::<15, 4>).without(&[(SHIRT, 1780)]),
    row(HAIR, &[13320], 0x634, Always, [0., -32.]).own(look::slow_rays::<15, 4>).with(SHIRT, 1780),
    row(HAIR, &[14156], 0x707, DancingOrPunching, [0., -32.]),
    row(HAIR, &[12296], 0x51c, Walking(0.), [-24., 0.]),
    row(HAIR, &[11154], 0x35b, EachPunch, [0., -16.]),
    row(HAIR, &[11154], 0x35a, Punching, [0., -22.]),
    row(HAIR, &[11154], 0x359, Punching, [0., -16.]),
    row(HAIR, &[11454], 0x405, Always, [0., -16.]),
    row(HAIR, &[11454], 0x403, Always, [0., -32.]),
    row(HAIR, &[11454], 0x404, Moving, [0., -28.]).variant(1),
    row(HAIR, &[8480], 0x100, Always, [0., 0.]).gap(20.),
    // 5.63 1402cd8a0 and its table of artifacts 1415ced80.
    row(HAIR, &[9334, 9338], 0x140, SidewaysOrAir, [0., 0.]).target(-6., 0.).ascended(),
    // Intergalactic Warrior Hair, 5.63 1403aa74a.
    row(HAIR, &[6008], 0x3b, Always, [0., 0.]).side(0., 180.).tint([1., 1., 0.]),
    row(HAIR, &[8588], 0x102, Always, [0., 0.]).side(0., 180.).tint([1., 1., 0.]).without(FIGHTERS),
    row(HAIR, &[10212], 0x20f, Moving, [0., 0.]).to(0.).without(&[(HAT, 10166)]),
    // ---- Face ----
    row(TENTH, &[11134], 0x34b, Always, [0., 0.]),
    row(TENTH, &[11134], 0x34c, Sideways(0.1), [0., 0.]),
    row(FACE, &[9314], 0x144, Always, [0., 0.]).gap(200.),
    row(FACE, &[7396, 7402, 7404], 0x97, Moving, [0., 0.]),
    row(FACE, &[11536], 0x42a, Punching, [4., -17.]).frames(21, 7),
    row(FACE, &[13930], 0x6c0, Always, [0., 5.]).stream(1, 0.5).own(look::cosmic_aura),
    row(FACE, &[13930], 0x6bf, SidewaysOrAir, [0., -12.]).stream(1, 0.025).own(look::streak::<11, 8, 7>),
    // ---- Shirt ----
    row(SHIRT, &[10690], 0x2a8, Walking(0.1), [-24., 0.]).with(HAT, 10692),
    row(SHIRT, &[13566], 0x679, NotPunching, [0., -16.]).steady(1, 0.35, 1.4).own(look::whirl::<1>),
    row(SHIRT, &[13566], 0x679, Punching, [0., -16.]).steady(1, 0.35, 1.4).own(look::whirl::<2>),
    row(SHIRT, &[13566], 0x679, Punching, [0., -16.]).steady(9, 0.75, 0.75).own(look::bubbles),
    row(SHIRT, &[14230], 0x711, Moving, [-12., 0.]).steady(2, 0.1, 0.8).own(look::bridal_petals).standing(),
    row(SHIRT, &[14230], 0x712, Moving, [-12., 0.]).steady(2, 0.1, 0.8).own(look::bridal_sparkles).standing(),
    row(SHIRT, &[11796], 0x48c, Walking(0.), [-20., 0.]).with(HAT, 11794),
    row(SHIRT, &[12236], 0x4fc, Walking(0.), [-20., 0.]).stream(1, 0.1),
    row(SHIRT, &[12396], 0x53a, Walking(0.), [0., 0.]),
    row(SHIRT, &[11362], 0x3da, Moving, [-24., -4.]).jitter(0., 8.).with(HAT, 11360).also(PANTS, 11364),
    row(SHIRT, &[11008], 0x309, Alive(1.), [0., -16.]),
    row(SHIRT, &[11008], 0x311, Respawning(1.), [0., 4.]),
    row(SHIRT, &[11008], 0x30a, Respawning(1.), [0., 0.]).size(1.2).every(0.07, 0.07),
    row(SHIRT, &[11008], 0x312, Respawned, [0., -16.]),
    row(SHIRT, &[11008], 0x30a, Sideways(0.1), [0., -16.]),
    row(SHIRT, &[11760], 0x498, Always, [0., 0.]),
    // Lives and numbers of 5.63 140243a10.
    row(SHIRT, &[11760], 0x499, NotPunching, [0., -24.]).with(HAND, 11762).variant(0).count(3).renewed(guardian_life),
    row(SHIRT, &[11760], 0x499, Punching, [0., -24.]).with(HAND, 11762).variant(1).count(6).renewed(|_, _| 0.6),
    // The scarf thrusters of 5.43 7d62d0.
    row(SHIRT, &[11770], 0x4b5, InAir, [-23., 0.]).fixed(),
    row(SHIRT, &[11770], 0x4b5, InAir, [23., 0.]).fixed(),
    row(SHIRT, &[10284], 0x216, ChanceWalking(3), [-14., -6.]).speed(Scale),
    row(SHIRT, &[10284], 0x217, Landed, [0., 0.]),
    row(SHIRT, &[10648], 0x278, Always, [0., 0.]).with(HAT, 10650).renewed(bear_life),
    row(SHIRT, &[10648], 0x279, Always, [0., 0.]).with(HAT, 10650).renewed(bear_life),
    row(SHIRT, &[7584], 0xb8, Always, [0., 0.]).bits(GOLD | TEAL, 0).tint([1., 0.9607843, 0.09411765]),
    row(SHIRT, &[7584], 0xb8, Always, [0., 0.]).bits(GOLD | TEAL, GOLD).tint([0.34509805, 1., 1.]),
    row(SHIRT, &[7584], 0xb8, Always, [0., 0.]).bits(TEAL, TEAL).tint([0.2509804, 1., 0.49411765]),
    row(SHIRT, &[7948], 0xd5, Always, [0., 0.]).gap(20.),
    row(SHIRT, &[9178], 0x12f, Always, [0., 0.]),
    row(SHIRT, &[5264], 0x27, Moving, [0., 0.]),
    // `OnPunchStart` 140355630. The class has punch type 0, so any plain punch calls it.
    row(SHIRT, &[12834], 0x5b9, PunchStart, [0., -20.]).variant(0).fixed(),
    row(SHIRT, &[12836], 0x5b9, PunchStart, [0., -20.]).variant(1).fixed(),
    row(SHIRT, &[12834], 0x598, Always, [0., 6.]).variant(0),
    row(SHIRT, &[12834], 0x594, Still, [0., -32.]).variant(0).count(1).every(3., 3.).endless(),
    row(SHIRT, &[12834], 0x596, Moving, [0., 0.]).variant(0),
    row(SHIRT, &[12834], 0x595, Jump, [0., -32.]).variant(0),
    row(SHIRT, &[12836], 0x598, Always, [0., 6.]).variant(1),
    row(SHIRT, &[12836], 0x594, Still, [0., -32.]).variant(1).count(1).every(3., 3.).endless(),
    row(SHIRT, &[12836], 0x596, Moving, [0., 0.]).variant(1),
    row(SHIRT, &[12836], 0x595, Jump, [0., -32.]).variant(1),
    row(SHIRT, &[10276], 0x21e, Moving, [0., -9.]).side(180., 0.).trail(0., -0.3).with(HAT, 10274).also(HAND, 10278),
    // ---- Chest ----
    row(CHEST, &[9344], 0x142, SidewaysOrAir, [-6., 0.]).target(0., 0.).side(0., 180.),
    row(CHEST, &[10748], 0x2cd, Sideways(0.), [-16., -14.]).facing(-1.).every(0.05, 0.3).counts(1, 3).without(STEALTHY).standing(),
    row(CHEST, &[11480], 0x424, Always, [0., -32.]).without(STEALTHY),
    row(CHEST, &[11480], 0x425, Always, [0., -32.]).to(0.).every(0.6, 1.).count(6).emissions(2).without(STEALTHY),
    row(CHEST, &[11480], 0x425, Moving, [0., -32.]).count(1).without(STEALTHY),
    row(CHEST, &[12630], 0x562, Punching, [0., -32.]).frames(9, 0).variant(1),
    row(CHEST, &[12630], 0x562, DoubleJump, [0., -32.]).frames(8, 0),
    row(CHEST, &[13428], 0x661, Always, [-10., -16.]).stream(1, 1.).every(0.5, 2.).own(look::volcano_smoke::<-45, 12>).without(STEALTHY),
    row(CHEST, &[13428], 0x662, Always, [10., -16.]).stream(1, 1.).every(0.5, 2.).own(look::volcano_smoke::<45, 12>).without(STEALTHY),
    row(CHEST, &[13428], 0x664, Always, [-10., -16.]).stream(1, 0.25).own(look::volcano_sparks::<-1, 14, 21>).without(STEALTHY),
    row(CHEST, &[13428], 0x665, Always, [10., -16.]).stream(1, 0.25).own(look::volcano_sparks::<1, 14, 21>).without(STEALTHY),
    row(CHEST, &[13428], 0x663, Punching, [0., -10.]).stream(30, 1.).over(0.4).own(look::volcano_burst::<18>).without(STEALTHY),
    row(CHEST, &[13430], 0x661, Always, [-10., -16.]).stream(1, 1.).every(0.5, 2.).own(look::volcano_smoke::<-45, 16>).without(STEALTHY),
    row(CHEST, &[13430], 0x662, Always, [10., -16.]).stream(1, 1.).every(0.5, 2.).own(look::volcano_smoke::<45, 16>).without(STEALTHY),
    row(CHEST, &[13430], 0x664, Always, [-10., -16.]).stream(1, 0.25).own(look::volcano_sparks::<-1, 12, 22>).without(STEALTHY),
    row(CHEST, &[13430], 0x665, Always, [10., -16.]).stream(1, 0.25).own(look::volcano_sparks::<1, 12, 22>).without(STEALTHY),
    row(CHEST, &[13430], 0x663, Punching, [0., -10.]).stream(30, 1.).over(0.4).own(look::volcano_burst::<14>).without(STEALTHY),
    row(CHEST, &[13592], 0x682, Always, [0., 0.]).stream(1, 0.3).own(look::pearl_glint::<29, 7>),
    row(CHEST, &[14080], 0x682, Always, [0., 0.]).stream(1, 0.3).own(look::pearl_glint::<5, 9>),
    row(CHEST, &[13830], 0x6a3, Moving, [-16., -15.]).stream(1, 0.1).own(look::moon_sparkle).with(SHIRT, 12378),
    row(CHEST, &[13830], 0x6a4, Moving, [-12., 5.]).stream(1, 0.2).own(look::moon_cloud).with(SHIRT, 12378),
    row(CHEST, &[14052], 0x496, Moving, [0., -16.]).stream(1, 0.05).every(0.05, 0.15).own(look::scarf_feathers),
    // Without `m_infParticles` it ends with its first flame and starts again the next frame.
    row(CHEST, &[13422], 0x666, Walking(0.1), [0., 4.]).count(1).every(0.4, 0.4).life(1.3).own(look::chili_trail),
    row(CHEST, &[13422], 0x667, Always, [0., 0.]).stream(4, 0.15).every(0.15, 0.25).own(look::chili_fire),
    row(CHEST, &[14088], 0x6fb, Always, [0., 5.]).steady(1, 1., 5.).own(look::winter_aura),
    row(CHEST, &[14088], 0x6fc, SidewaysOrAir, [0., -12.]).stream(1, 0.025).own(look::streak::<12, 11, 1>),
    row(CHEST, &[11988], 0x4d3, Stamp, [0., -64.]),
    row(CHEST, &[11714], 0x472, Stamp, [0., 0.]),
    row(CHEST, &[11470], 0x411, Always, [0., -8.]),
    row(CHEST, &[11470], 0x410, Moving, [0., -8.]),
    row(CHEST, &[11048], 0x318, Jump, [0., 0.]).fixed().target(20., -30.).to(15.),
    row(CHEST, &[11048], 0x318, Jump, [0., 0.]).fixed().target(-20., -30.).to(0.),
    row(CHEST, &[11048], 0x317, Jump, [-16., -8.]).fixed().to(0.),
    row(CHEST, &[11048], 0x317, Jump, [16., -8.]).fixed().to(0.),
    row(CHEST, &[11048], 0x317, Jump, [-16., -8.]).fixed().to(1.),
    row(CHEST, &[11048], 0x317, Jump, [16., -8.]).fixed().to(1.),
    row(CHEST, &[13328], 0x641, Moving, [-8., -4.]),
    row(CHEST, &[12190, 12858], 0x4ef, Moving, [0., -16.]).variant(ITEM),
    row(CHEST, &[12190, 12858], 0x4f0, Moving, [0., -16.]).variant(ITEM),
    row(CHEST, &[11302], 0x3ac, Walking(0.05), [-8., -6.]).jitter(-24., -18.).facing(-1.).every(0.08, 0.08),
    row(CHEST, &[11302], 0x3ad, Stamp, [0., 0.]),
    row(CHEST, &[11318], 0x3d7, Moving, [-16., -14.]).every(0.05, 0.1),
    row(CHEST, &[11318], 0x3d8, DoubleJump, [0., 0.]).to(0.),
    row(CHEST, &[10774, 7652], 0xae, Each(FRAME), [0., 0.]).to(0.).bits(CHARGED, CHARGED),
    row(CHEST, &[7652], 0xaf, Always, [0., 0.]),
    row(CHEST, &[11750, 11752], 0x4b2, Always, [0., -4.]).jitter(0., 8.).variant(ITEM),
    row(CHEST, &[11750, 11752], 0x4b4, Always, [0., 8.]).variant(ITEM),
    row(CHEST, &[11750, 11752], 0x4b3, Sideways(0.), [-24., -24.]).variant(ITEM),
    row(CHEST, &[11322], 0x3d1, Always, [0., 0.]).variant(PUNCHES),
    row(CHEST, &[11322], 0x3d4, Always, [0., 0.]).variant(PUNCHES),
    row(CHEST, &[11322], 0x3d3, Punching, [0., 0.]),
    row(CHEST, &[11322], 0x3d5, Walking(0.), [-16., 5.5]),
    // 0.075, but the original counts twice in a frame and sends one with every sixth count.
    row(CHEST, &[9730], 0x188, Each(0.05), [-46., -76.]).jitter(56., 56.).to(0.).target(-51.2, 38.4).frames(4, 6),
    row(CHEST, &[10576], 0x26c, NotPunching, [0., 8.]).frames(0, 0),
    row(CHEST, &[10576], 0x26c, Punching, [0., 8.]).frames(1, 0),
    row(CHEST, &[10576], 0x26d, Always, [0., 8.]),
    row(CHEST, &[10576], 0x26e, Walking(0.), [-16., 9.5]),
    row(CHEST, &[10576], 0x285, Punching, [0., 16.]),
    row(CHEST, &[13022, 13024], 0x5ed, Stamp, [0., -16.]).variant(ITEM),
    row(CHEST, &[13022, 13024], 0x5ee, Stamp, [0., -16.]).variant(ITEM),
    // When the blade leaves the scarf.
    row(CHEST, &[13022, 13024], 0x5ec, PunchStart, [0., -16.]).variant(ITEM),
    row(CHEST, &[13396, 13398], 0x64e, Always, [0., 0.]),
    row(CHEST, &[13396, 13398], 0x64f, Jump, [0., 0.]),
    row(CHEST, &[13394], 0x643, Still, [0., -8.]),
    row(CHEST, &[13394], 0x644, Moving, [-4., -12.]).stream(1, 0.04).jitter(-28., -20.),
    // Started at each tenth of a second and switched off a frame later.
    row(CHEST, &[9376], 0x7f, Each(0.1), [-2., -26.]).side(90., 270.).burst(1, 0.01).standing(),
    // ---- Hand, only what `AvatarRenderData::AddClothingParticles` itself starts ----
    // And `SoaringBeastRenderObject`, 5.43 1406f19c0.
    row(HAND, &[13936], 0x6cd, DoubleJump, [0., -64.]).own(look::beast_aura),
    row(HAND, &[13936], 0x6cd, Moving, [0., -64.]).stream(1, 0.05).every(0.05, 0.2).own(look::beast_trail),
    row(HAND, &[7350], 0x87, SidewaysOrAir, [-16., -32.]).jitter(32., 32.).fixed().to(0.01),
    row(HAND, &[7350], 0x87, ChanceInAir(9), [-16., -32.]).jitter(32., 32.).fixed().to(0.01),
    row(HAND, &[9742], 0x18c, SidewaysOrAir, [-16., -32.]).jitter(32., 32.).fixed().to(0.01),
    row(HAND, &[9742], 0x18c, ChanceInAir(9), [-16., -32.]).jitter(32., 32.).fixed().to(0.01),
    row(HAND, &[7912], 0xd6, Always, [0., 0.]),
    row(HAND, &[7912], 0xd7, Chance(20), [0., 0.]).to(0.).loud(),
    row(HAND, &[7696], 0xbc, DoubleJump, [0., 0.]).to(0.),
];

// ---- Callbacks of the classes ----

pub(crate) fn paint(p: &mut ParticleSettings, sheet: &str, cell: f32, frames: impl IntoIterator<Item = [i32; 2]>) {
    p.texture = Some(sheet.into());
    p.cell = [cell; 2];
    p.anim_frames = frames.into_iter().collect();
}
/// Away from the middle, the particles of one emission in a ring of `count`.
pub(crate) fn burst(p: &mut ParticleSettings, birth: &Birth, count: i32, rand: &mut Rand) {
    let angle = TAU / count as f32 * birth.index as f32;
    let speed = rand.int(50, 250) as f32;
    p.initial_velocity = [angle.cos() * -speed, angle.sin() * -speed];
    p.initial_scale = [rand.float(0.5, 1.); 2];
}
/// `AngleWingsRenderObject::UpdateJumpStampParticle`, 5.43 1409f0f40.
fn halo(_: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(|p, _, _| {
        paint(p, "game/particles_large11.rttex", 64., [[4, 14]]);
        p.life_time = 1.5;
        p.blending_mode = PREMULTIPLIED;
        (p.initial_alpha, p.final_alpha, p.interpolate_alpha) = (1., 0.2, true);
        (p.initial_scale, p.final_scale, p.interpolate_scale) = ([0.5; 2], [1.2; 2], true);
        p.is_background_particle = true;
    })
}
/// `AngleWingsRenderObject::UpdateDoubleJumpParticles`, 5.43 1409ef870. The keys of its alpha
/// curve were not read; a plain fade stands in for them.
fn feathers(_: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(|p, birth, rand| {
        burst(p, birth, 30, rand);
        p.life_time = 0.75;
        let frame = rand.int(23, 26);
        paint(p, "game/particles11.rttex", 32., [[frame, 3]]);
        p.curves.push(Curve { field: Field::Alpha, keys: vec![(0., [1.; 4]), (1., [0.; 4])] });
    })
}
/// `VikingCapeRenderObject::UpdateJumpLightningParticle`, 5.43 140742050. The ring is taken as
/// eight wide: the number belongs to the kind.
fn bolts(_: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(|p, birth, rand| {
        burst(p, birth, 8, rand);
        p.life_time = 0.4;
        p.is_background_particle = true;
        p.rotate_with_velocity = true;
        paint(p, "game/particles10.rttex", 32., (0..8).map(|x| [x, 20]));
        p.anim_frame_interval = 0.1;
    })
}
/// `VikingCapeRenderObject::UpdateFlashLightningParticle`, 5.43 140741db0.
fn flash(_: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(|p, _, rand| {
        p.vel_relative_to_emitter = true;
        p.life_time = 0.5;
        p.is_background_particle = true;
        paint(p, "game/particles_large9.rttex", 64., (9..13).map(|x| [x, 12]));
        p.blending_mode = PREMULTIPLIED;
        p.initial_angle = rand.float(-75., 75.);
    })
}
/// The trail of 13644.
fn snow_spray(dir: f32, _: [f32; 2]) -> ParticleFn {
    Box::new(move |p, _, rand| {
        p.life_time = 0.2;
        let frame = rand.int(2, 4);
        paint(p, "game/particles10.rttex", 32., [[frame, 0x1c]]);
        p.blending_mode = ADDITIVE;
        p.initial_velocity = [-55. * dir, rand.float(-10., 10.)];
        (p.initial_alpha, p.final_alpha, p.interpolate_alpha) = (1., 0., true);
    })
}
/// `ChilledChucksRenderObject::TrailParticleCallback`, 5.43 1409e81c0.
fn chill(_: f32, velocity: [f32; 2]) -> ParticleFn {
    Box::new(move |p, _, rand| {
        p.life_time = 0.8;
        (p.initial_alpha, p.final_alpha, p.interpolate_alpha) = (1., 0., true);
        let mut speed = velocity[0];
        if speed.abs() < 170. {
            speed *= 0.3 * rand.float(1., 1.3);
        }
        p.initial_velocity = [speed, -70.];
        p.interpolate_velocity = true;
        p.world_pos[0] += rand.float(-16., 16.);
        (p.initial_scale, p.final_scale, p.interpolate_scale) = ([0.5; 2], [1.; 2], true);
        let frame = rand.int(12, 14);
        paint(p, "game/particles4.rttex", 32., [[frame, 8]]);
        (p.gravity_vector, p.use_gravity) = ([0., 140.], true);
        p.initial_angle = rand.float(0., 360.);
        p.initial_rotation_rate = if rand.int(0, 2) == 0 { 120. } else { -120. };
    })
}

// ---- Running them ----

/// What ends the particles of some outfits: a death, a ghost, a bed, a star fighter, another form
/// and the box of a Tactical Stealth Device.
const DEAD: u8 = 1;
const GHOST: u8 = 2;
const BED: u8 = 4;
const FIGHTER: u8 = 8;
const FORM: u8 = 16;
const BOX: u8 = 32;
/// `/sleep` too, not only a bed. Often `(action - 10 & 0xfb) == 0`, which is a death or a sleep.
const SLEEP: u8 = 64;
/// Which of these each class asks about in `AddClothingParticles`. Most burn on in a death.
const STOPS: &[(u8, &[u16])] = &[
    (0, &[
        5020, 5264, 7196, 7214, 7396, 7402, 7404, 9210, 9334, 9338, 9344, 9376, 9428, 9760, 10180, 10182,
        10184, 10424, 10534, 10754, 10774, 10878, 10892, 10914, 11048, 11132, 11142, 11154, 11302, 11314,
        11350, 11352, 11382, 11464, 11470, 11478, 11536, 11664, 11666, 11828, 11830, 11832, 11834, 11870,
        11904, 11988, 12176, 12234, 12306, 12638, 12848, 12856, 13328, 13434, 13572, 13964, 14022, 14052,
        14156,
    ]),
    (DEAD | GHOST, &[7762, 8018, 9034, 10332, 11386, 14076]),
    (DEAD | GHOST | BED | FIGHTER, &[11790, 12190, 12296, 12858, 12996]),
    (DEAD | GHOST | BED | FIGHTER | FORM, &[12238]),
    (DEAD | GHOST | BED | FIGHTER | FORM | BOX, &[
        11750, 11752, 12182, 12396, 12636, 13320, 13370, 13372, 13394, 13406, 13498, 13564, 13604, 13642,
        13714, 13830, 13930, 13936, 13938, 13940, 13942, 13966, 14004, 14006, 14048, 14230, 14288, 14290,
    ]),
    (DEAD | GHOST | BED | FIGHTER | BOX, &[
        11290, 11318, 11480, 11672, 11708, 11766, 11784, 12406, 12418, 12632, 12834, 12836, 12842, 12864,
        13106, 13228, 13424,
    ]),
    (DEAD | GHOST | BED | FORM, &[13716, 13718]),
    (DEAD | GHOST | BED | FORM | BOX, &[13422, 13500, 13566, 13692]),
    (DEAD | GHOST | BED | BOX, &[10496]),
    (DEAD | GHOST | FIGHTER, &[8588, 11116, 11244, 11996]),
    (DEAD | GHOST | FIGHTER | FORM, &[12884]),
    (DEAD | GHOST | FIGHTER | FORM | BOX | SLEEP, &[12640]),
    (DEAD | GHOST | FIGHTER | BOX, &[10492, 11164, 11168, 11320, 11466]),
    (DEAD | GHOST | FIGHTER | BOX | SLEEP, &[
        10330, 10890, 11140, 11294, 11300, 11462, 11482, 11628, 11660, 11662, 12236, 12354, 12890,
    ]),
    (DEAD | GHOST | FIGHTER | SLEEP, &[10284, 12344, 12346]),
    (DEAD | GHOST | FORM, &[13592, 14080]),
    (DEAD | GHOST | FORM | BOX, &[11626, 11714, 13050, 13580, 14194]),
    (DEAD | GHOST | FORM | BOX | SLEEP, &[10166]),
    (DEAD | GHOST | BOX | SLEEP, &[11356]),
    (DEAD | GHOST | SLEEP, &[7696, 10188, 12892]),
    (DEAD | BED, &[11008, 13680]),
    (DEAD | BED | FIGHTER | FORM | BOX, &[13458, 13460]),
    (DEAD | FORM | BOX, &[13396, 13398]),
    (GHOST, &[
        9712, 5422, 6300, 7432, 7654, 8576, 8578, 8580, 8582, 8898, 8900, 8902, 8904, 9064, 9408, 10054, 10212,
        10576, 10648, 10690, 10990, 11362, 11468, 11700, 11770, 11796, 12042, 12188, 12298, 12414, 13062,
        13164,
    ]),
    (GHOST | BED, &[9730, 11760]),
    (GHOST | BED | FIGHTER | FORM | BOX, &[13258, 13260, 13644]),
    (GHOST | BED | FORM, &[11532, 13960]),
    (GHOST | BED | FORM | BOX, &[10806, 11288, 12994, 13140, 13408, 13432]),
    (GHOST | BED | BOX, &[10688, 10726, 10748, 10804, 11670, 12174]),
    (GHOST | FIGHTER, &[13266, 13898, 13900]),
    (GHOST | FIGHTER | FORM | BOX, &[13068]),
    (GHOST | FIGHTER | BOX, &[13022, 13024]),
    (GHOST | FIGHTER | SLEEP, &[8486, 10044]),
    (GHOST | FORM, &[12376, 12630]),
    (GHOST | FORM | BOX, &[11722, 12268, 12372, 12888]),
    (GHOST | BOX, &[10148, 10426, 10678, 11378, 12878]),
    (GHOST | BOX | SLEEP, &[10718]),
    (GHOST | SLEEP, &[10684]),
    (BED, &[11134, 11322]),
    (BED | FIGHTER | FORM | BOX, &[13428, 13430]),
    (BED | BOX, &[11588]),
    (FIGHTER | SLEEP, &[11050]),
    (FORM, &[11454]),
    (BOX, &[11992, 14088]),
];
/// For items without a class of their own.
const USUALLY: u8 = GHOST | BED | FIGHTER | FORM | BOX;

fn stops(item: u16) -> u8 {
    STOPS.iter().find(|one| one.1.contains(&item)).map_or(USUALLY, |one| one.0)
}

/// What the emitters need to know of an avatar.
#[derive(Clone, Copy, Debug, Default)]
pub struct Body {
    pub wearer: Wearer,
    /// Not drawn at all, or disguised.
    pub gone: bool,
    /// Which of the things in `STOPS` hold.
    pub stops: u8,
    /// `m_scaleAdjust` less one: a dead avatar shrinks and grows again.
    pub growth: f32,
    pub sitting: bool,
    pub in_bed: bool,
    /// The wings, glider or jump pack flag of the last jump.
    pub winged: bool,
    /// `m_bBackItemActive`.
    pub gliding: bool,
    pub state: [u32; 2],
    /// `charFlagsMay2019`.
    pub may: u32,
    /// The tenth item.
    pub artifact: u16,
    /// The application clock, which the pictures of the shards follow.
    pub ms: u64,
    /// `m_offset`: how far the wearer is drawn below their place.
    pub lift: f32,
    /// Where the emitters of the slots go while the wearer sits or lies in bed.
    pub seat: Option<[f32; 2]>,
    /// Where the jack o' lantern floats, from the feet, and its turn.
    pub pumpkin: ([f32; 2], f32),
    /// What the Rift Cape and the Rift Wings are set to.
    pub cape_aura: Option<u8>,
    pub wing_trail: Option<u8>,
    pub wing_stamp: bool,
    /// Where the Ultra Sportsball Bat floats.
    pub bat: Option<[f32; 2]>,
    /// How many punches there were, and rows of them without `OnPunchStop`.
    pub punches: [i32; 2],
    /// The active holiday.
    pub holiday: u32,
    /// The star fighter's shoes are worn as a pair.
    pub fighter: bool,
}
impl Body {
    pub fn of(player: &Player, winged: bool) -> Self {
        Self {
            wearer: Wearer::of(player),
            gone: player.invisible || player.extra.disguise != 0,
            stops: [
                player.dead || player.pose.state == crate::avatar_animation::AnimationState::Dead,
                player.state[0] & 1 << 16 != 0,
                crate::furniture::sleeping_on_bed(player),
                crate::body_effects::fighter(player),
                crate::clothing::transformations::form(player).is_some(),
                player.looks()[SHIRT] == 10048,
                player.pose.emote() == Some(crate::emotes::Emote::Sleep) || crate::furniture::sleeping_on_bed(player),
            ]
            .into_iter()
            .enumerate()
            .fold(0, |all, (n, on)| all | u8::from(on) << n),
            growth: player.styles.scale() * crate::clothing::area_items::scale(player)[0] - 1.,
            sitting: player.extra.seat.sitting,
            winged,
            gliding: player.effects.back_active(),
            state: player.state,
            may: player.body.may_2019,
            artifact: player.custom.other,
            ms: player.pose.clock,
            lift: crate::avatar_render::body_lift_at(player, player.pose.clock),
            seat: slot_seat(player),
            pumpkin: crate::clothing::animated::pumpkin(player),
            in_bed: crate::furniture::sleeping_on_bed(player),
            cape_aura: player.custom.cape.aura(),
            wing_trail: player.custom.wings.trail(),
            wing_stamp: player.custom.wings.stamp(),
            bat: player.clothing_punches.aimed.bat(),
            punches: [player.clothing_punches.count, player.clothing_punches.rows],
            holiday: player.body.holiday,
            fighter: crate::body_effects::fighter(player),
        }
    }
    fn worn(&self) -> [u16; 10] {
        let mut all = [self.artifact; 10];
        all[..TENTH].copy_from_slice(&self.wearer.worn);
        all
    }
    fn dir(&self) -> f32 {
        if self.wearer.motion.left { -1. } else { 1. }
    }
    fn emit(&self, kind: u32, mut offset: [f32; 2]) -> Emit {
        let mut at = self.wearer.feet;
        if SLOT.contains(&kind) {
            match self.seat {
                Some(seat) => at = seat,
                None => offset[1] += self.lift,
            }
        }
        Emit {
            offset,
            angle: self.dir(),
            net_id: self.wearer.net_id,
            facing_left: self.wearer.motion.left,
            ..Emit::new(kind, at)
        }
    }
    /// The middle of the block under the feet.
    fn block(&self) -> [i32; 2] {
        [self.wearer.feet[0], self.wearer.feet[1] + 1.].map(|v| (v / 32.).floor() as i32)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Before {
    on_ground: bool,
    punching: bool,
    moving: bool,
    walking: bool,
    punches: [i32; 2],
}
/// What happened since the last update.
#[derive(Clone, Copy, Debug, Default)]
struct Events {
    jumped: bool,
    landed: bool,
    struck: bool,
    punched: bool,
    started: bool,
    walked: bool,
    respawned: bool,
    /// Seconds of standing idle, and since the last respawn.
    rested: f32,
    /// Seconds since the last movement up or down and since the last landing.
    level: f32,
    alive: f32,
    /// In the air after a jump.
    leapt: bool,
    smokes: bool,
    typed: bool,
    /// Seconds since the last jump, and since the last one in the air.
    since: [f32; 2],
    /// The clock before and after.
    clock: [f32; 2],
}
impl Events {
    fn ticks(&self, seconds: f32) -> i32 {
        ((self.clock[1] / seconds).floor() - (self.clock[0] / seconds).floor()).max(0.) as i32
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Wish {
    Hold(bool),
    Send(i32),
}
fn wish(when: When, body: &Body, events: &Events, rand: &mut Rand) -> Wish {
    let m = &body.wearer.motion;
    let [vx, vy] = m.velocity;
    let moving = vx != 0. || vy != 0.;
    let aside = vx != 0. || !m.on_ground;
    let winged = events.jumped && body.winged;
    let hold = match when {
        Always => true,
        Moving => moving,
        Still => !moving,
        Sideways(over) => vx.abs() > over,
        SidewaysAfter(over, seconds) => vx.abs() > over && events.level >= seconds,
        Afloat(seconds) => events.level < seconds,
        Walking(over) => m.on_ground && vx.abs() > over,
        WalkingCalm(over) => m.on_ground && !m.punching && vx.abs() > over,
        Vertical => vy != 0.,
        SidewaysOrAir => aside,
        InAir => !m.on_ground,
        InDryAir => !m.on_ground && !m.wet,
        Gliding => body.gliding && !m.on_ground,
        OnGround => m.on_ground,
        Rising => vy < 0.,
        NotRising => vy >= 0.,
        Punching => m.punching,
        NotPunching => !m.punching,
        Dancing => m.dancing,
        DancingOrPunching => m.dancing || m.punching,
        MovingOrDancing => moving || m.dancing,
        WalkingStill => m.on_ground && !moving,
        Stamp => winged,
        SidewaysOrJump(over) => vx.abs() > over || events.leapt,
        MovingOrJump => events.smokes,
        InJump => events.leapt,
        StillOrAir => vx == 0. || !m.on_ground,
        JumpedFor(seconds) => events.since[0] < seconds,
        AirJumpedFor(seconds) => events.since[1] < seconds,
        PunchingOrAirJumpedFor(seconds) => m.punching || events.since[1] < seconds,
        Rested(seconds) => events.rested >= seconds,
        Respawning(seconds) => events.alive < seconds,
        Alive(seconds) => events.alive >= seconds,
        _ => {
            let mut odds = |of: i32, on: bool| {
                let frames = if on { events.ticks(FRAME) } else { 0 };
                (0..frames).filter(|_| rand.int(0, of) == 0).count() as i32
            };
            return Wish::Send(match when {
                DoubleJump => i32::from(winged),
                Jump => i32::from(events.jumped),
                Landed => i32::from(events.landed),
                LandedAlive => i32::from(events.landed && events.alive >= 1.),
                // `Emitters::row` counts these.
                Step | StepWalking => 0,
                PunchStart => i32::from(events.struck),
                EachPunch => i32::from(events.punched),
                Respawned => i32::from(events.respawned),
                Started => i32::from(events.started),
                StartedWalking => i32::from(events.walked),
                Typed => i32::from(events.typed),
                Each(seconds) => events.ticks(seconds),
                EachInAir(seconds) if !m.on_ground => events.ticks(seconds),
                EachMoving(seconds) if vx != 0. || vy != 0. => events.ticks(seconds),
                EachSideways(seconds) if vx != 0. => events.ticks(seconds),
                EachStill(seconds) if m.on_ground && !moving && !m.punching => events.ticks(seconds),
                EachPunching(seconds) if m.punching => events.ticks(seconds),
                EachWalking(seconds) if m.on_ground && vx != 0. => events.ticks(seconds),
                Chance(of) => odds(of, true),
                ChanceWalking(of) => odds(of, m.on_ground && vx != 0.),
                ChanceSidewaysOrAir(of) => odds(of, aside),
                ChanceInAir(of) => odds(of, !m.on_ground),
                _ => 0,
            });
        }
    };
    Wish::Hold(hold)
}

/// One emitter an update asks for. Without a slot it runs until it ends by itself.
#[derive(Clone, Debug)]
struct Ask {
    slot: Option<u32>,
    emit: Emit,
    recipe: Option<Arc<Recipe>>,
}

/// What a player's emitters remember between updates.
#[derive(Clone, Debug, Default)]
pub struct Emitters {
    clock: f32,
    jumped: bool,
    respawned: bool,
    rested: f32,
    /// None before the first.
    level: Option<f32>,
    /// None before the first respawn.
    alive: Option<f32>,
    leapt: bool,
    /// How long the smoke of the Hype Train still burns.
    smoke: Option<f32>,
    /// What is left of the rows with an `over`.
    burning: std::collections::HashMap<usize, f32>,
    /// The block each `Step` row was last sent from.
    trod: std::collections::HashMap<usize, [i32; 2]>,
    /// Whether the last line of the typewriter sent its note.
    typed: bool,
    since: [Option<f32>; 2],
    before: Option<Before>,
    /// How many Dynamite Sparks were sent.
    sparked: u32,
    /// How long the star aura has been lit, and which of its two emitters runs.
    star: (Option<f32>, u32),
    rand: Rand,
}
impl Emitters {
    /// `OnJump`: a jump was accepted, from the ground or in the air.
    pub fn jump(&mut self) {
        self.jumped = true;
    }
    /// `OnRespawned`.
    pub fn respawn(&mut self) {
        (self.respawned, self.alive) = (true, None);
    }
    pub fn update(&mut self, body: &Body, dt: f32, out: &mut Outbox) {
        out.feet = Some(body.wearer.feet);
        for Ask { slot, emit, recipe } in self.ask(body, dt) {
            match (slot, recipe) {
                (Some(slot), Some(recipe)) => out.hold_recipe(slot, &recipe, emit),
                (Some(slot), None) => out.hold(slot, emit),
                (None, Some(recipe)) => out.emit_recipe(&recipe, emit),
                (None, None) => out.emit(emit),
            }
        }
    }
    fn ask(&mut self, body: &Body, dt: f32) -> Vec<Ask> {
        let events = self.events(body, dt);
        let mut all = Vec::new();
        if !body.gone {
            for (index, row) in ROWS.iter().enumerate() {
                let item = body.worn()[row.slot];
                if row.items.contains(&item) && body.stops & stops(item) == 0 {
                    self.row(index, row, body, &events, &mut all);
                }
            }
        }
        if !body.gone && body.stops & !DEAD == 0 {
            rift(body, &events, &mut all);
            festive(body, &mut all);
            self.held(body, &events, &mut all);
            self.wyvern(body, &mut all);
            self.immortal(body, &mut all);
            self.star(body, &events, dt, &mut all);
            self.pumpkin(body, &events, &mut all);
            Self::owl(body, &mut all);
            sickles(body, &events, &mut all);
            // `UltraSportsBatRenderObject::AddClothingParticles`, 5.43 1406f7da0.
            if let (Some(bat), false) = (body.bat, body.wearer.motion.punching || body.wearer.motion.ghost) {
                if body.wearer.worn[SHIRT] != 0x2740 {
                    let emit = Emit { at: bat, ..body.emit(0x210, [0., -4.]) };
                    all.push(Ask { slot: Some(10250 * 16), emit, recipe: None });
                }
            }
            self.sparks(body, &events, &mut all);
        }
        self.shards(body, &events, &mut all);
        flagged(body, &mut all);
        for ask in &mut all {
            ask.emit.scale *= 1. + body.growth;
        }
        all
    }
    fn events(&mut self, body: &Body, dt: f32) -> Events {
        let m = &body.wearer.motion;
        let dt = if dt.is_finite() { dt.clamp(0., 0.25) } else { 0. };
        // Kept small so that single ticks stay exact.
        let start = if self.clock > 3600. { 0. } else { self.clock };
        self.clock = start + dt;
        let moving = m.velocity != [0.; 2];
        let walking = m.on_ground && m.velocity[0] != 0.;
        let now = Before { on_ground: m.on_ground, punching: m.punching, moving, walking, punches: body.punches };
        let idle = m.on_ground && !moving && !m.punching && !m.dancing;
        self.rested = if idle { (self.rested + dt).min(3600.) } else { 0. };
        let respawned = std::mem::take(&mut self.respawned);
        let jumped = std::mem::take(&mut self.jumped);
        self.leapt = jumped || self.leapt && !m.on_ground;
        // `HypeTrainRenderObject` never switches its smoke off: after the last step it burns out the
        // second it was given.
        let on = m.velocity[0].hypot(m.velocity[1]) > 0.1 || self.leapt;
        self.smoke = match self.smoke.map(|left| left - dt).filter(|left| *left > 0.) {
            Some(left) => Some(left),
            None => on.then_some(1.),
        };
        let lines = |time: f32| (time / 0.4).floor();
        let line = m.velocity[0] != 0. && lines(self.clock) > lines(start);
        self.typed ^= line;
        let count = |time: &mut Option<f32>, again: bool| {
            *time = if again { Some(0.) } else { time.map(|time| (time + dt).min(3600.)) };
        };
        count(&mut self.level, m.velocity[1] != 0. || !m.on_ground);
        count(&mut self.alive, respawned);
        count(&mut self.since[0], jumped);
        count(&mut self.since[1], jumped && body.winged);
        let before = self.before.replace(now).unwrap_or(now);
        Events {
            jumped,
            landed: now.on_ground && !before.on_ground,
            struck: now.punches[1] != before.punches[1],
            punched: now.punches[0] != before.punches[0],
            started: now.moving && !before.moving,
            walked: now.walking && !before.walking,
            respawned,
            rested: self.rested,
            level: self.level.unwrap_or(f32::INFINITY),
            alive: self.alive.unwrap_or(f32::INFINITY),
            leapt: self.leapt,
            smokes: self.smoke.is_some(),
            typed: line && self.typed,
            since: self.since.map(|time| time.unwrap_or(f32::INFINITY)),
            clock: [start, self.clock],
        }
    }
    fn row(&mut self, index: usize, row: &Row, body: &Body, events: &Events, all: &mut Vec<Ask>) {
        let worn = &body.wearer.worn;
        let [looked_at, set] = row.bits;
        let [may, must] = row.may;
        if row.standing && body.sitting
            || row.ascended && !matches!(body.artifact, 5134 | 5152 | 5170 | 5188 | 9212)
            || [row.with, row.also].into_iter().flatten().any(|(slot, id)| worn[slot] != id)
            || row.without.iter().any(|&(slot, id)| worn[slot] == id)
            || body.state[1] & looked_at != set
            || body.may & may != must
        {
            return;
        }
        let (slot, times) = match wish(row.when, body, events, &mut self.rand) {
            Wish::Hold(mut on) => {
                if row.over > 0. {
                    let left = self.burning.entry(index).or_default();
                    *left -= events.clock[1] - events.clock[0];
                    if *left <= 0. && on {
                        *left = row.over;
                    }
                    on = *left > 0.;
                }
                let slot = Some(SLOTS + index as u32);
                if !on && row.pauses {
                    all.push(Ask { slot, emit: Emit { paused: true, ..Emit::new(row.kind, [0.; 2]) }, recipe: None });
                }
                (slot, i32::from(on))
            }
            Wish::Send(_) if matches!(row.when, Step | StepWalking) => {
                let (m, block) = (&body.wearer.motion, body.block());
                let goes = m.on_ground && (row.when == Step || m.velocity[0].abs() > 0.1);
                let other = goes && self.trod.insert(index, block) != Some(block);
                (None, i32::from(other))
            }
            Wish::Send(times) => (None, times),
        };
        for _ in 0..times {
            let mut emit = self.place(row, body);
            // The original gives an emitter it has started the wearer's place on every update.
            emit.rides = slot.is_none() && emit.at == body.wearer.feet;
            let recipe = match &RECIPES[index] {
                Some(recipe) => Some(recipe.clone()),
                None if row.moves() => Some(row.recipe(body.dir(), body.wearer.motion.velocity)),
                None => None,
            };
            all.push(Ask { slot, emit, recipe });
        }
    }
    /// Emitters at the hand or the pet, 5.43 `AddClothingParticles`.
    fn held(&mut self, body: &Body, events: &Events, all: &mut Vec<Ask>) {
        let (w, m) = (&body.wearer, &body.wearer.motion);
        let mut send = |kind, at: [f32; 2], angle: f32, sound: bool| {
            let emit = Emit { at, angle, sound, ..body.emit(kind, [0.; 2]) };
            all.push(Ask { slot: None, emit, recipe: None });
        };
        let (slow, rand) = (events.ticks(SLOW), &mut self.rand);
        let mut near = |[x, y]: [f32; 2]| [x + rand.int(-10, 10) as f32, y + rand.int(-10, 10) as f32];
        if let (DRAGON_AMULET, Some(pet)) = (w.worn[CHEST], w.pet) {
            (0..slow).for_each(|_| send(0x130, near(pet), 0., false));
        }
        match w.worn[HAND] {
            // The original waits 0.75 to 1.25 seconds, and neither in a jump nor in a punch.
            9342 if m.on_ground && !m.punching && events.ticks(1.) > 0 => {
                send(0x13e, w.hand(5.), w.arms[1], false);
            }
            // One in three slow ticks, with its spark.
            7650 if events.ticks(3. * SLOW) > 0 => send(0xb0, near(w.hand(0.)), 0., true),
            _ => {}
        }
    }
    /// `LegendaryOwlRenderObject::AddClothingParticles`, 5.43 14085ef10. The original looks at the
    /// speed the pet heard of last, a moment after the wearer's.
    fn owl(body: &Body, all: &mut Vec<Ask>) {
        let (w, m) = (&body.wearer, &body.wearer.motion);
        if let (LEGENDARY_OWL, Some(pet)) = (w.worn[FACE], w.pet) {
            let punching = m.punching;
            for (index, kind, on) in [
                (0, 0x367, true),
                (1, 0x368, punching),
                (2, 0x369, w.pet_speed[0].abs() > 0.1),
                (3, 0x36a, w.pet_speed[0].abs() > 0.1),
            ] {
                if on {
                    let mut recipe = Recipe::new(kind);
                    if index == 0 {
                        recipe.emitter = Box::new(move |vars, _| {
                            vars.emission_interval = if punching { 0.12 } else { 0.3 };
                            vars.particles_frames = [i32::from(punching), 0];
                        });
                    }
                    let emit = Emit { at: pet, ..body.emit(kind, [0., if index == 1 { 6. } else { 0. }]) };
                    let slot = Some(u32::from(LEGENDARY_OWL) * 16 + index);
                    all.push(Ask { slot, emit, recipe: Some(Arc::new(recipe)) });
                }
            }
        }
    }
    /// `HeadlessHorsemanRenderObject::AddClothingParticles`, 5.43 14085b220: the flames burn on the
    /// floating head, and the mist lies at the feet, denser on the way.
    fn pumpkin(&mut self, body: &Body, events: &Events, all: &mut Vec<Ask>) {
        if body.worn()[HAT] != PUMPKIN || body.stops & stops(PUMPKIN) != 0 {
            return;
        }
        let (([x, y], turn), dir) = (body.pumpkin, body.dir());
        let angle = if turn == 0. { dir } else { turn };
        let at = |x: f32, y: f32| [body.wearer.feet[0] + x, body.wearer.feet[1] + y];
        let walks = body.wearer.motion.velocity[0].abs() >= 0.1;
        let slot = |n: u32| Some(u32::from(PUMPKIN) * 16 + n);
        let sparkles = Emit { at: at(x + 2. * dir, y), angle, ..body.emit(0x1f5, [5.5 * dir, 0.]) };
        all.push(Ask { slot: slot(0), emit: sparkles, recipe: None });
        let fire = Emit { at: at(x, y), angle, ..body.emit(0x1f4, [0., -8.]) };
        all.push(Ask { slot: slot(1), emit: fire, recipe: None });
        let mist = Emit { angle: 0., ..body.emit(0x1f6, [0.; 2]) };
        let recipe = walks.then(|| {
            let mut recipe = Recipe::new(0x1f6);
            recipe.emitter = Box::new(|vars, _| (vars.emission_interval, vars.randomize_interval) = (0.1, false));
            Arc::new(recipe)
        });
        all.push(Ask { slot: slot(2 + u32::from(walks)), emit: mist, recipe });
        for _ in 0..if walks { events.ticks(FRAME) } else { 0 } {
            if self.rand.int(0, 3) > 0 {
                let mut recipe = Recipe::new(0x1f3);
                recipe.emitter = Box::new(|vars, _| vars.inf_particles = false);
                let emit = Emit { at: at(x, y), ..body.emit(0x1f3, [0.; 2]) };
                all.push(Ask { slot: None, emit, recipe: Some(Arc::new(recipe)) });
            }
        }
    }
    /// The rays behind the star of 11352 (5.43 `EnableGlowAura` 1409b4760): 0.8 seconds from every
    /// punch or second jump, and afresh as long as the punch goes on.
    fn star(&mut self, body: &Body, events: &Events, dt: f32, all: &mut Vec<Ask>) {
        if body.wearer.worn[BACK] != STAR_AURA {
            self.star = (None, 0);
            return;
        }
        let over = |time: f32| time >= 0.8;
        // `ToggleEmitter` leaves the rays that are still there alone; when the time is over they are
        // switched off, and on again during a punch.
        let again = body.wearer.motion.punching && self.star.0.is_some_and(|time| over(time + dt));
        let begins = events.punched || events.jumped && body.winged || again;
        if begins {
            self.star = (Some(0.), self.star.1 ^ u32::from(again));
        } else {
            self.star.0 = self.star.0.map(|time| time + dt).filter(|time| !over(*time));
        }
        if self.star.0.is_some() {
            // The place takes that of the kind, 16 pixels up, away.
            let emit = Emit { runs_on: !begins, ..body.emit(0x3d6, [2., body.lift - 4. + 16.]) };
            all.push(Ask { slot: Some(u32::from(STAR_AURA) * 16 + self.star.1), emit, recipe: None });
        }
    }
    /// The beams of the Wings of Daidalos, 5.63 140242c60: always on a random side, and along the
    /// way the wearer flies.
    fn immortal(&mut self, body: &Body, all: &mut Vec<Ask>) {
        if body.wearer.worn[BACK] != IMMORTAL_WINGS || body.wearer.motion.on_ground {
            return;
        }
        let [vx, vy] = body.wearer.motion.velocity;
        let (near, far) = if self.rand.int(0, 2) == 0 { (-20., -12.) } else { (32., 40.) };
        let offset = [self.rand.float(near, far), self.rand.float(-24., -16.)];
        let from_right = if vx == 0. && vy == 0. { 0. } else { (vx / vx.hypot(vy)).acos().to_degrees() };
        let angle = if vy <= 0. { 180. - from_right } else { from_right };
        let emit = Emit { angle, ..body.emit(0x456, offset) };
        all.push(Ask { slot: Some(u32::from(IMMORTAL_WINGS) * 16), emit, recipe: None });
    }
    /// The leaves of the Wyvern Wings, 5.43 1406affa0: five a second around someone who stands,
    /// one every frame behind someone who moves.
    fn wyvern(&mut self, body: &Body, all: &mut Vec<Ask>) {
        if body.wearer.worn[BACK] != WYVERN_WINGS {
            return;
        }
        let (m, dir) = (&body.wearer.motion, body.dir());
        let [vx, vy] = m.velocity;
        let speed = vx.hypot(vy);
        let rand = &mut self.rand;
        let (x, y, wait) = if !m.on_ground {
            let side = if rand.int(0, 2) == 0 { 1. } else { -1. };
            (rand.float(-8., -64.) * side, rand.float(-8., -32.), 0.)
        } else if speed >= 0.1 {
            (rand.float(-8., -32.) * dir, rand.float(-4., -28.), 0.)
        } else {
            let (near, far) = if rand.int(0, 2) == 0 { (-8., -28.) } else { (8., 20.) };
            (rand.float(near, far) * dir, rand.float(-6., -16.), 0.2)
        };
        let mut emit = body.emit(0x394, [0.; 2]);
        emit.at = [emit.at[0] + x, emit.at[1] + y];
        // Away from the way the wearer goes.
        let ahead = if wait == 0. && speed > 0. { [vx / speed, vy / speed] } else { [0.; 2] };
        emit.target = [emit.at[0] - ahead[0], emit.at[1] - ahead[1]];
        let mut recipe = Recipe::new(0x394);
        recipe.emitter = Box::new(move |vars, _| vars.emission_interval = wait);
        all.push(Ask { slot: Some(u32::from(WYVERN_WINGS) * 16), emit, recipe: Some(Arc::new(recipe)) });
    }
    /// `DynamiteSparksRenderObject::RenderBehind`, 5.43 140962700: four times a second to one side
    /// and the other, in four colours.
    fn sparks(&mut self, body: &Body, events: &Events, all: &mut Vec<Ask>) {
        let (w, m) = (&body.wearer, &body.wearer.motion);
        if body.artifact != DYNAMITE_SPARKS || m.ghost || m.velocity == [0.; 2] && !m.dancing {
            return;
        }
        for _ in 0..events.ticks(0.25) {
            let mut recipe = Recipe::new(0x604);
            recipe.emitter = Box::new(|vars, _| {
                (vars.check_particle_num_to_emit, vars.particles_to_emit, vars.particles_per_emission) = (true, 1, 1);
                (vars.life_time, vars.emission_interval) = (0.5, 0.25);
            });
            let offset = if w.worn[SHIRT] == 1780 { [13. * body.dir(), -50.] } else { [0., -24.] };
            let emit = Emit {
                target: w.feet,
                angle: if self.sparked % 2 == 0 { -1. } else { 1. },
                variant: 12 + (self.sparked % 4) as i32,
                ..body.emit(0x604, offset)
            };
            self.sparked += 1;
            all.push(Ask { slot: None, emit, recipe: Some(Arc::new(recipe)) });
        }
    }
    /// The Ancient Shards, drawn at the same time as their pictures.
    fn shards(&mut self, body: &Body, events: &Events, all: &mut Vec<Ask>) {
        let m = &body.wearer.motion;
        if body.artifact != ancestral::SHARDS || m.hidden || m.ghost || body.in_bed {
            return;
        }
        for _ in 0..events.ticks(1. / 60.) {
            let sparkles = ancestral::sparkles(body.wearer.feet, body.ms, &mut self.rand);
            all.extend(sparkles.into_iter().map(|emit| Ask {
                slot: None,
                emit: Emit { net_id: body.wearer.net_id, ..emit },
                recipe: None,
            }));
        }
    }
    fn place(&mut self, row: &Row, body: &Body) -> Emit {
        let dir = body.dir();
        let side = if row.fixed { 1. } else { dir };
        let mut offset = [row.at[0] * side, row.at[1]];
        for axis in 0..2 {
            if row.jitter[axis] != 0. {
                let by = self.rand.float(0., 1.) * row.jitter[axis];
                offset[axis] += if axis == 0 { by * side } else { by };
            }
            offset[axis] += (body.wearer.motion.velocity[axis] * row.trail[axis]).clamp(-36., 36.);
        }
        if LIFTED.contains(&row.kind) && !SLOT.contains(&row.kind) && !body.sitting && !body.in_bed {
            offset[1] += body.lift;
        }
        if row.kind == 0x12f && WINTER_ARMOUR.iter().all(|&(slot, id)| body.wearer.worn[slot] == id) {
            offset[1] -= 13.;
        }
        let mut emit = body.emit(row.kind, offset);
        if matches!(row.when, Step | StepWalking) {
            emit.at = body.block().map(|v| v as f32 * 32. + 16.);
        }
        emit.angle = match row.turn {
            Turn::Facing(by) => by * dir,
            Turn::To(angle) => angle,
            Turn::Side(right, left) => if body.wearer.motion.left { left } else { right },
            Turn::Spin => (self.clock * 500.).rem_euclid(360.),
            // The original sends all nine before it sends one again.
            Turn::Planet => -dir * self.rand.int(1, 10) as f32,
        };
        if let Some([x, y]) = row.target {
            emit.target = [emit.at[0] + offset[0] + x * side, emit.at[1] + offset[1] + y];
            // Sent off with `AddEmitter` from the very spot, which the way to the target starts from.
            if matches!(row.when, Each(_)) {
                (emit.at, emit.offset) = ([0, 1].map(|i| emit.at[i] + offset[i]), [0.; 2]);
            }
        }
        emit.waits = row.waits;
        emit.variant = match row.variant {
            ITEM => i32::from(body.worn()[row.slot]),
            PUNCHES => i32::from(body.wearer.motion.punching),
            variant => variant,
        };
        if row.sided {
            emit.variant = dir as i32;
        }
        if row.feathered {
            emit.frames = Some([self.rand.int(0, 2), 0x13]);
        }
        emit.scale = row.size;
        emit.tint = row.tint;
        if row.gap > 0. {
            emit.delay = self.rand.float(0., row.gap);
        }
        emit.sound = row.loud;
        emit
    }
}
/// `PhoenixSicklesRenderObject::EmitFrontArmParticles` and `EmitBackArmParticles`, 5.43 1407768b0
/// and 140775dc0: flames from both blades, which trail downwards in a jump.
fn sickles(body: &Body, events: &Events, all: &mut Vec<Ask>) {
    let m = &body.wearer.motion;
    if body.wearer.worn[HAND] != PHOENIX_SICKLES || m.punching || m.ghost || body.in_bed {
        return;
    }
    let (dir, feet) = (body.dir(), body.wearer.feet);
    let leaps = events.leapt && m.velocity[1] < 0.;
    let walks = m.on_ground && m.velocity[0] != 0.;
    for (slot, arm) in crate::clothing::hands::sickle_arms(m, events.leapt).into_iter().enumerate() {
        let back = slot == 0;
        let (sin, cos) = (dir * arm).to_radians().sin_cos();
        let blade = [if back && !walks { 20. } else { -20. } * dir, 4. + 8.];
        let (out, up) = if leaps { (if back { 18. } else { -18. }, 10.) } else { (0., -26.) };
        let at = [
            feet[0] + (if back { 8. } else { -7. } + out) * dir + blade[0] * cos - blade[1] * sin,
            feet[1] - 14. + up + blade[0] * sin + blade[1] * cos,
        ];
        let mut recipe = Recipe::new(0x67f);
        recipe.emitter = Box::new(move |vars, _| {
            (vars.inf_life_time, vars.inf_particles, vars.particles_per_emission) = (true, true, 1);
            vars.emission_interval = if leaps { 0.05 } else { 0.2 };
        });
        recipe.particle = look::blade_flame(leaps, back, if back { -dir } else { dir });
        let emit = Emit { at, ..body.emit(0x67f, [0.; 2]) };
        let slot = Some(u32::from(PHOENIX_SICKLES) * 16 + slot as u32);
        all.push(Ask { slot, emit, recipe: Some(Arc::new(recipe)) });
    }
}
/// 5.63 140243a10, while the wearer does not punch.
fn guardian_life(_: [f32; 2], rand: &mut Rand) -> f32 {
    rand.float(1.15, 1.45)
}
/// PinkBearSuitRenderObject::HandleParticles, 5.63 14010e310: shorter while the wearer moves.
fn bear_life(velocity: [f32; 2], _: &mut Rand) -> f32 {
    if velocity == [0.; 2] { 2. } else { 0.5 }
}
/// The recipes that are the same for everyone.
static RECIPES: LazyLock<Vec<Option<Arc<Recipe>>>> = LazyLock::new(|| {
    ROWS.iter().map(|row| (row.special() && !row.moves()).then(|| row.recipe(1., [0.; 2]))).collect()
});

/// The Rift Cape (5.43 `RiftCapeRenderObject::AddTrailParticles`) and the Rift Wings (5.43
/// 140771430), which players set up themselves.
fn rift(body: &Body, events: &Events, all: &mut Vec<Ask>) {
    let m = &body.wearer.motion;
    let [vx, vy] = m.velocity;
    let mut hold = |slot: u32, emit: Emit| all.push(Ask { slot: Some(slot), emit, recipe: None });
    match body.wearer.worn[BACK] {
        RIFT_CAPE => {
            let behind = |kind, x: f32| {
                let mut emit = body.emit(kind, [x * body.dir(), -16.]);
                emit.target = [emit.at[0] - 32. * body.dir() + emit.offset[0], emit.at[1] - 16.];
                emit.angle = 0.;
                emit
            };
            if body.cape_aura == Some(1) {
                hold(u32::from(RIFT_CAPE) * 16, behind(0x250, -16.));
            }
            if vx != 0. {
                hold(u32::from(RIFT_CAPE) * 16 + 1, behind(0x251, 0.));
            }
        }
        RIFT_WINGS => {
            let slot = u32::from(RIFT_WINGS) * 16;
            if let Some(kind) = body.wing_trail.filter(|_| vx != 0. || vy != 0.) {
                hold(slot + u32::from(kind), body.emit(0x419 + u32::from(kind), [0., 0.]));
            }
            if body.wing_stamp && body.winged && events.jumped {
                hold(slot + 3, body.emit(0x41c, [0., 0.]));
                hold(slot + 4, body.emit(0x41d, [0., 0.]));
            }
        }
        _ => {}
    }
}

/// Where `AvatarRenderData` puts the emitters of the slots for somebody who sits or lies in bed.
pub fn slot_seat(player: &Player) -> Option<[f32; 2]> {
    if !player.extra.seat.sitting && !crate::furniture::sleeping_on_bed(player) {
        return None;
    }
    let tile = [0, 1].map(|i| ((player.position[i] + player.size[i] * 0.5) / 32.).floor() * 32. + 16.);
    let boots = if player.looks()[SHOES] == 9612 { 8. } else { 0. };
    Some([tile[0], tile[1] + 8. + boots])
}

/// Where the emitters of the slots are, whatever their class says.
pub fn slot_place(player: &Player) -> [f32; 2] {
    slot_seat(player).unwrap_or_else(|| {
        let lift = crate::avatar_render::body_lift_at(player, player.pose.clock);
        [player.position[0] + player.size[0] * 0.5, player.position[1] + player.size[1] + lift]
    })
}

/// Two items whose smoke depends on the holiday: the Ghastly Robe (5.63 1401df150) and the Zephyr
/// Helm (5.63 14004c7b0).
fn festive(body: &Body, all: &mut Vec<Ask>) {
    const ROBE: u16 = 5088;
    const HELM: u16 = 5322;
    const HALLOWEEN: u32 = 8;
    const WINTERFEST: u32 = 9;
    let m = &body.wearer.motion;
    if m.ghost {
        return;
    }
    let moving = m.velocity != [0.; 2];
    if body.wearer.worn[SHIRT] == ROBE {
        let kind = match (moving, body.holiday) {
            (false, _) => 0x19,
            (true, HALLOWEEN) => 0x20,
            (true, _) => 0x1a,
        };
        // The moving smoke is blown backwards.
        let angle = if !moving { 0. } else if m.left { 270. } else { 90. };
        all.push(Ask { slot: Some(u32::from(ROBE) * 16), emit: Emit { angle, ..body.emit(kind, [0.; 2]) }, recipe: None });
    }
    if body.wearer.worn[HAT] == HELM && moving && !body.fighter {
        let kind = if body.holiday == WINTERFEST { 0x2a } else { 0x29 };
        all.push(Ask { slot: Some(u32::from(HELM) * 16), emit: Emit { angle: 0., ..body.emit(kind, [0.; 2]) }, recipe: None });
    }
}

/// The sparkles of the tenth item, 5.43 `AddClothingParticles` 140a249f1.
fn artifact(id: u16) -> Option<u32> {
    Some(match id {
        5078 | 5126 => 0x11,
        7166 | 7168 => 0x76,
        7170..=7174 | 9212 => 0x77,
        5128..=5142 => 0x1d,
        5084 | 5180 => 0x12,
        5182..=5196 => 0x1c,
        5080 | 5144 => 0x13,
        5146..=5160 => 0x1e,
        5082 | 5162 => 0x14,
        5164..=5178 => 0x1f,
        _ => return None,
    })
}
/// What does not come from an item with a class: artifacts, and the glow of state bits 28 to 31.
fn flagged(body: &Body, all: &mut Vec<Ask>) {
    let m = &body.wearer.motion;
    if m.hidden {
        return;
    }
    if let Some(kind) = artifact(body.artifact) {
        let ahead = if body.sitting { [0.; 2] } else { [2.5 * body.dir(), 0.] };
        all.push(Ask { slot: Some(ARTIFACT), emit: Emit { angle: 0., ..body.emit(kind, ahead) }, recipe: None });
    }
    if body.state[0] >> 28 != 0 && !m.ghost {
        all.push(Ask { slot: Some(FLAGGED), emit: Emit { angle: 0., ..body.emit(0x26, [0.; 2]) }, recipe: None });
    }
}

#[cfg(test)]
#[path = "emitters_tests.rs"]
mod tests;
