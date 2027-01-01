//! The 5.63 `ParticleSystem` types that servers send and that ghosts, bees and pinatas emit.
//! `Particle::Init` 1408416b0, `Particle::Update` 140858220, `Particle::Render` 1408467a0 and
//! `ParticleSystem::Add` 1409cf270; names from 5.43. The older puffs and emote particles stay
//! in `interaction_effects`. See docs/research/particles.md for the types that are missing.
use crate::{
    assets::TextureData,
    avatar::Camera,
    emotes::Rand,
    render::{Canvas, Rect},
};
use std::collections::HashMap;

const SHEET: &str = "game/particles.rttex";
const LIMIT: usize = 512;

/// The item sheets the two leaf bombs are drawn from: (type, item, cell).
const BOMB_CELLS: [(i32, u16, [u32; 2]); 2] = [(0x5c, 0x722, [7, 5]), (0xe3, 0xaae, [9, 2])];
/// Textures these particles need beside the main sheet.
pub const ASSETS: [&str; 7] = [
    "game/particles2.rttex",
    "game/particles4.rttex",
    "game/particles5.rttex",
    "game/particles6.rttex",
    "game/particles7.rttex",
    "game/particles8.rttex",
    crate::battle::ICONS,
];
pub const ITEMS: [u16; 11] =
    [0x722, 0xaae, 0x106, 2, 0x3e2, 0xf2, 0x4d6, 0x101e, 0x104a, 0x10b6, 0x17de];

#[derive(Clone, Debug, PartialEq)]
pub struct Particle {
    pub kind: i32,
    pub pos: [f32; 2],
    pub vel: [f32; 2],
    /// Degrees.
    pub angle: f32,
    pub value: f32,
    pub value2: f32,
    pub life: f32,
    pub start: [f32; 2],
    /// A cell offset, state or packed colour, as in the original.
    pub frame: i32,
    /// `noHitID`: an owner, a target or a mode.
    pub hit: i32,
    pub(crate) priority: u8,
}

/// `ParticleSystem::Add` arguments after the type and position.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Add {
    pub angle: f32,
    pub value: f32,
    pub value2: f32,
    pub hit: i32,
}

/// What a particle may look up while it moves.
pub struct Scene<'a> {
    /// Centre and facing of a player by net ID.
    pub player: &'a dyn Fn(i32) -> Option<([f32; 2], bool)>,
    /// What a player holds, for whips and yo-yos.
    pub hold: &'a dyn Fn(i32) -> Option<Hold>,
    /// `m_adjustedPartOffset`: how far a player is drawn from where it stands. The first number
    /// points ahead.
    pub offset: &'a dyn Fn(i32) -> [f32; 2],
    /// Whether a world position is in a colliding tile or outside the map.
    pub solid: &'a dyn Fn([f32; 2]) -> bool,
    /// Width and height of the camera in world pixels.
    pub camera: [f32; 2],
    /// A player's speed, and the y of its feet.
    pub speed: &'a dyn Fn(i32) -> Option<[f32; 2]>,
    pub feet: &'a dyn Fn(i32) -> Option<f32>,
    /// Whether a world position is in water.
    pub water: &'a dyn Fn([f32; 2]) -> bool,
    /// Width and height of the world in pixels.
    pub world: [f32; 2],
    /// Where the local player is.
    pub local: Option<[f32; 2]>,
}

/// A scene without anybody in it, for tests.
#[cfg(test)]
pub const QUIET: Scene = Scene {
    player: &|_| None,
    hold: &|_| None,
    offset: &|_| [0.; 2],
    solid: &|_| false,
    camera: [512., 384.],
    speed: &|_| None,
    feet: &|_| None,
    water: &|_| false,
    world: [3200., 1920.],
    local: None,
};

/// The end of a player's arm.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hold {
    /// `GetHandSpot`.
    pub spot: [f32; 2],
    /// The shoulder and 8 px along the arm, where a yo-yo's string is tied.
    pub string: [f32; 2],
    pub item: u16,
}

/// `OnBadSmell`, `OnGoodSmell` and `OnReallyGoodSmell`, with the net ID of who does not mind.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Smell {
    Bad(Option<i32>),
    Good,
    ReallyGood(i32),
}

#[derive(Clone, Debug)]
pub struct Particles {
    slots: Vec<Option<Particle>>,
    pub(crate) rand: Rand,
    pub sounds: Vec<(&'static str, [f32; 2])>,
    /// Instrument notes, which play as music from everywhere at once.
    pub music: Vec<String>,
    /// A big firework turned the sky white (`Background::m_flashAlpha` 1). For the caller to take.
    pub flash: bool,
    /// Where something smelled in the last update, for the player there.
    pub smells: Vec<([f32; 2], Smell)>,
    /// Where the local player was on the last tick.
    followed: Option<[f32; 2]>,
    /// Milliseconds, for the sine pulses.
    clock: f64,
    /// The camera size of the last update.
    camera: [f32; 2],
}
impl Default for Particles {
    fn default() -> Self {
        Self {
            slots: Vec::new(),
            rand: Rand::default(),
            sounds: Vec::new(),
            music: Vec::new(),
            flash: false,
            smells: Vec::new(),
            followed: None,
            clock: 0.,
            camera: [1024., 768.],
        }
    }
}

/// `SetFloatWithTarget` 140d0b6d0.
pub(crate) fn toward(value: &mut f32, target: f32, step: f32) {
    *value += (target - *value).clamp(-step.abs(), step.abs());
}
fn direction(degrees: f32) -> [f32; 2] {
    let (sin, cos) = degrees.to_radians().sin_cos();
    [cos, sin]
}
/// The spray of flames and shots: within five degrees of the aim and 20 px/s of the speed.
fn thrown(rand: &mut Rand, arg: Add) -> [f32; 2] {
    let angle = arg.angle + rand.float(-5., 5.);
    sprayed(rand, Add { angle, ..arg })
}
fn sprayed(rand: &mut Rand, arg: Add) -> [f32; 2] {
    let aim = direction(arg.angle);
    let push = if arg.value == -1. { 0. } else { arg.value / 0.2 };
    aim.map(|v| rand.float(-20., 20.) + v * push)
}
/// Fades in over the first quarter second of one and out over the last.
fn faded(value: f32, life: f32, dt: f32) -> f32 {
    if life > 0.75 {
        (value + dt * 4.).min(1.)
    } else if life < 0.25 {
        (value - dt * 4.).max(0.)
    } else {
        1.
    }
}
fn pulse(period: f64, ms: f64) -> f32 {
    ((ms % period) / period * std::f64::consts::TAU).sin() as f32
}
/// `WorldRenderer::PickNoteFromY` 14046f8c0: the note of a staff row, moved by `shift`.
fn note(row: i32, shift: i32, drum: bool) -> i32 {
    const STAFF: [i32; 14] = [24, 22, 20, 18, 17, 15, 13, 12, 10, 8, 6, 5, 3, 1];
    let row = row.rem_euclid(14);
    if drum { row.saturating_add(shift).rem_euclid(7) } else { STAFF[row as usize].saturating_add(shift).clamp(0, 25) }
}
/// The instrument of a note particle.
fn instrument(kind: i32) -> Option<&'static str> {
    Some(match kind {
        0x4a => "piano",
        0x4b => "bass",
        0x4c => "drum",
        0xe0 => "sax",
        0x107 => "lyre",
        0x184 => "electric_guitar",
        _ => return None,
    })
}
/// The flight of a paper airplane: it speeds up diving, slows down climbing and loops. `value`
/// is the speed and `value2` the spin in degrees per second.
fn glide(p: &mut Particle, dt: f32) {
    let before = p.angle;
    p.vel = direction(before).map(|v| v * p.value * 0.25);
    p.angle = (before + dt * p.value2).rem_euclid(360.);
    // Too slow to pass the vertical: it falls straight down.
    let dives = |from: f32, to: f32| from < 90. && to > 90. && to < 180.;
    if p.value < 400. && (dives(before, p.angle) || (before > 90. && before < 180. && p.angle < 90.)) {
        p.angle = 90.;
        p.value2 = 0.;
    }
    let angle = p.angle;
    p.value2 += if !(90. ..=270.).contains(&angle) { dt * 50. } else { -dt * 50. };
    let steep = (1. - angle.to_radians().cos().abs()) * dt;
    let down = angle < 180.;
    p.value += if down { steep * 350. } else { -steep * 400. } - dt * 15.;
    // Slow planes drop their nose, fast ones raise it.
    let (slow, fast) = ((p.value - 400.) * 0.6, (p.value - 600.) * 0.6);
    let (vertical, slow_turn, fast_turn) = if down { (90., -1., 3.5) } else { (270., 3.5, 1.) };
    let side = if angle <= vertical { 1. } else { -1. };
    if angle != 270. {
        if slow < 0. {
            p.value2 += side * slow * slow_turn * dt;
        }
        if fast > 0. {
            p.value2 += side * fast * if down { -fast_turn } else { fast_turn } * dt;
        }
    }
    if p.value < 0. {
        p.value = 0.;
        // Hanging nose up without any spin, it tips over.
        if p.angle == 270. && p.value2 == 0. {
            (p.angle, p.value2) = if p.frame == 0 { (89., -90.) } else { (91., 90.) };
        }
    }
    p.value = p.value.min(700.);
    p.value2 = p.value2.clamp(-720., 720.);
}
/// MAKE_RGBA packs b, g, r, a from the high byte down.
fn unpack(colour: i32) -> [u8; 3] {
    let c = colour as u32;
    [(c >> 8) as u8, (c >> 16) as u8, (c >> 24) as u8]
}
fn alpha(value: f32) -> u8 {
    (value.clamp(0., 1.) * 255.) as u8
}

/// Single particle types; `Particles::add` expands the others into these.
const SINGLE: &[i32] = &[
    1, 2, 7, 0xb, 0xd, 0x11, 0x14, 0x18, 0x1b, 0x1c, 0x23, 0x25, 0x26, 0x27, 0x28, 0x29, 0x2a, 0x2b, 0x2d,
    0x2f, 0x31, 0x32, 0x41, 0x48, 0x49, 0x5b, 0x5c, 0x60, 0x6c, 0x75, 0x76, 0x7c, 0x84, 0x87, 0x94, 0x9a, 0xa7,
    0xc1, 0xc2, 0xc3, 0xc5, 0xcd, 0xd4, 0xd5, 0xd8, 0xe1, 0xe3, 0xe4, 0xeb, 0x114, //
    // Pet battles and punches.
    9, 0xa, 0x12, 0x16, 0x17, 0x19, 0x1a, 0x34, 0x37, 0x39, 0x3b, 0x3c, 0x3d, 0x3f, 0x44, 0x46, 0x4f, 0x51, 0x55,
    0x57, 0x59, 0x5e, 0x63, 0x64, 0x66, 0x67, 0x6a, 0x6d, 0x6e, 0x73, 0x7a, 0x80, 0x86, 0x89, 0x8b, 0x8d, 0x8f, 0x93,
    0x9b, 0x9c, 0x9d, 0xa3, 0xa5, 0xab, 0xac, 0xad, 0xae, 0xaf, 0xb0, 0xb1, 0xb2, 0xb3, 0xb4, 0xb5, 0xb6, 0xb7, 0xb8,
    0xb9, 0xba, 0xbb, 0xbc, 0xbd, 0xbe, 0xc4, 0xc7, 0xd3, 0xe6, 0xed, //
    // Weapons.
    3, 8, 0xc, 0xf, 0x10, 0x15, 0x1e, 0x1f, 0x35, 0x3e, 0x40, 0x47, 0x4d, 0x54, 0x56, 0x68, 0x69, 0x70, 0x78, 0x79,
    0x7b, 0x81, 0x83, 0x85, 0x8a, 0x8e, 0x90, 0x91, 0x92, 0x9e, 0x9f, 0xa0, 0xa1, 0xa4, 0xa6, 0xaa, 0xc0, 0xc8, 0xc9,
    0xca, 0xcb, 0xcf, 0xd1, 0xd2, 0xd9, 0xda, 0xe2, 0xe5, 0xf1, 0xf3, 0xf6, 0xfa, 0xfb, 0xfc, 0x103, 0x104, 0x10a,
    0x113, 0x115, 0x116, 0x117, 0x122, 0x12a, 0x12b, 0x12d, 0x143, 0x144, 0x14d, 0x153, 0x158, 0x15b, 0x16a, 0x170,
    0x17b, 0x17c, 0x17d, 0x17f, 0x182, 0x187, 0x188, 0x189, //
    0xfe, //
    // Notes, planes, suction, popcorn and the like.
    0x4a, 0x4b, 0x4c, 0x7f, 0xbf, 0xc6, 0xce, 0xd0, 0xdb, 0xdc, 0xe0, 0xef, 0xf0, 0x107, 0x172, 0x173,
    0x184, //
    // Deaths.
    0x135, 0x152,
];
/// Beams stretch from their start to the target; the particle's middle is what is drawn.
const BEAMS: [i32; 16] =
    [0xa, 0x34, 0x3d, 0x3f, 0x67, 0x6d, 0x6e, 0x8b, 0x81, 0x83, 0xc0, 0xf6, 0xfb, 0x12a, 0x14d, 0x17c];
/// The hand items that recolour a whip and a neutron beam.
const CRACKER_WHIP: u16 = 0x178a;
const DOOM_CANNON: u16 = 0x17c6;
/// The numbers a battle shows: hit, heal, critical hit and countdown.
pub const NUMBERS: [i32; 4] = [0xab, 0xac, 0xad, 0xb5];

impl Particles {
    pub fn alive(&self) -> impl Iterator<Item = &Particle> {
        self.slots.iter().flatten()
    }

    pub fn iter(&self) -> impl Iterator<Item = &Particle> {
        self.slots.iter().flatten()
    }
    pub fn rand(&mut self) -> &mut Rand {
        &mut self.rand
    }
    fn spread(&mut self, at: [f32; 2], x: f32, y: f32) -> [f32; 2] {
        let dy = self.rand.float(-y, y);
        let dx = self.rand.float(-x, x);
        [at[0] + dx, at[1] + dy]
    }
    /// Stink is noticed by the first player it reaches, two kinds not by who they come from.
    fn smell(&mut self, p: &Particle) {
        let smell = match p.kind {
            0xe => Smell::Bad(None),
            0x11 => Smell::Bad(Some(p.hit)),
            0xdc => Smell::Good,
            0x186 => Smell::ReallyGood(p.hit),
            _ => return,
        };
        self.smells.push((p.pos, smell));
    }
    fn sound(&mut self, file: &'static str, at: [f32; 2]) {
        if self.sounds.len() < 64 {
            self.sounds.push((file, at));
        }
    }

    /// `ParticleSystem::Add`. False when this client does not have the type yet.
    pub fn add(&mut self, kind: i32, at: [f32; 2], arg: Add) -> bool {
        if !at.iter().chain([&arg.angle, &arg.value, &arg.value2]).all(|v| v.is_finite()) {
            return false;
        }
        if let Some([beam, flash]) = crate::punch_particles::beam_and_flash(kind) {
            self.add(beam, at, Add { value2: 0., hit: 0, ..arg });
            self.add(flash, at, Add { value: 1., ..Add::default() });
            return true;
        }
        if let Some(all) = crate::more_particles::group(kind, at, arg, &mut self.rand, &mut self.sounds) {
            for (kind, at, arg) in all {
                self.add(kind, at, arg);
            }
            return true;
        }
        let turn = |rand: &mut Rand| rand.float(0., 360.);
        match kind {
            0x1d => {
                for _ in 0..30 {
                    let value = self.rand.float(30., 100.);
                    let angle = turn(&mut self.rand);
                    let p = self.spread(at, 16., 16.);
                    self.add(0x1b, p, Add { angle, value, ..Add::default() });
                }
            }
            0x22 | 0x24 | 0x97 | 0xa8 => {
                for _ in 0..10 {
                    let angle = if kind == 0x22 {
                        (self.rand.float(-80., 80.) + arg.angle).rem_euclid(360.)
                    } else {
                        turn(&mut self.rand)
                    };
                    let p = self.spread(at, 8., 8.);
                    let (child, value) = match kind {
                        0x97 => (0x23, 1.),
                        0xa8 => (0xa7, arg.value),
                        _ => (0x23, 0.),
                    };
                    self.add(child, p, Add { angle, value, ..Add::default() });
                }
                if kind == 0x97 {
                    self.sound("audio/splash.wav", at);
                }
            }
            0x2c | 0xd7 => {
                let (count, child, file) =
                    if kind == 0x2c { (10, 0xb, "audio/terraform.wav") } else { (5, 0xd8, "audio/bubble_boil.wav") };
                self.sound(file, at);
                for _ in 0..count {
                    let value = self.rand.float(2., 6.);
                    let p = self.spread(at, 16., 16.);
                    self.add(child, p, Add { value, ..Add::default() });
                }
            }
            0x2e => {
                self.sound("audio/levelup2.wav", at);
                for _ in 0..16 {
                    let angle = turn(&mut self.rand);
                    let p = self.spread(at, 8., 8.);
                    self.add(0x2f, p, Add { angle, ..Add::default() });
                }
            }
            0x30 => {
                for _ in 0..16 {
                    let p = self.spread(at, 16., 16.);
                    self.add(0x31, p, Add::default());
                }
            }
            0x42 | 0x43 => {
                self.sound("audio/gulp.wav", at);
                for _ in 0..if kind == 0x42 { 3 } else { 8 } {
                    let p = self.spread(at, 8., 8.);
                    self.add(0x41, p, Add::default());
                }
            }
            0x5a => {
                self.sound("audio/cumbia_horns.wav", at);
                for i in 0..8 {
                    let p = self.spread(at, 16., 16.);
                    self.add(0x49, p, Add { angle: i as f32 * 22.5 + 180., value: 180., ..Add::default() });
                }
            }
            0x61 | 0x88 => {
                for i in 0..8 {
                    let angle = (self.rand.float(-20., 20.) + i as f32 * 33.75 + 135.) % 360.;
                    let p = self.spread(at, 16., 16.);
                    let child = if kind == 0x61 { 0x60 } else { 0x87 };
                    self.add(child, p, Add { angle, value: arg.value, ..Add::default() });
                }
                let glass = kind == 0x61 && arg.value as i32 == 0x1282;
                self.sound(if glass { "audio/punch_glass.wav" } else { "audio/bigboom.wav" }, at);
            }
            0xdd => {
                for _ in 0..8 {
                    let angle = self.rand.float(250., 290.);
                    let y = at[1] + self.rand.float(0., 16.);
                    let x = at[0] + self.rand.float(-4., 4.);
                    self.add(0x60, [x, y], Add { angle, value: arg.value, ..Add::default() });
                }
                self.sound("audio/ch_slash.wav", at);
            }
            0x77 => {
                for _ in 0..6 {
                    for child in [0x75, 0x76] {
                        let p = self.spread(at, 16., 16.);
                        self.add(child, p, Add::default());
                    }
                }
                self.sound("audio/bell.wav", at);
            }
            0x7d => {
                let count = if (1. ..=20.).contains(&arg.value) { arg.value as i32 } else { 20 };
                for _ in 0..count {
                    let p = self.spread(at, 8., 8.);
                    self.add(0x7c, p, Add::default());
                }
                self.sound("audio/pop.wav", at);
            }
            0x96 => {
                for _ in 0..6 {
                    let value = self.rand.float(10., 50.);
                    let angle = turn(&mut self.rand);
                    let p = self.spread(at, 16., 10.);
                    self.add(0x2b, p, Add { angle, value, ..Add::default() });
                }
                self.sound("audio/flame_go.wav", at);
            }
            0xa2 => {
                for i in 0..10 {
                    let angle = if arg.value <= 0.1 {
                        self.rand.float(arg.angle - 20., arg.angle + 20.)
                    } else {
                        turn(&mut self.rand)
                    };
                    let p = self.spread(at, 4., 4.);
                    self.add(0x14, p, Add { angle, value: i as f32 * 0.1, ..Add::default() });
                }
            }
            0xcc => {
                for group in 0..6 {
                    let delay = self.rand.float(0., 2.);
                    let value = if group == 0 { 0.1 } else { delay };
                    let mut angle = turn(&mut self.rand);
                    let p = [at[0] + self.rand.float(-16., 16.), at[1] + self.rand.float(-16., 16.)];
                    let value2 = (self.rand.int(0, 3) + 1) as f32;
                    for _ in 0..6 {
                        self.add(0xcd, p, Add { angle, value, value2, hit: 0 });
                        angle = (angle + 60.) % 360.;
                    }
                }
            }
            0xd6 => {
                for i in 0..10 {
                    let p = self.spread(at, 4., 4.);
                    self.add(0xd5, p, Add { angle: arg.angle, value: i as f32 * 0.05, ..Add::default() });
                }
                self.sound("audio/pop.wav", at);
            }
            _ if SINGLE.contains(&kind)
                || crate::punch_particles::known(kind)
                || crate::thrown_items::known(kind)
                || crate::small_details::known(kind)
                || crate::state_particles::known(kind)
                || crate::lightning_punch::known(kind)
                || crate::find_arrow::known(kind)
                || crate::more_particles::known(kind) =>
            {
                self.single(kind, at, arg)
            }
            _ => return false,
        }
        true
    }

    fn single(&mut self, kind: i32, at: [f32; 2], arg: Add) {
        if matches!(kind, 0x84 | 0x94) {
            // One carved mark per player.
            for slot in &mut self.slots {
                if slot.as_ref().is_some_and(|p| matches!(p.kind, 0x84 | 0x94) && p.hit == arg.value as i32) {
                    *slot = None;
                }
            }
        }
        let p = self.init(kind, at, arg);
        // From thirty on, these replace their own oldest particle.
        if matches!(kind, 0x2a | 0x2d | 0xc5 | 0xdc) {
            let same: Vec<_> = (0..self.slots.len())
                .filter(|&i| self.slots[i].as_ref().is_some_and(|p| p.kind == kind))
                .collect();
            let life = |i: usize| self.slots[i].as_ref().map_or(0., |p| p.life);
            if same.len() >= 30
                && let Some(&i) = same.iter().min_by(|&&a, &&b| life(a).total_cmp(&life(b)))
            {
                self.slots[i] = Some(p);
                return;
            }
        }
        if let Some(slot) = self.slots.iter_mut().find(|s| s.is_none()) {
            *slot = Some(p);
        } else if self.slots.len() < LIMIT {
            self.slots.push(Some(p));
        } else if let Some(slot) = self.slots.iter_mut().min_by_key(|s| s.as_ref().map_or(0, |p| p.priority)) {
            *slot = Some(p); // the first of the lowest priority
        }
    }

    fn init(&mut self, kind: i32, at: [f32; 2], arg: Add) -> Particle {
        let mut p = Particle {
            kind,
            pos: at,
            vel: [0.; 2],
            angle: arg.angle,
            value: arg.value,
            value2: 0.,
            life: 1.,
            start: at,
            frame: 0,
            hit: arg.hit,
            priority: 100,
        };
        if crate::punch_particles::init(&mut p, arg, &mut self.rand)
            || crate::thrown_items::init(&mut p, arg, &mut self.rand)
            || crate::small_details::init(&mut p, &mut self.rand)
            || crate::state_particles::init(&mut p, arg)
            || crate::lightning_punch::init(&mut p, arg, &mut self.rand)
            || crate::find_arrow::init(&mut p, arg, &mut self.rand, &mut self.sounds)
            || crate::more_particles::init(&mut p, arg, &mut self.rand, &mut self.sounds, self.camera)
        {
            return p;
        }
        let rand = &mut self.rand;
        let mut speed = None;
        match kind {
            1 => {
                p.life = 0.5;
                p.angle = rand.float(0., 360.);
            }
            2 => {
                p.life = 0.5;
                p.angle = rand.float(0., 360.);
                p.value2 = 0.1;
            }
            7 => {
                p.life = 2.;
                p.angle = rand.float(0., 360.);
                p.value = rand.float(-720., 720.);
                p.value2 = rand.float(0.5, 2.);
                p.vel = direction(p.angle).map(|v| v * 60.);
                p.pos = std::array::from_fn(|i| at[i] + p.vel[i] / 6.);
            }
            0xb => {
                p.life = 0.3;
                p.angle = rand.float(0., 360.);
            }
            0xd => {
                p.life = 2.;
                p.angle = rand.float(0., 360.);
                p.value2 = arg.value;
                p.value = 0.;
            }
            0x11 | 0xdc => {
                p.value = 0.1;
                p.value2 = 0.4;
                p.vel[1] = -30.;
                p.life = rand.float(0., 1.) + 1.5;
            }
            0x14 => {
                p.frame = (arg.value * 1000.) as i32;
                p.angle = rand.float(0., 360.);
                p.value = 0.;
                p.value2 = 0.1;
                p.vel = direction(arg.angle).map(|v| v * 20.);
            }
            0x18 => {
                p.angle = if arg.value == 0. { rand.float(0., 360.) } else { rand.float(180., 360.) };
                p.life = 2.;
                p.value = rand.float(-720., 720.);
                p.value2 = 1.;
                speed = Some(rand.float(40., 160.));
                p.frame = rand.int(0, 4);
            }
            0x1b => {
                p.life = 2.;
                p.vel = direction(arg.angle).map(|v| v * arg.value);
                p.vel[1] -= 150.;
                p.value = rand.float(-1., 1.);
                p.value2 = 0.5;
            }
            0x1c => {
                p.life = 2.;
                p.vel = [at[0], 10.];
                p.angle = rand.float(0., 360.);
                p.value = 60.;
                p.value2 = 1.;
            }
            0x23 | 0xa7 => {
                speed = Some(if kind == 0x23 && arg.value == 1. { 240. } else { 60. });
                p.value2 = arg.value;
            }
            0x25..=0x28 | 0x49 | 0x5c | 0xe3 => {
                if kind < 0x29 {
                    p.kind = 0x25;
                    p.frame = kind - 0x25;
                }
                p.life = 10.;
                p.value = 0.25;
                p.value2 = 1.;
                speed = Some(arg.value);
            }
            0x29 => {
                p.life = 2.;
                speed = Some(if arg.value >= 0. { rand.float(170., 220.) } else { rand.float(40., 170.) });
                p.frame = arg.value.abs() as i32;
                p.value = rand.float(0.7, 1.2);
                p.value2 = 1.;
            }
            0x2a | 0x2d | 0xc3 | 0xe1 => {
                p.priority = 0;
                p.life = if kind == 0xc3 { 6. } else { rand.float(20., 30.) };
                p.value = rand.float(0.5, 1.2);
                p.value2 = 1.;
                p.angle = rand.float(0., 360.);
            }
            0x2b | 0x37 | 0x39 | 0x44 | 0x5e | 0xed | 0x8e | 0x12d | 0xf3 | 0x103 | 0x113 | 0x15b | 0x182 => {
                p.angle = match kind {
                    0x39 | 0x44 | 0x8e | 0x12d => rand.float(0., 360.),
                    0xf3 | 0x15b => arg.angle,
                    _ => 0.,
                };
                match kind {
                    0x44 => p.frame = rand.int(0, 4),
                    0x15b => p.frame = rand.int(0, 3),
                    // The horns that breathe it.
                    0x113 => p.frame = arg.value2 as i32,
                    _ => {}
                }
                p.vel = thrown(rand, arg);
                p.value = 0.1;
                p.value2 = 1.;
                p.life = 0.4;
            }
            0x2f => {
                p.frame = rand.int(0, 2);
                p.value = rand.float(50., 100.);
                p.value2 = rand.float(0., 360.);
                p.life = 4.;
                p.vel = direction(p.value2).map(|v| v * p.value);
            }
            0x31 => {
                p.value = rand.float(-10., 0.);
                if arg.value == 1. {
                    p.value = 0.;
                }
                p.life = 10.;
                p.angle = rand.int(0, 2) as f32 * 180.;
                p.vel = [rand.float(-8., 8.), rand.float(-30., 30.)];
            }
            0x32 => {
                p.vel[1] = rand.float(-10., 10.);
                p.vel[0] = rand.float(5., 25.);
                if arg.angle > 90. && arg.angle < 270. {
                    p.vel[0] = -p.vel[0];
                }
                p.life = rand.float(5., 10.);
                p.value = 0.1;
            }
            0x41 => {
                p.value = 1.;
                p.angle = rand.float(0., 360.);
                p.value2 = rand.float(270., 720.);
                p.vel = [rand.float(-20., 20.), rand.float(-30., 0.)];
                if p.vel[0] < 0. {
                    p.value2 = -p.value2;
                }
            }
            0x48 => {
                p.value = 0.;
                p.frame = arg.value as i32;
                p.life = rand.float(0.75, 1.);
            }
            0x5b => {
                p.life = arg.value;
                p.frame = rand.int(0, 8);
                p.value = 0.1;
                p.value2 = rand.float(-90., 90.);
                p.angle = rand.float(-90., 90.);
                if arg.value > 3. {
                    p.vel[1] = rand.float(self.camera[1] * -0.5, 0.);
                }
                p.vel[0] = rand.float(-20., 20.) + arg.angle;
            }
            0x60 | 0x87 => {
                p.life = 2.;
                p.value = if kind == 0x60 { 2. } else { 1. };
                p.angle = rand.float(0., 360.);
                p.frame = rand.int(0, 3);
                // The seed whose colours the shrapnel takes.
                p.hit = arg.value as i32 / 2 * 2 + 1;
                p.value2 = 0.;
                let out = rand.float(80., 200.);
                p.vel = direction(arg.angle).map(|v| v * out);
                p.start = [if rand.int(0, 4) == 0 { 1. } else { 0. }, 0.];
            }
            0x6c => {
                p.life = 3.;
                p.value = 0.;
            }
            0x75 | 0x76 => {
                p.priority = 0;
                p.frame = [0xffff, 0xffffff, 0xff00ff, 0xffff00ffu32 as i32, 0xff00ffffu32 as i32, 0xff0000ffu32 as i32]
                    [(rand.float(0., 6.) as usize).min(5)];
                p.angle = rand.float(0., 360.);
                p.value = 0.;
                p.hit = i32::from(arg.value2 == 1.);
                p.life = if p.hit == 1 { 2. } else { rand.float(20., 30.) };
                p.value2 = rand.float(0.25, 0.75);
                let heading = rand.float(0., 360.);
                let out = rand.float(0., 100.);
                p.vel = direction(heading).map(|v| v * out);
            }
            // Drawn towards the point it was added at.
            0x9a => {
                p.life = 0.5;
                p.vel = direction(arg.angle).map(|v| -v * arg.value * 2.);
                p.pos = std::array::from_fn(|i| p.pos[i] - p.vel[i] * 0.5);
                p.value2 = 1.;
                p.value = 0.1;
            }
            0x7c => {
                p.value = 1.;
                p.value2 = rand.float(-720., 720.);
                p.vel = direction(rand.float(0., 360.)).map(|v| v * 60.);
            }
            0x84 | 0x94 => {
                p.life = 5.;
                p.value = 6.;
                p.hit = arg.value as i32;
            }
            0x4a | 0x4b | 0x4c | 0xe0 | 0x107 | 0x172 | 0x173 | 0x184 => {
                p.life = 2.;
                p.frame = rand.int(0, 2);
                p.value = 2.;
                p.angle = rand.float(-10., 10.);
                p.value2 = rand.float(-60., 60.);
                p.vel = [rand.float(-16., 16.), rand.float(-25., -15.)];
                // 140844f4a: trumpet and bongo notes come in two
                // colours. The picture is yellow, so they look red and green.
                if matches!(kind, 0x172 | 0x173) {
                    p.hit = rand.int(1, 3);
                }
            }
            // The caller gives the pet's own position.
            0x7f => {
                p.life = 0.5;
                p.value = 1.;
                p.vel = [rand.float(-20., 20.), rand.float(-20., 10.)];
            }
            0xbf | 0xd0 => {
                p.life = 30.;
                p.value = arg.value / 0.2;
                p.vel = direction(arg.angle).map(|v| v * p.value * 0.25);
                p.frame = i32::from(p.vel[0] < 0.);
            }
            0xc6 => {
                p.life = 2.;
                p.value = 0.;
                p.value2 = 1.;
            }
            0xce => {
                p.life = 0.5;
                p.vel = direction(arg.angle).map(|v| v * arg.value);
                p.angle = rand.float(0., 360.);
                p.frame = rand.int(0, 2);
                p.value = rand.float(0.1, 0.3);
            }
            0xdb => {
                p.life = 0.5;
                p.frame = rand.int(0, 2);
                let push = rand.float(70., 120.);
                p.vel = direction(arg.angle).map(|v| v * push);
            }
            0xc1 | 0xef => {
                // The dot starts up to 96 px above and is sucked back down; the machine's is larger.
                let [across, up] = if kind == 0xc1 { [64., 96.] } else { [211.2, 144.] };
                p.frame = rand.int(0, 2);
                p.life = 0.5;
                let distance = rand.float(32., up);
                let width = distance * across / up;
                p.pos = [at[0] + rand.float(-width * 0.5, width * 0.5), at[1] - distance];
                let gap = [at[0] - p.pos[0], at[1] - p.pos[1]];
                p.angle = gap[1].atan2(gap[0]).to_degrees();
                p.vel = gap.map(|v| v / p.life);
                p.value = gap[0].hypot(gap[1]);
                p.value2 = 0.1;
            }
            0xc2 | 0xf0 => {
                let [across, up] = if kind == 0xc2 { [64., 96.] } else { [211.2, 144.] };
                p.life = 0.25;
                p.value = 0.1;
                p.value2 = across / 32.;
                p.pos[1] -= up;
                p.vel[1] = up * 4.;
            }
            0xc5 => {
                p.life = rand.float(0., 1.) + 2.;
                p.value = 0.;
                if arg.angle < -9.9 {
                    p.angle = rand.float(0., 360.);
                    p.value = 1.;
                }
                p.pos = [rand.float(at[0] - 16., at[0] + 16.), rand.float(at[1] - 16., at[1] + 16.)];
                // Add's value2 argument carries the swarm ID.
                p.hit = arg.value2 as i32;
                p.value2 = rand.float(-180., 180.);
                p.frame = rand.int(0, 2);
            }
            0xcd => {
                p.life = arg.value;
                p.frame = -arg.value2 as i32;
                speed = Some(rand.float(30., 60.));
                p.value = 0.2;
            }
            0xd4 | 0x114 => {
                p.life = 0.5;
                p.value = 1.;
            }
            0xd5 => {
                p.angle += rand.float(-20., 20.);
                speed = Some(rand.float(100., 300.));
                p.value2 = 0.1;
                p.life = 3.;
                // One channel stays full, the other two are random.
                let full = rand.int(0, 3);
                let [a, b] = [rand.int(0, 256), rand.int(0, 256)];
                p.frame = match full {
                    0 => (a << 24) | (b << 16) | 0xffff,
                    1 => (a << 24) | 0xff0000 | (b << 8) | 0xff,
                    _ => (0xffu32 << 24) as i32 | (a << 16) | (b << 8) | 0xff,
                };
            }
            0xd8 => {
                p.life = 0.4;
                p.value = 1.;
                p.vel = [rand.float(-20., 20.), -30.];
            }
            0xe4 => {
                p.life = 10.;
                p.value = 1.;
            }
            9 => {
                p.angle = rand.float(0., 360.);
                p.life = 0.5;
                p.value = 0.1;
                p.value2 = 1.;
                speed = Some(60.);
            }
            0xa | 0x34 | 0x3d | 0x3f | 0x67 | 0x6d | 0x6e | 0x8b | 0x81 | 0x83 | 0xf6 | 0xfb | 0x12a => {
                p.life = 0.2;
                p.value = arg.value / 32.;
                p.value2 = 1.;
                p.frame = rand.int(0, 4);
            }
            0xc0 | 0x14d => {
                p.life = 0.5;
                p.value = arg.value / 32.;
                p.value2 = 1.;
                if kind == 0xc0 {
                    p.frame = rand.int(0, 8);
                } else {
                    p.value *= rand.int(1, 4) as f32;
                }
            }
            // Both wait 100 ms, counted in `frame`.
            0x17c => {
                p.life = 0.2;
                p.value = arg.value / 32.;
                p.value2 = 1.;
                p.frame = 100;
            }
            0x17d => {
                p.life = 0.3;
                p.angle = rand.float(0., 360.);
                p.frame = 100;
            }
            0xfe => {
                p.life = 1.;
                p.value = 1.;
                p.value2 = 1.;
            }
            0xfc => {
                p.life = 0.3;
                p.angle = rand.float(0., 360.);
            }
            0x17b => p.life = 0.5,
            0x135 => {
                p.life = 2.;
                p.value = 1.;
                p.value2 = 2.;
                p.angle = 0.;
                let speed = rand.float(60., 200.);
                p.vel = direction(arg.angle).map(|v| v * speed);
            }
            3 | 0x152 => {
                p.angle = 0.;
                p.vel[1] = -20.;
                (p.life, p.value) = if arg.value == 1. { (2., 0.2) } else { (7.5, 0.75) };
            }
            8 => {
                p.life = 2.5;
                p.angle = 0.;
                p.value = if arg.value == 1. { 0.2 } else { 0.05 };
                // It sways about where it started.
                p.value2 = at[0];
                p.vel[0] = rand.float(-10., 10.);
            }
            0xc | 0x68 => {
                p.life = 0.25;
                p.value2 = 1.;
                p.value = if kind == 0xc { 0. } else { 1. };
                speed = Some(arg.value * 4.);
            }
            0x10 => {
                p.life = 0.1;
                p.value = 1.;
            }
            0x15 | 0x85 | 0xc9 => {
                p.life = 0.25;
                p.value2 = 1.;
                p.value = rand.float(0., 0.1);
                speed = Some(arg.value * 4.);
            }
            0x1e => {
                p.life = 0.5;
                p.value2 = 1.;
                speed = Some(arg.value * 4.);
            }
            0x1f | 0x17f => {
                p.life = 2.;
                p.value = 0.;
                p.value2 = 1.;
                p.vel = [rand.float(-2., 2.), -10.];
                p.frame = rand.int(0, 2);
            }
            0x35 | 0x3e => {
                p.life = 0.5;
                p.value = 1.;
                p.value2 = rand.float(0.4, 1.);
                if arg.value != 0. {
                    p.value2 += arg.value;
                    p.vel = direction(arg.angle).map(|v| v * 60.);
                }
                p.angle = rand.float(0., 360.);
            }
            0x40 | 0x69 | 0x79 | 0x7b | 0x8a | 0x9f | 0x10a => {
                p.life = 0.25;
                p.vel = direction(arg.angle).map(|v| v * arg.value * 4.);
                p.value = match kind {
                    0x69 => 0.2,
                    0x8a => 1.,
                    _ => 0.,
                };
                p.value2 = 1.;
                p.angle = rand.float(0., 360.);
            }
            0x47 | 0x143 => {
                p.angle = (arg.angle + rand.float(-5., 5.)).rem_euclid(360.);
                p.vel = sprayed(rand, Add { angle: p.angle, ..arg });
                p.value = 1.;
                p.value2 = 1.;
                p.life = 0.4;
            }
            0x144 => {
                p.life = arg.value;
                p.value = 1.;
                p.value2 = rand.float(-90., 90.);
                p.angle = rand.float(-90., 90.);
                p.vel = [rand.float(-20., 20.), rand.float(-150., -100.)];
            }
            0x4d => {
                p.life = 0.5;
                p.value = 1.;
                p.value2 = 1.;
            }
            // Its target comes in the angle and the value.
            0x54 => {
                p.life = 0.4;
                p.vel = [0., -200.];
                p.angle = 270.;
                p.value = arg.angle;
                p.value2 = arg.value;
                p.start[0] = 0.01;
            }
            0x56 => {
                p.value = 0.;
                p.frame = arg.value as i32;
                p.life = rand.float(0.25, 0.5);
            }
            0xa4 | 0xa6 | 0x153 => {
                p.life = 0.5;
                p.vel = direction(arg.angle).map(|v| v * 200.);
                p.angle = rand.float(0., 360.);
                p.value = arg.angle;
                p.value2 = arg.value;
                p.frame = [0x04ca_eeff, 0xed79_edffu32 as i32, 0x4061_f2ff][rand.int(0, 3) as usize];
            }
            0x70 | 0xca | 0x187..=0x189 => {
                p.vel = direction(arg.angle).map(|v| v * arg.value);
                p.angle = rand.float(0., 360.);
                p.value = 2.;
            }
            0x78 => {
                p.life = 0.5;
                p.vel = direction(arg.angle).map(|v| v * 40.);
                p.value = 1.;
                p.value2 = 1.;
                p.angle = rand.float(0., 360.);
            }
            0xcf => {
                p.life = 0.125;
                p.vel = direction(arg.angle).map(|v| v * arg.value * 8.);
                p.angle = 0.;
                (p.value, p.value2) = (at[0], at[1]);
            }
            0xd2 => {
                p.life = 0.5;
                p.vel = direction(arg.angle).map(|v| v * arg.value);
                p.angle = rand.float(0., 360.);
                p.value2 = rand.float(-1080., 1080.);
                p.value = 1.;
            }
            0xe2 => {
                p.life = 0.25;
                p.value = arg.value / 32.;
                p.value2 = 0.2;
                p.frame = rand.int(0, 15);
            }
            0xe5 => {
                p.life = 0.2;
                p.value = 1.;
                p.value2 = 1.;
            }
            0x12 | 0x66 => {
                p.angle = rand.float(0., 360.);
                p.life = 2.;
                p.value = 1.;
                p.frame = arg.value as i32;
                if p.frame == 0 {
                    p.vel = [rand.float(-10., 10.), rand.float(-10., 10.)];
                }
            }
            0x16 => {
                p.life = 3.;
                if rand.int(0, 2) == 1 {
                    p.kind = 0x17;
                }
                p.value = rand.float(0.8, 1.);
                p.angle = rand.float(-10., 10.);
                p.value2 = rand.float(-60., 60.);
                p.vel = [rand.float(-16., 16.), rand.float(-25., -15.)];
            }
            0x19 | 0x1a => {
                p.life = 0.5;
                p.value = 1.;
                p.value2 = 1.;
                p.vel[1] = if kind == 0x19 { 40. } else { 20. };
            }
            0x3b => {
                p.life = 2.;
                p.value = 0.5;
                p.value2 = 1.;
                p.vel = [rand.float(-10., 10.), rand.float(10., 20.)];
            }
            0x3c => {
                p.life = 0.25;
                p.value = 0.;
                p.value2 = 1.;
                speed = Some(arg.value * 4.);
            }
            0x46 => {
                p.life = arg.value2;
                p.value2 = arg.value2;
                p.frame = [0xff96, 0xff0096, 0xff000096u32 as i32, 0xffff96, 0xff00ff96u32 as i32, 0xffff0096u32 as i32]
                    [rand.int(0, 6) as usize];
                p.vel = [rand.float(-30., 30.), rand.float(-30., 30.)];
            }
            0x4f => {
                p.value = 0.5;
                p.vel[1] = 20.;
            }
            0x51 => {
                p.vel = direction(arg.angle).map(|v| v * 80.);
                p.angle = rand.float(0., 360.);
            }
            0x55 => {
                p.angle = rand.float(0., 360.);
                p.value = 0.5;
                p.value2 = 0.5;
                p.vel = [rand.float(-10., 10.), rand.float(-10., 10.)];
            }
            0x57 | 0x59 => {
                p.angle = if kind == 0x57 { arg.angle + 90. + rand.float(-5., 5.) } else { arg.angle - 90. };
                p.value = 1.;
                p.value2 = 1.;
                p.life = 0.4;
                p.vel = thrown(rand, arg);
            }
            0x63 => {
                p.angle = 0.;
                p.value = 1.;
                p.value2 = 2.;
                p.life = 2.;
                let speed = rand.float(60., 200.);
                p.vel = direction(arg.angle).map(|v| v * speed);
            }
            0x64 => {
                p.frame = rand.int(0, 2);
                p.value = 1.;
                p.value2 = 1.;
                speed = Some(arg.value);
            }
            0x6a => {
                p.life = 3.;
                p.value = 0.7;
                p.vel = [rand.float(-40., 40.), -20.];
            }
            0x73 | 0x80 => {
                p.value = 1.;
                p.life = 0.7;
                p.vel = thrown(rand, arg);
            }
            0x7a => {
                p.life = 0.25;
                p.vel = direction(arg.angle).map(|v| v * arg.value * 4.);
                p.value = 0.;
                p.value2 = 1.;
                p.angle = rand.float(0., 360.);
            }
            0x86 => {
                p.life = 0.25;
                p.value = 0.25;
                p.value2 = 1.;
                speed = Some(arg.value);
            }
            0x89 | 0x8f..=0x93 | 0x9b | 0x9c | 0xae | 0xb8 | 0xbb | 0xbc | 0xbe | 0xf | 0x9e | 0xa0 | 0xa1 | 0xaa
            | 0xc8 | 0xcb | 0xd1 | 0xd9 | 0xda | 0xf1 | 0xfa | 0x104 | 0x115..=0x117 | 0x122 | 0x12b | 0x158 | 0x16a
            | 0x170 => {
                p.frame = i32::from(matches!(kind, 0x9c | 0xbc));
                if kind == 0x12b {
                    p.value2 = rand.int(0, 3) as f32;
                }
                p.life = 0.25;
                p.value = 1.;
                p.vel = direction(arg.angle).map(|v| v * arg.value * 4.);
                if matches!(kind, 0x8f | 0x91..=0x93 | 0xb8 | 0xd1 | 0xd9) {
                    p.angle = rand.float(0., 360.);
                }
            }
            0xa3 | 0xaf => {
                p.value = 1.;
                p.value2 = 0.1;
                p.life = 0.25;
                speed = Some(arg.value * 4.);
            }
            0xa5 => {
                p.value = 0.1;
                p.value2 = 0.1;
                p.life = 0.4;
            }
            0xab..=0xad => {
                p.frame = arg.angle as i32;
                p.vel = [rand.float(-20., 20.), -50.];
                p.value2 = 1.;
                p.life = 2.;
            }
            0xb0 => {
                p.value = 0.;
                p.life = 0.5;
            }
            0xb1 | 0xb2 => {
                p.frame = rand.int(0, 2);
                p.value = 0.1;
                p.value2 = 0.01;
                p.start[0] = rand.float(0.01, 0.3);
                p.vel = [rand.float(-5., 5.), rand.float(-5., 5.)];
            }
            0xb3 => {
                p.value2 = 0.01;
                if arg.value == 0. {
                    p.pos[1] -= 32.;
                }
            }
            0xb4 | 0xe6 | 0xc7 => {
                p.value2 = 0.01;
                p.value = 0.;
                p.vel = [rand.float(-5., 5.), rand.float(-5., 5.)];
            }
            0xb5 => {
                p.value2 = 0.1;
                p.value = 1.;
            }
            0xb6 | 0xba => {
                p.life = 0.5;
                p.vel = direction(arg.angle).map(|v| v * arg.value * 2.);
                if kind == 0xba {
                    p.value = 0.01;
                    p.value2 = 0.01;
                    p.angle = rand.float(0., 360.);
                }
            }
            0xb7 => {
                let [a, r, g, b] = [(220, 256), (0, 128), (200, 255), (0, 128)].map(|(low, high)| rand.int(low, high));
                p.frame = (b << 24) | (g << 16) | (r << 8) | a;
                p.value = rand.float(2., 3.);
                let speed = rand.float(10., 100.);
                let turn = if arg.value == 1. { 0. } else { 180. + rand.float(-20., 20.) };
                p.vel = direction(arg.angle + turn).map(|v| v * speed);
            }
            0xb9 => {
                p.life = 0.5;
                p.value = 0.;
                p.value2 = 0.01;
            }
            0xbd | 0xd3 => {
                p.life = 0.5;
                p.frame = rand.int(0, 2);
            }
            0xc4 => p.life = 0.5,
            0xeb => {
                p.vel = direction(arg.angle).map(|v| v * 30.);
                p.angle = rand.float(0., 360.);
                p.value = 0.1;
                p.value2 = 1.;
            }
            _ => {}
        }
        if let Some(speed) = speed {
            p.vel = direction(p.angle).map(|v| v * speed);
        }
        match kind {
            0x25..=0x28 | 0x49 | 0x5c | 0xe3 => self.sound("audio/launch.wav", at),
            0x2a | 0x2d | 0xc3 | 0xe1 => self.sound("audio/splat.wav", at),
            0x6a if arg.value == 0. => self.sound("audio/skel.wav", at),
            0xbf | 0xd0 => self.sound("audio/mlaunch.wav", at),
            0xc6 => self.sound("audio/choir.wav", at),
            _ if self.music.len() < 64 => {
                if let Some(name) = instrument(kind) {
                    let pitch = note((at[1] / 32.) as i32, -arg.value as i32, kind == 0x4c);
                    self.music.push(format!("audio/notes/{name}_{pitch}.wav"));
                }
            }
            _ => {}
        }
        p
    }

    /// `ParticleSystem::MoveParticles`: a swarm takes its bees along.
    pub fn shift(&mut self, kind: i32, hit: i32, by: [f32; 2]) {
        for p in self.slots.iter_mut().flatten().filter(|p| p.kind == kind && p.hit == hit) {
            for i in 0..2 {
                p.pos[i] += by[i];
                p.start[i] += by[i];
            }
        }
    }

    pub fn tick(&mut self, dt: f32, scene: &Scene) {
        if !dt.is_finite() || dt <= 0. {
            return;
        }
        self.clock += f64::from(dt) * 1000.;
        self.camera = scene.camera;
        self.smells.clear();
        let moved = match (self.followed, scene.local) {
            (Some(from), Some(to)) => [to[0] - from[0], to[1] - from[1]],
            _ => [0.; 2],
        };
        self.followed = scene.local;
        for i in 0..self.slots.len() {
            let Some(mut p) = self.slots[i].take() else { continue };
            // 5.43 `avataRenderData`: these three stay with the local player, whoever caused them.
            if matches!(p.kind, 0x17b..=0x17d) {
                p.pos = [p.pos[0] + moved[0], p.pos[1] + moved[1]];
            }
            // New particles may take this slot's neighbours, never this one.
            let mut children = Vec::new();
            let alive = self.update(&mut p, dt, scene, &mut children);
            self.slots[i] = alive.then_some(p);
            for (kind, at, arg) in children {
                self.add(kind, at, arg);
            }
        }
    }

    fn update(
        &mut self,
        p: &mut Particle,
        dt: f32,
        scene: &Scene,
        children: &mut Vec<(i32, [f32; 2], Add)>,
    ) -> bool {
        let waits = match p.kind {
            0x14 => p.frame >= 1,
            0xd5 => p.value > 0.,
            0xcd => p.frame < 0, // the hit has not landed yet
            0x17c | 0x17d if p.frame > 0 => {
                p.frame -= (dt * 1000.) as i32;
                return true;
            }
            0x1e | 0xcf => p.frame == 1,
            kind => kind == 0x1c || crate::more_particles::waits(kind),
        };
        crate::more_particles::launch(p, scene);
        if !waits {
            for i in 0..2 {
                p.pos[i] += p.vel[i] * dt;
            }
        }
        p.life -= dt;
        if let Some(alive) = crate::punch_particles::update(p, dt, scene, &mut self.rand, &mut self.sounds) {
            return alive;
        }
        if let Some(alive) = crate::lightning_punch::update(p, dt, scene, &mut self.rand) {
            return alive;
        }
        if let Some(alive) = crate::thrown_items::update(p, dt, &mut self.rand) {
            return alive;
        }
        if let Some(alive) = crate::find_arrow::update(p, dt, &mut self.rand) {
            return alive;
        }
        if let Some(alive) = crate::small_details::update(p, dt, &mut self.rand) {
            return alive;
        }
        if let Some(alive) = crate::state_particles::update(p, dt) {
            return alive;
        }
        let (rand, sounds) = (&mut self.rand, &mut self.sounds);
        if let Some(alive) = crate::more_particles::update(p, dt, self.clock, scene, rand, sounds, children) {
            self.smell(p);
            return alive;
        }
        match p.kind {
            1 => p.angle = (p.angle + dt * 360.) % 360.,
            2 => {
                p.angle -= dt * 720.;
                p.value2 += 2. * dt * p.value;
            }
            7 => {
                p.angle = (p.angle + dt * p.value).rem_euclid(360.);
                p.vel = direction(p.angle).map(|v| v * 60.);
                p.value2 -= dt;
                if p.value2 <= 0.1 {
                    return false;
                }
            }
            0xb => {
                p.angle += dt * 360.;
                p.value -= dt * 6.;
                if p.value < 0. {
                    return false;
                }
            }
            0xd => {
                p.value += dt * 80.;
                let Some((centre, _)) = (scene.player)(p.value2 as i32) else { return false };
                let done = 1. - p.life * 0.5;
                p.angle = (p.angle + (done + 1.) * dt * 360.) % 360.;
                let radius = (0.5 - (done - 0.5).abs()) * 90.;
                let aim = direction(p.angle);
                p.pos = std::array::from_fn(|i| aim[i] * radius + centre[i] * done + (1. - done) * p.start[i]);
            }
            0x11 | 0xdc => {
                self.smell(p);
                p.value = pulse(1500., f64::from(p.life) * 1000.);
                if p.value == 0. {
                    p.value = 0.01;
                }
                p.value2 += dt;
            }
            0x14 => {
                if p.frame > 0 {
                    p.frame -= (dt * 1000.) as i32;
                    p.life += dt;
                    return true;
                }
                for v in &mut p.vel {
                    toward(v, 0., dt * 10.);
                }
                if p.life > 0.5 {
                    p.value = (p.value + dt).min(1.);
                    p.value2 += dt * 2.;
                } else {
                    p.value -= dt;
                    p.value2 -= dt;
                    if p.value < 0. {
                        return false;
                    }
                }
                p.angle += dt * 180.;
            }
            0x18 => {
                for v in &mut p.vel {
                    toward(v, 0., dt * 10.);
                }
                p.vel[1] += dt * 60.;
                p.value += self.rand.float(-100., 100.);
                p.angle = (p.angle + p.value * dt).rem_euclid(360.);
                p.value2 -= dt * 0.5;
                if p.value2 <= 0. {
                    return false;
                }
            }
            0x1b => {
                p.value2 -= dt * 0.25;
                p.vel[1] += dt * 200.;
                if p.value2 <= 0. {
                    return false;
                }
            }
            0x1c => {
                p.value2 -= dt * 0.5;
                if p.value2 < 0.2 {
                    return false;
                }
                p.pos[1] += dt * p.vel[1];
                p.angle = (p.angle + p.value * dt) % 360.;
                p.value += dt * 360.;
                p.pos[0] = p.vel[0] + direction(p.angle)[0] * (1. - p.value2) * 20.;
            }
            0x23 | 0xa7 => {
                p.vel[1] += dt * 120.;
                p.angle = p.vel[1].atan2(p.vel[0]).to_degrees();
            }
            0x25 | 0x49 | 0x5c | 0xe3 => {
                p.angle = p.vel[1].atan2(p.vel[0]).to_degrees();
                p.vel[1] += dt * 80.;
                if p.vel[1] > 0. {
                    self.burst(p, scene, children);
                    return false;
                }
            }
            0x29 => {
                p.angle = p.vel[1].atan2(p.vel[0]).to_degrees();
                p.vel[1] += dt * 80.;
                for v in &mut p.vel {
                    toward(v, 0., dt * 50.);
                }
                p.value = (p.value - dt * 0.5).max(0.);
                p.value2 -= dt * 0.5;
                if p.value2 <= 0. {
                    return false;
                }
            }
            0x2a | 0x2d | 0xc3 | 0xe1 if p.life < 5. => {
                p.value2 -= dt / 5.;
                p.value -= dt / 10.;
                if p.value <= 0. || p.value2 <= 0. {
                    return false;
                }
            }
            0x2b | 0x37 | 0x39 | 0x44 | 0x5e | 0xed | 0x8e | 0x12d | 0xf3 | 0x103 | 0x113 | 0x182 => {
                if matches!(p.kind, 0x39 | 0x44 | 0x8e | 0x12d) {
                    p.angle += dt * 720.;
                }
                p.value += dt * 5.;
                p.value2 -= dt * 2.5;
                if p.value2 < 0. {
                    return false;
                }
                if p.life < 0.2 {
                    p.vel = [0., -60.];
                }
            }
            0x2f => {
                p.value2 += if p.frame == 0 { -100. } else { 100. } * dt;
                p.vel = direction(p.value2).map(|v| v * p.value);
                p.angle += p.vel[0] * dt * 8.;
            }
            0x31 => {
                p.value += dt * 8.;
                if p.value > 0. && p.value < 5. {
                    p.value2 = (p.value2 + dt * 2.).min(1.);
                } else if p.value >= 5. {
                    p.value2 -= dt * 2.;
                    if p.value2 <= 0. {
                        return false;
                    }
                }
            }
            0x32 => {
                p.vel[1] -= dt * 5.;
                p.value = (p.value + dt * 2.).min(1.);
                if p.life >= 1. {
                    p.value2 = 0.;
                } else {
                    p.value2 += dt;
                    while p.value2 > 0.05 {
                        p.value2 -= 0.05;
                        let y = p.pos[1] + self.rand.float(-8., 8.);
                        let x = p.pos[0] + self.rand.float(-8., 8.);
                        children.push((2, [x, y], Add { value: 1., ..Add::default() }));
                    }
                }
            }
            0x41 => {
                p.angle += p.value2 * dt;
                p.value -= dt;
                p.vel[1] += dt * 60.;
                if p.value <= 0. {
                    return false;
                }
            }
            0x48 => {
                p.value += dt * 2.5;
                if p.life < 0.7 && p.value2 < 1. && p.frame >= 1 {
                    p.value2 = 2.;
                    let step = self.rand.float(15., 40.);
                    let aim = direction(p.angle);
                    let at = [p.pos[0] + aim[0] * step, p.pos[1] + aim[1] * step];
                    p.angle += self.rand.float(-20., 20.);
                    match self.rand.int(0, 5) {
                        0 => self.sound("audio/firework1.wav", at),
                        1 => self.sound("audio/firework2.wav", at),
                        _ => {}
                    }
                    children.push((0x48, at, Add { angle: p.angle, value: p.frame as f32 - 1., ..Add::default() }));
                }
            }
            0x5b => {
                p.value = (p.value + dt / 3.).min(1.);
                p.angle += p.value2 * dt;
                if p.angle < -90. {
                    p.angle = -90.;
                    p.value2 = p.value2.max(0.);
                }
                if p.angle > 90. {
                    p.angle = 90.;
                    p.value2 = p.value2.min(0.);
                }
                p.value2 += if p.angle >= 0. { -160. } else { 160. } * dt;
                p.value2 += self.rand.float(dt * -20., dt * 20.);
                let step = dt * scene.camera[0] * 0.5;
                if p.vel[0].abs() > 40. {
                    toward(&mut p.vel[0], 0., step);
                }
                if p.vel[1] < 0. {
                    toward(&mut p.vel[1], 0., step);
                }
                p.vel[0] += self.rand.float(dt * -30., dt * 30.);
                p.vel[1] += dt * 5.;
            }
            0x60 | 0x87 => {
                p.vel[1] += dt * 120.;
                p.value2 += dt;
                if p.value2 > 0.15 && p.life > 0.5 {
                    p.value2 -= 0.15;
                    children.push((0x14, p.pos, Add::default()));
                }
                p.angle += dt * 360.;
                p.value -= dt;
                if p.value <= 0. {
                    return false;
                }
            }
            0x6c => {
                if p.frame == 0 {
                    p.value += dt * 10.;
                    if p.value >= 2. {
                        p.value = 2.;
                        p.frame = 1;
                    }
                } else {
                    p.value -= dt;
                    if p.value <= 0. {
                        return false;
                    }
                }
                p.angle += dt * 720.;
            }
            0x75 | 0x76 => {
                let (grow, spin, end) = if p.hit == 1 { (2., 720., 0.5) } else { (0.5, 360., 2.) };
                if p.life <= end {
                    toward(&mut p.value, 0., dt * grow);
                    p.value2 = 0.;
                    p.angle -= dt * spin;
                    if p.value <= 0. {
                        return false;
                    }
                } else {
                    let full = p.value2;
                    toward(&mut p.value, full, dt * grow);
                    if p.value2 <= p.value {
                        for v in &mut p.vel {
                            toward(v, 0., dt * 200.);
                        }
                    } else {
                        p.angle += dt * spin;
                    }
                }
                p.angle = p.angle.rem_euclid(360.);
            }
            0x9a => {
                p.value += dt * 2.;
                p.value2 -= dt * 2.;
                if p.value2 <= 0. {
                    return false;
                }
            }
            0x7c => {
                p.vel[1] += dt * 120.;
                p.angle += p.value2 * dt;
                p.value -= dt;
                if p.value <= 0. {
                    return false;
                }
            }
            0x84 | 0x94 => {
                let Some((centre, left)) = (scene.player)(p.hit) else { return false };
                let side = if left { -1. } else { 1. };
                let [ahead, lift] = (scene.offset)(p.hit);
                p.pos = [centre[0] + side + side * ahead, centre[1] + 2. + lift];
                p.frame = i32::from(left);
                if p.value > 1. {
                    p.value -= dt * 20.;
                    p.value2 += dt * 5.;
                }
                if p.value < 1. {
                    p.value = 1.;
                    p.value2 = 1.;
                }
                p.value2 = p.value2.min(1.);
                if p.life < 1. {
                    p.value2 = p.life;
                }
            }
            0x4a | 0x4b | 0x4c | 0xe0 | 0x107 | 0x172 | 0x173 | 0x184 => {
                p.value -= dt;
                p.angle = (p.angle + dt * 0.5 * p.value2).rem_euclid(360.);
            }
            0x7f => {
                if p.life < 0.25 {
                    p.value -= dt * 4.;
                }
                if p.value <= 0. {
                    return false;
                }
            }
            0xbf | 0xd0 if p.frame == 2 => {
                // It hit something and flutters down.
                for v in &mut p.vel {
                    toward(v, 0., dt * 200.);
                }
                p.value -= dt * 0.25;
                if p.value <= 0. {
                    return false;
                }
            }
            0xbf | 0xd0 if (scene.solid)(p.pos) => {
                p.frame = 2;
                p.value = 1.;
                p.vel = p.vel.map(|v| -v / 10.);
                p.life = 4.;
                self.sound("audio/wood_damage.wav", p.pos);
            }
            0xbf | 0xd0 => glide(p, dt),
            0xc6 => {
                p.value += dt * 10.;
                p.value2 -= dt * 0.5;
                if p.value2 < 0.01 {
                    return false;
                }
            }
            0xce => {
                p.angle = (p.angle + dt * p.vel[0] * 10.).rem_euclid(360.);
                p.value -= dt * 0.5;
                if p.value <= 0. {
                    return false;
                }
                p.vel[1] += dt * 100.;
            }
            0xdb => {
                p.vel[1] += dt * 300.;
                toward(&mut p.vel[0], 0., dt * 30.);
                p.angle = p.vel[1].atan2(p.vel[0]).to_degrees();
            }
            0xc1 | 0xef => p.value2 = (p.value2 + dt * 2.).min(1.),
            0xc2 | 0xf0 => {
                let width: f32 = if p.kind == 0xc2 { 2. } else { 6.6 };
                p.value = (p.value + dt * 4.).min(1.);
                p.value2 = (width - 0.75) * p.life * 4. + 0.75;
            }
            0xc5 => {
                p.value = if p.life <= 0.5 { p.life * 2. } else { p.value + dt }.min(1.);
                p.vel = direction(p.angle).map(|v| v * 20.);
                p.angle = (p.angle + dt * p.value2).rem_euclid(360.);
                p.value2 = (p.value2 + self.rand.float(-dt * 180., dt * 180.)).clamp(-180., 180.);
                let gap = [p.start[0] - p.pos[0], p.start[1] - p.pos[1]];
                if gap[0].abs() + gap[1].abs() > 32. {
                    let home = gap[1].atan2(gap[0]).to_degrees().rem_euclid(360.);
                    crate::avatar_animation::approach_angle(&mut p.angle, home, dt * 1600.);
                }
                p.frame = 1 - p.frame;
            }
            0xcd => {
                if p.frame < 0 {
                    if p.life <= 0. {
                        p.frame = -p.frame;
                        p.life = 0.25;
                        self.sound("audio/slap.wav", p.pos);
                    }
                } else {
                    p.value = (p.value - dt * 0.8).max(0.);
                }
            }
            0xd4 | 0x114 => p.value -= dt * 2.,
            0xd5 => {
                if p.value > 0. {
                    p.value -= dt;
                    p.life += dt;
                } else {
                    p.value2 = (p.value2 + if p.life > 1. { dt } else { -dt }).min(1.);
                    p.vel[1] += dt * 150.;
                    toward(&mut p.vel[0], 0., dt * 100.);
                    if p.vel[1] > 0. {
                        crate::avatar_animation::approach_angle(&mut p.angle, 90., p.vel[1] * dt * 1.5);
                    }
                }
            }
            0xd8 => {
                p.value -= dt * 2.;
                p.vel[0] += self.rand.float(-30. * dt, 30. * dt);
            }
            9 => {
                p.angle = (p.angle - dt * 720.).rem_euclid(360.);
                p.value2 -= dt;
                p.vel = p.vel.map(|v| v * (1. - dt));
            }
            0xa | 0x34 | 0x3d | 0x3f | 0x67 | 0x6d | 0x6e | 0x8b | 0x81 | 0x83 | 0xf6 | 0xfb | 0x12a => {
                p.value2 -= dt * 5.;
                p.frame = self.rand.int(0, 4);
            }
            0x17c => p.value2 -= dt * 5.,
            // A transporter's beam shoots up, fades, and comes back.
            0xfe => {
                let far = (p.life - 0.5).abs() * 2.;
                let early = p.life > 0.5;
                p.value = if early { far * 3. } else { far };
                p.value2 = if early { 1. - far } else { (1. - far) * 0.8 + 0.2 };
            }
            0xc0 | 0x14d => {
                p.value2 -= dt * 2.;
                if p.kind == 0xc0 {
                    p.start[0] = (scene.hold)(p.hit).map_or(0., |h| f32::from(h.item));
                }
                if p.value2 < 0. {
                    return false;
                }
            }
            0xe5 => {
                p.value2 -= dt * 5.;
                // The bolt is as wide as this, new every frame.
                p.value = if p.value2 > 0.1 { self.rand.float(0.1, p.value2 * 2.) } else { 0.1 };
            }
            0xfc | 0x17b | 0x17d => {
                if p.kind != 0x17b {
                    p.angle += dt * 360.;
                }
                p.value -= dt * 6.;
                if p.value < 0. {
                    return false;
                }
            }
            0x15b => {
                p.value += dt * 5.;
                if p.life < 0.2 {
                    p.vel = [0., -60.];
                    p.value2 -= dt * 5.;
                    if p.value2 < 0. {
                        return false;
                    }
                }
            }
            0x135 => {
                if p.frame == 0 {
                    p.vel = p.vel.map(|v| v - v.clamp(-150. * dt, 150. * dt));
                    p.value2 -= dt;
                    if p.life < 1. {
                        p.frame = 1;
                    }
                } else {
                    p.vel[1] -= 150. * dt;
                    p.value -= dt;
                    p.value2 -= 0.5 * dt;
                }
            }
            3 | 0x152 => {
                p.value -= dt * 0.1;
                p.value2 = (p.value2 + dt) % 0.5;
                if p.value <= 0. {
                    return false;
                }
            }
            8 => {
                p.value += dt * 0.15;
                p.vel[1] -= dt * 20.;
                p.vel[0] += if p.value2 <= p.pos[0] { -dt * 12. } else { dt * 12. };
            }
            0xc => {
                p.value2 -= dt;
                if p.value2 < 0.1 {
                    return false;
                }
            }
            0x10 => p.value -= dt * 10.,
            0x68 => p.value -= dt * 2.,
            // The fire arrow leaves a trail.
            0xc9 => {
                p.value += dt;
                if p.value >= 0.1 {
                    p.value -= self.rand.float(0.01, 0.1);
                    children.push((2, p.pos, Add { value: 1., ..Add::default() }));
                }
            }
            0x1e if p.life <= 0.25 => {
                p.vel = [0.; 2];
                p.frame = 1;
                p.value2 -= dt * 4.;
                p.angle = self.rand.float(0., 360.);
            }
            0x1f | 0x17f => {
                p.value2 -= dt / 1.5;
                if p.value2 < 0.2 {
                    return false;
                }
                p.vel[0] += p.value * dt;
                p.vel[1] -= dt * 10.;
                p.value = (p.value + self.rand.float(-20., 20.) * dt).clamp(-20., 20.);
                p.frame = self.rand.int(0, 2);
            }
            0x35 | 0x3e => {
                p.angle += dt * 720.;
                p.value -= dt * 2.;
                p.value2 -= dt;
                p.vel[1] += dt * 60.;
                if p.value < 0. || p.value2 < 0. {
                    return false;
                }
            }
            0x40 | 0x9f => p.angle = (p.angle + if p.vel[0] > 0. { dt * 720. } else { -dt * 720. }).rem_euclid(360.),
            0x79 | 0x7b | 0x10a => {
                p.angle = (p.angle + if p.vel[0] > 0. { dt * 1440. } else { -dt * 1440. }).rem_euclid(360.);
            }
            0x69 => {
                p.angle += dt * 720.;
                p.value += dt * 2.;
                if p.life <= 0. {
                    children.push((3, p.pos, Add { value: 1., ..Add::default() }));
                }
            }
            0x8a => {
                p.angle += dt * 720.;
                p.value -= dt * 3.;
                if p.value < 0. {
                    return false;
                }
            }
            // Water and straw break up where they land.
            0x47 | 0x143 if p.life < 0.2 => {
                let (kind, arg) = if p.kind == 0x47 {
                    (0x23, Add { angle: self.rand.float(0., 360.), ..Add::default() })
                } else {
                    (0x144, Add { value: 1.5, ..Add::default() })
                };
                *p = self.init(kind, p.pos, arg);
            }
            0x144 => {
                p.angle += p.value2 * dt;
                if p.angle.abs() > 90. {
                    if p.angle * p.value2 > 0. {
                        p.value2 = 0.;
                    }
                    p.angle = p.angle.clamp(-90., 90.);
                }
                p.value2 += if p.angle < 0. { dt * 160. } else { -dt * 160. };
                p.value2 += self.rand.float(-dt * 20., dt * 20.);
                if p.vel[0].abs() > 40. {
                    toward(&mut p.vel[0], 0., dt * scene.camera[0] * 0.5);
                }
                if p.vel[1] < 0. {
                    toward(&mut p.vel[1], 0., dt * scene.camera[0] * 0.5);
                }
                p.vel[0] += self.rand.float(-dt * 30., dt * 30.);
                p.vel[1] += dt * 5.;
            }
            0x4d if p.life < 0.5 => {
                p.value2 -= dt * 2.;
                if p.value2 <= 0. {
                    return false;
                }
            }
            0x54 => {
                p.start[0] -= dt;
                if p.start[0] <= 0. {
                    p.start[0] += 0.05;
                    children.push((0x55, p.pos, Add::default()));
                }
                self.home(p, dt * 720.);
                if p.life < 0.1 {
                    p.pos = [p.value, p.value2];
                    self.sound("audio/boom.wav", p.pos);
                    for _ in 0..2 {
                        let angle = self.rand.float(0., 360.);
                        let at = self.spread(p.pos, 6., 6.);
                        children.push((0x56, at, Add { angle, value: 2., ..Add::default() }));
                    }
                    return false;
                }
            }
            // An explosion sets off the next one nearby.
            0x56 => {
                p.value += dt * 5.;
                if p.life < 0.2 && p.value2 < 1. && p.frame >= 1 {
                    p.value2 = 2.;
                    let step = self.rand.float(8., 20.);
                    let aim = direction(p.angle);
                    let at = [p.pos[0] + aim[0] * step, p.pos[1] + aim[1] * step];
                    p.angle += self.rand.float(-20., 20.);
                    match self.rand.int(0, 4) {
                        0 => self.sound("audio/firework1.wav", at),
                        1 => self.sound("audio/firework2.wav", at),
                        _ => {}
                    }
                    children.push((0x56, at, Add { angle: p.angle, value: (p.frame - 1) as f32, ..Add::default() }));
                }
            }
            0xa4 | 0xa6 | 0x153 => {
                self.home(p, dt * 540.);
                if p.life <= 0. {
                    match p.kind {
                        0xa6 => children.push((0x14, p.pos, Add { angle: p.angle, ..Add::default() })),
                        // The snake bites and stays for a moment.
                        0xa4 => {
                            let bite = [p.value, p.value2];
                            *p = self.init(0xa5, bite, Add { angle: p.angle, ..Add::default() });
                        }
                        _ => {}
                    }
                }
            }
            0x70 | 0xca | 0x187..=0x189 => {
                p.angle = (p.angle - dt * 720.).rem_euclid(360.);
                if p.life > 0.01 {
                    p.value = self.rand.float(0.01, p.life * 0.5);
                }
            }
            0x78 => {
                p.value -= dt * 2.;
                p.angle += dt * 360.;
            }
            0x9e | 0xcb | 0xda | 0x158 | 0x16a => {
                if p.kind != 0xda || p.frame == 0 {
                    let turn = if p.vel[0] < 0. { -1280. } else { 1280. };
                    p.angle = (p.angle + dt * turn).rem_euclid(360.);
                }
                if p.frame == 0 && p.life <= 0. && !matches!(p.kind, 0x158 | 0x16a) {
                    p.frame = 1;
                    // The wheel and the knife stick where they hit.
                    let keeps = if matches!(p.kind, 0xcb | 0xda) { 0. } else { 0.25 };
                    p.vel = p.vel.map(|v| v * keeps);
                    p.life = 1.;
                }
                if p.frame == 1 {
                    p.value -= dt * 2.;
                    if p.value <= 0. {
                        return false;
                    }
                }
            }
            0xcf => {
                let Some(hold) = (scene.hold)(p.hit) else { return false };
                (p.value, p.value2) = (hold.string[0], hold.string[1]);
                if p.frame == 0 {
                    if p.life <= 0. {
                        p.frame = 1;
                        p.life = 0.125;
                        p.start = p.pos;
                    }
                } else {
                    let Some((home, _)) = (scene.player)(p.hit) else { return false };
                    let back = (1. - p.life * 8.).clamp(0., 1.);
                    p.pos = std::array::from_fn(|i| home[i] * back + p.start[i] * (1. - back));
                }
            }
            0xd2 => {
                p.vel[1] += dt * 150.;
                p.angle += p.value2 * dt;
                p.value -= dt * 2.;
            }
            0xe2 => {
                let Some(hold) = (scene.hold)(p.hit) else { return false };
                p.pos = [hold.spot[0], hold.spot[1] + 2.];
                p.value2 = ((0.35 - p.life) * p.value / 0.35).max(0.25);
                p.start[0] = f32::from(hold.item);
                p.frame += 1;
            }
            0x12 | 0x66 => {
                p.angle = (p.angle - dt * 720.).rem_euclid(360.);
                if p.life > 0.02 {
                    p.value = self.rand.float(0.01, p.life * 0.5);
                }
                toward(&mut p.vel[0], 0., dt * 20.);
                if p.frame == 0 {
                    p.vel[1] -= dt * 30.;
                }
            }
            0x16 | 0x17 => {
                p.value -= dt / 3.;
                p.angle = (p.angle + dt * p.value2).rem_euclid(360.);
                if p.value <= 0. {
                    return false;
                }
            }
            0x19 | 0x1a => {
                p.value2 -= dt * 2.;
                if p.kind == 0x19 {
                    p.value -= dt * 2.;
                } else {
                    p.vel[1] += dt * 100.;
                }
                if p.value <= 0. || p.value2 <= 0. {
                    return false;
                }
            }
            0x3b => {
                p.value -= dt * 0.25;
                if p.value <= 0. {
                    return false;
                }
                p.angle += dt * 180.;
                for v in &mut p.vel {
                    *v += self.rand.float(-dt * 20., dt * 20.);
                }
            }
            0x3c => p.value2 -= dt,
            0x46 => {
                p.value2 -= dt;
                for v in &mut p.vel {
                    toward(v, 0., dt);
                }
            }
            0x4f => {
                p.value -= dt * 0.5;
                if p.value < 0. {
                    return false;
                }
            }
            0x51 => {
                p.angle += dt * 720.;
                p.vel[1] += dt * 160.;
            }
            0x55 => {
                p.angle = (p.angle + dt * 360.) % 360.;
                p.frame = (8 - (p.life * 8.) as i32).min(8);
                p.value2 -= dt * 0.5;
                p.value += dt * 0.5;
            }
            0x57 => {
                p.value -= dt * 2.;
                p.value2 -= dt * 2.5;
                if p.value2 < 0. {
                    return false;
                }
            }
            0x59 => {
                p.value += dt * 5.;
                if p.life < 0.2 {
                    let angle = self.rand.float(0., 360.);
                    children.push((0x57, p.pos, Add { angle, value: 30., ..Add::default() }));
                    return false;
                }
            }
            0x63 => {
                if p.frame == 0 {
                    for v in &mut p.vel {
                        toward(v, 0., dt * 150.);
                    }
                    if p.life < 1. {
                        p.frame = 1;
                    }
                    p.value2 -= dt;
                } else {
                    p.vel[1] -= dt * 150.;
                    p.value -= dt;
                    p.value2 -= dt * 0.5;
                }
            }
            0x64 => {
                p.frame = self.rand.int(0, 2);
                p.value -= dt;
            }
            0x6a => {
                p.vel[1] -= dt * 40.;
                p.value = p.life.min(0.7);
            }
            0x73 | 0x80 => {
                p.value -= dt * 5.;
                if p.life < 0.5 {
                    p.value = p.life;
                    if p.frame == 0 {
                        p.frame = 1;
                        p.angle = self.rand.float(0., 360.);
                        p.vel = direction(p.angle).map(|v| v * 60.);
                    }
                }
            }
            0x7a => {
                p.value = (p.value + dt * 2.).min(1.);
                let turn = if p.vel[0] <= 0. { -1440. } else { 1440. };
                p.angle = (p.angle + dt * turn).rem_euclid(360.);
            }
            0x86 => {
                p.value += dt * 16.;
                p.value2 -= dt * 4.;
            }
            // The pineapple and the slimes splash where they land.
            0x89 | 0x9b | 0x9c | 0x104 | 0x122 | 0x12b if p.life <= 0. => {
                let pineapple = p.kind == 0x89;
                p.kind = match p.kind {
                    0x89 => 0x8d,
                    0x9b | 0x9c => 0x9d,
                    kind => kind + 1,
                };
                p.life = 0.5;
                p.value = if pineapple { 0.5 } else { 1. };
                p.value2 = 1.;
                p.angle = self.rand.float(0., 360.);
                p.vel = [0., if pineapple { 0. } else { 20. }];
                self.sound("audio/splat.wav", p.pos);
            }
            0x8d | 0x9d | 0x105 | 0x123 | 0x12c => {
                p.value -= dt;
                p.value2 -= dt * 2.;
                if p.value <= 0. || p.value2 <= 0. {
                    return false;
                }
            }
            0x8f => {
                p.angle += dt * 720.;
                if p.life <= 0. {
                    for i in 0..3 {
                        let up = (self.rand.float(-80., 80.) + 270.) % 360.;
                        let angle = if i == 2 { self.rand.float(0., 360.) } else { up };
                        children.push((0x51, p.pos, Add { angle, value: 1., ..Add::default() }));
                    }
                }
            }
            // These bounce off what they hit. The World Lock only spins afterwards.
            0xd1 | 0xd9 if p.life <= 0. => {
                if p.kind == 0xd9 {
                    children.push((0x6c, p.pos, Add::default()));
                } else {
                    for _ in 0..5 {
                        let value = self.rand.float(20., 80.);
                        let angle = self.rand.float(0., 360.);
                        children.push((0xd2, p.pos, Add { angle, value, ..Add::default() }));
                    }
                }
            }
            0x90..=0x93 | 0xbe | 0xc8 | 0xd1 | 0xd9 | 0xf1 => {
                if !matches!(p.kind, 0x90 | 0xbe | 0xc8 | 0xf1) || p.frame == 1 {
                    let turn = if p.vel[0] >= 0. { 720. } else { -720. };
                    p.angle = (p.angle + dt * turn).rem_euclid(360.);
                }
                if p.frame == 0 {
                    if p.life <= 0. {
                        p.frame = 1;
                        p.life = 1.;
                        let back = self.rand.float(5., 150.);
                        p.vel = [if p.vel[0] <= 0. { back } else { -back }, self.rand.float(-150., 0.)];
                    }
                } else {
                    p.vel[1] += dt * 100.;
                    p.value -= dt;
                }
            }
            0xb8 => p.angle += dt * 720.,
            0xa3 => {
                p.value2 += dt * 2.;
                if p.frame == 0 && p.life <= 0. {
                    p.frame = 1;
                    p.vel = p.vel.map(|v| v * 0.25);
                    p.life = 1.;
                }
                if p.frame == 1 {
                    p.value -= dt * 2.;
                    if p.value <= 0. {
                        return false;
                    }
                }
            }
            0xa5 => {
                p.value = (p.value + dt * 2.).min(0.5);
                p.value2 = (p.value2 + if p.life <= 0.2 { -dt * 3. } else { dt * 3. }).min(1.);
                if p.value2 < 0. {
                    return false;
                }
            }
            0xab..=0xad => p.vel[1] += dt * 50.,
            0xaf => p.value -= dt,
            0xb0 => p.value = (p.value + dt * 720.) % 360.,
            0xb1 | 0xb2 => {
                p.value2 = faded(p.value2, p.life, dt);
                p.value -= dt;
                while p.value <= 0. {
                    p.frame = 1 - p.frame;
                    p.value += if p.kind == 0xb1 { 0.1 } else { self.rand.float(0.01, 0.1) };
                }
                if p.kind == 0xb2 {
                    p.start[0] += dt;
                }
            }
            0xb3 | 0xb4 | 0xe6 => {
                if p.kind == 0xb3 {
                    let end = p.start[1];
                    toward(&mut p.pos[1], end, dt * 100.);
                }
                p.value2 = faded(p.value2, p.life, dt);
            }
            0xb5 => {
                if p.value2 < 1. {
                    p.value2 += dt * 2.;
                }
                if p.life < 0.25 {
                    p.value -= dt * 4.;
                }
            }
            0xb6 => {
                p.value2 += dt;
                while p.value2 > 0.01 {
                    p.value2 -= 0.01;
                    let at = self.spread(p.pos, 10., 10.);
                    children.push((0xb7, at, Add { angle: p.angle, ..Add::default() }));
                }
                if p.life <= 0. {
                    for _ in 0..16 {
                        let angle = self.rand.float(0., 360.);
                        let at = self.spread(p.pos, 10., 10.);
                        children.push((0xb7, at, Add { angle, value: 1., ..Add::default() }));
                    }
                }
            }
            0xb7 => {
                p.value -= dt * 3.;
                if p.value <= 0. {
                    return false;
                }
            }
            0xb9 => {
                p.value += dt;
                while p.value > 0.1 {
                    p.value -= 0.1;
                    p.frame = 1 - p.frame;
                }
                p.value2 = (p.value2 + if p.life <= 0.25 { -dt * 4. } else { dt * 4. }).min(1.);
                if p.value2 <= 0. {
                    return false;
                }
            }
            0xba => {
                let rise = (p.life * std::f32::consts::TAU).sin();
                p.value = rise * 64.;
                p.value2 = rise.max(0.01);
                if p.life <= 0. {
                    children.push((0x61, p.pos, Add { value: 440., ..Add::default() }));
                }
                p.angle = (p.angle + if p.vel[0] > 0. { dt * 720. } else { -dt * 720. }).rem_euclid(360.);
            }
            0xbd | 0xd3 => {
                p.angle += dt * 180.;
                p.frame = self.rand.int(0, 2);
                p.value = self.rand.float(0., 360.);
            }
            0xc4 => {
                p.value2 += dt;
                while p.value2 >= 0.02 {
                    p.value2 -= 0.02;
                    let angle = p.angle + self.rand.float(-10., 10.);
                    children.push((0x44, p.pos, Add { angle, value: p.value, ..Add::default() }));
                }
            }
            0xc7 => {
                p.value = (p.value + if p.life <= 0.5 { -dt } else { dt }).min(1.);
                if p.value < 0. {
                    return false;
                }
            }
            0xeb => {
                p.vel[1] -= dt * 50.;
                p.value += dt * 1.5;
                p.value2 -= dt;
                p.angle += dt * 360.;
            }
            _ => {}
        }
        p.life > 0.
    }

    /// Turns towards the target in `value` and `value2`, fast enough to arrive as the life ends.
    fn home(&mut self, p: &mut Particle, turn: f32) {
        let gap = [p.value - p.pos[0], p.value2 - p.pos[1]];
        let aim = gap[1].atan2(gap[0]).to_degrees().rem_euclid(360.);
        crate::avatar_animation::approach_angle(&mut p.angle, aim, turn);
        if p.life > 0. {
            let speed = gap[0].hypot(gap[1]) / p.life;
            p.vel = direction(p.angle).map(|v| v * speed);
        }
    }

    /// What the rockets and leaf bombs leave at the top of their flight.
    fn burst(&mut self, p: &Particle, scene: &Scene, children: &mut Vec<(i32, [f32; 2], Add)>) {
        let boom = Add { value: 1., ..Add::default() };
        children.push((1, p.pos, boom));
        let rand = &mut self.rand;
        match p.kind {
            0x25 => {
                for (count, sign) in [(32, 1.), (16, -1.)] {
                    for _ in 0..count {
                        let frame = if p.frame == 3 { rand.int(0, 3) } else { p.frame };
                        let angle = rand.float(0., 360.);
                        // The original passes -0.0 for the first colour, which is not < 0.
                        children.push((0x29, p.pos, Add { angle, value: frame as f32 * sign, ..Add::default() }));
                    }
                }
                self.sound("audio/fire_pop.wav", p.pos);
            }
            0x49 => {
                for _ in 0..32 {
                    let angle = rand.float(0., 360.);
                    children.push((0x48, p.pos, Add { angle, value: 12., ..Add::default() }));
                    let value = rand.int(0, 3) as f32;
                    let angle = rand.float(0., 360.);
                    children.push((0x29, p.pos, Add { angle, value, ..Add::default() }));
                }
                for _ in 0..16 {
                    let angle = rand.float(0., 360.);
                    children.push((0x48, p.pos, Add { angle, value: 6., ..Add::default() }));
                }
                self.sound("audio/bigboom.wav", p.pos);
                self.flash = true;
            }
            _ => {
                let child = if p.kind == 0x5c { 0x5b } else { 0x87 };
                const COUNT: i32 = 64; // 10 + 54 * the screen factor (1 on a desktop)
                for i in 0..COUNT {
                    let value = rand.float(0., 4.) + 6.;
                    let angle = scene.camera[0] / (COUNT as f32 * 0.75) * (i - COUNT / 2) as f32;
                    children.push((child, p.pos, Add { angle, value, ..Add::default() }));
                }
                for _ in 0..4 {
                    let value = rand.float(0., 4.) + 6.;
                    children.push((child, p.pos, Add { value, ..Add::default() }));
                }
                self.sound("audio/fire_pop.wav", p.pos);
            }
        }
    }

    pub fn draw(
        &self,
        canvas: &mut Canvas,
        textures: &HashMap<String, TextureData>,
        camera: &Camera,
        items: &crate::items::ItemDatabase,
    ) {
        for p in self.iter() {
            if crate::punch_particles::draw(p, canvas, textures, camera)
                || crate::thrown_items::draw(p, canvas, textures, camera)
                || crate::lightning_punch::draw(p, canvas, textures, camera)
                || crate::find_arrow::draw(p, canvas, textures, camera)
                || crate::more_particles::draw(p, canvas, textures, camera, self.clock, items)
            {
                continue;
            }
            let Some(look) = self.look(p, items) else { continue };
            let item_sheet;
            let sheet = match look.sheet {
                Sheet::Main => SHEET,
                Sheet::Number(n) => {
                    item_sheet = format!("game/particles{n}.rttex");
                    &item_sheet
                }
                Sheet::Item(id) => {
                    let Some(item) = items.records.get(id as usize) else { continue };
                    item_sheet = format!("game/{}", String::from_utf8_lossy(&item.texture));
                    &item_sheet
                }
            };
            let Some(texture) = textures.get(sheet) else { continue };
            let mut look = look;
            let mut at = place(p);
            match p.kind {
                0xcf => {
                    let tie = [p.value, p.value2];
                    crate::pets::string(canvas, camera, p.pos, tie, 2, [235, 235, 235, 255]);
                }
                // From the top of the screen down to the target.
                0xe5 => {
                    let height = camera.project(p.pos)[1] / camera.zoom;
                    look.size[1] = height / 32.;
                    at[1] -= height * 0.5;
                }
                _ => {}
            }
            canvas.additive = look.additive;
            // The flames of the Hellfire Horns (not its three later colours) and the Trickster's shot.
            canvas.darkens = p.kind == 0x114 || p.kind == 0x113 && !look.additive;
            sprite(canvas, texture, camera, look.cell, at, look.size, look.tint, look.angle, look.flipped);
            (canvas.additive, canvas.darkens) = (false, false);
            // The tip of a whip cracks.
            if p.kind == 0xe2
                && p.life < 0.05
                && let Some(main) = textures.get(SHEET)
            {
                let aim = direction(p.angle);
                let tip = std::array::from_fn(|i| p.pos[i] + aim[i] * p.value2 * 32.);
                let cell = if p.start[0] == f32::from(CRACKER_WHIP) { [6, 13] } else { [13, 11] };
                sprite(canvas, main, camera, cell, tip, [1.; 2], [255; 4], p.angle, false);
            }
        }
    }

    /// The shadow pets (0x7f): the owner's net ID, the pet's position and its opacity. The pet
    /// itself is drawn there, facing and moving as it is now.
    pub fn shadows(&self) -> impl Iterator<Item = (i32, [f32; 2], f32)> {
        self.iter().filter(|p| p.kind == 0x7f && p.value > 0.).map(|p| (p.hit, p.pos, p.value.min(1.)))
    }

    fn look(&self, p: &Particle, items: &crate::items::ItemDatabase) -> Option<Look> {
        let frame = p.frame.max(0) as u32;
        let (cell, size, opacity, additive): ([u32; 2], f32, f32, bool) = match p.kind {
            1 => ([(8 - (p.life * 16.) as i32).clamp(0, 8) as u32, 0], p.value, 1., false),
            2 => ([10, 0], p.value2, p.life * 2., true),
            7 => ([15, 0], p.value2, p.life, false),
            0xb => ([3, 1], 1., p.value, true),
            0xd => ([15, 0], 1., p.life.min(2. - p.life) * 10., false),
            0x11 | 0xdc => ([4, 1], 1., p.life.min(0.7), false),
            0x4a | 0x4b | 0x4c | 0xe0 | 0x107 | 0x172 | 0x173 | 0x184 => ([10 + frame, 1], p.value, p.life * 0.5, false),
            // Drawn as a pet: see `shadows`.
            0x7f => return None,
            0xbf if p.frame == 2 => ([6, 10], 1., p.value, false),
            0xbf => ([5, 10], 1., 1., false),
            0xd0 if p.frame == 2 => ([3, 11], 1., p.value, false),
            0xd0 => ([1 + (self.clock / 50.) as u32 % 2, 11], 1., 1., false),
            0xc6 => ([4, 7], p.value, p.value2, true),
            0xce => ([0, 11], p.value, 1., false),
            0xdb => ([11 + frame, 8], 1., 1., false),
            0x14 => ([8, 1], p.value2, p.value, false),
            0x18 => ([12 + frame, 1], p.value2, 1., false),
            0x1b => ([2, 2], p.value2, 1., false),
            0x1c => ([4, 2], p.value2 * 0.5, (2.5 - p.life) * 0.5, true),
            0x23 => ([7, 2], p.life, p.life, false),
            0x25 | 0x29 => ([8 + frame, 2], p.value, p.value2, true),
            0x2a | 0xe1 | 0xeb => {
                ([12, 2], p.value, if p.kind == 0xeb { p.value2 * 200. / 255. } else { p.value2 }, false)
            }
            0xc3 => ([12, 2], p.value, p.value2, true),
            0x2b => ([13, 2], p.value, p.value2, true),
            0x2d => ([14, 2], p.value, p.value2, false),
            0x2f => ([15, 2], 4. - p.life, p.life / 4., true),
            0x31 => ([0, 3], p.value, p.value2, true),
            0x32 => ([2, 3], p.value, 1., false),
            0x41 => ([6, 4], p.value, p.life * 2., false),
            0x48 => ([8, 4], p.value, p.life * 2., true),
            0x49 => ([8, 4], p.value, 1., true),
            0x5b => ([1 + frame % 4, 5], p.value, p.life, false),
            0x60 => ([7 + frame, 5], p.value, 1., false),
            0x6c => ([8, 3], p.value, 1., false),
            0x75 => ([6, 6], p.value, 1., false),
            0x76 => ([7, 6], p.value, 1., false),
            0x7c => ([11, 6], p.value, 1., false),
            0x9a => ([14, 5], p.value, p.value2, false),
            0x84 => ([3, 7], p.value, p.value2, true),
            0x94 => ([1, 8], p.value, p.value2, true),
            0x87 => ([9, 7], p.value, 1., false),
            0xa7 => ([10, 9], p.life, p.life, false),
            0xc1 | 0xef => ([2 + frame, 6], p.life * 2., p.value2, false),
            0xc2 | 0xf0 => ([7, 9], p.value2, p.value, false),
            0xc5 => ([9 + frame, 10], p.value, 1., false),
            0xcd if p.frame > 0 => ([7 + frame, 2], p.value, 1., true),
            0xd4 => ([0, 2], p.value, p.value, false),
            0xd5 if p.value <= 0. => ([6, 11], p.value2, 1., false),
            0xd8 => ([2, 8], p.value, 1., false),
            0xe4 => ([7 + u32::from(pulse(100., self.clock) > 0.), 7], p.value, 1., true),
            0x114 => ([8, 14], p.value, p.value, false),
            9 => ([1, 1], p.value2, 1., false),
            0xa => ([2, 1], p.value, p.value2, true),
            0x12 => ([1, 1], p.value, 1., true),
            0x16 | 0x17 => ([p.kind as u32 - 12, 1], p.value, p.value, false),
            0x19 => ([0, 2], p.value2, p.value, false),
            0x1a => ([1, 2], p.value2, 1., false),
            0x34 => ([6, 3], p.value, p.value2, true),
            0x37 => ([10, 3], p.value, p.value2, true),
            0x39 => ([8, 1], p.value, p.value2, true),
            0x3b => ([15, 3], p.value, p.value2.min(1.), false),
            0x3c if p.value2 >= 0.1 => ([1, 4], p.value2, 1., false),
            0x3d => ([4, 4], p.value, p.value2, false),
            0x3f => ([6, 2], p.value, p.value2, false),
            0x44 => ([12 + frame, 1], p.value, p.value2, false),
            0x46 => ([7, 4], p.value2, 150. / 255., false),
            0x4f => ([7, 3], 1., p.value, false),
            0x51 => ([11, 4], p.life * 0.5, 1., false),
            0x55 => ([frame, 0], p.value, p.value2, false),
            0x57 | 0x59 => ([13, 2], p.value, p.value2, true),
            0x5e => ([6, 5], p.value, p.value2, true),
            0x63 => ([10, 5], p.value2, p.value, false),
            0x64 => ([12, 5], p.value, 1., false),
            0x66 => ([7, 3], p.value, 1., true),
            0x67 => ([13, 5], p.value, p.value2, false),
            0x6a => ([14, 5], 1., p.value, false),
            0x6d => ([1, 6], p.value, p.value2, true),
            0x6e => ([0, 6], p.value, p.value2, true),
            0x73 => ([5, 6], p.value, 1., false),
            0x7a => ([9, 6], 1., p.value, true),
            0x80 => ([0, 7], p.value, 1., false),
            0x86 => ([5, 7], p.value, p.value2, true),
            0x89 => ([9, 7], 0.25, 1., false),
            0x8b => ([10, 7], p.value, p.value2, true),
            0x8d => ([12, 2], p.value, p.value2, false),
            0x8f => ([12, 21], 0.3, 1., false),
            0x93 => ([15, 7], 1., p.value, false),
            0x9b | 0x9c | 0xbb | 0xbc => ([11 + frame, 8], 1., 1., false),
            0x9d => ([13 + frame, 8], p.value, p.value2, false),
            0xa3 => ([7, 9], p.value2, p.value, false),
            0xa5 => ([9, 9], p.value, p.value2, true),
            0xae => ([12, 4], p.value, p.value, false),
            0xaf => ([12, 9], p.value, 1., false),
            0xb0 => ([1, 9], 1., 1., false),
            0xb1 => ([13 + frame, 9], 1., p.value2, false),
            0xb2 => ([frame, 10], p.start[0], p.value2, true),
            0xb3 => ([4, 13], 1., p.value2, false),
            0xb4 => ([15, 9], 1., p.value2, false),
            0xe6 => ([28, 6], 1., p.value2, false),
            0xb7 => ([2, 10], p.value, (p.frame & 0xff) as f32 / 255., true),
            0xb8 => ([3, 10], p.value, 1., false),
            0xb9 => ([7 + frame, 7], 1.5, p.value2, true),
            0xba => ([4, 10], p.value2, 1., false),
            0xbd => ([13, 2], 0.5, 1., true),
            0xbe => ([0, 12], 0.25, p.value, false),
            0xc7 => ([11, 10], 1., p.value, false),
            0xd3 => ([7, 3], 1., 1., true),
            0xed => ([0, 4], p.value, p.value2, true),
            0x135 => ([15, 1], p.value2, p.value, false),
            0x152 => ([7 + u32::from(p.value2 > 0.25), 5], 1., p.value, false),
            3 => ([11 + u32::from(p.value2 > 0.25), 0], 1., p.value, false),
            8 => ([0, 1], p.value, if p.life < 0.3 { p.life * 0.33 } else { 1. }, false),
            0xc => ([15, 0], p.value2, 1., false),
            0xf => ([5, 1], 1., 1., false),
            0x10 => ([6, 1], 1., p.value, false),
            0x15 => ([9, 1], 1., 1., false),
            0x1e if p.frame == 0 => ([3, 2], 1., 1., false),
            0x1e => ([1, 1], p.value2, 1., false),
            0x1f => ([4, 2], p.value2 * 0.5, (2.5 - p.life) * 0.5, true),
            0x35 => ([7, 3], p.value2, p.value, true),
            0x3e => ([7, 3], p.value2, p.value, false),
            0x40 => ([5, 4], 1., 1., false),
            0x47 => ([7, 2], 1., 1., false),
            0x4d => ([9, 4], p.value, p.value2, true),
            0x54 => ([15, 4], 1., 1., false),
            0x56 => ([8, 4], p.value, p.life * 4., true),
            0x68 => ([13, 2], p.value, 1., false),
            0x69 => ([10, 0], p.value, 1., true),
            0x70 => ([2, 6], p.value, 1., true),
            0x78 => ([15, 3], p.value, p.value2, false),
            0x79 => ([8, 6], 1., 1., false),
            0x7b => ([10, 6], 1., 1., false),
            0x81 => ([1, 7], p.value, p.value2, false),
            0x83 => ([2, 7], p.value, p.value2, true),
            0x85 => ([6, 7], 1., 1., true),
            0x8a => ([8, 3], p.value, 1., false),
            0x8e => ([9, 7], p.value, p.value2, false),
            0x90..=0x92 => ([p.kind as u32 - 0x84, 7], 1., p.value, false),
            0x9e => ([5, 9], 1., p.value, false),
            0x9f => ([15, 8], 1., 1., false),
            0xa0 | 0xa1 => ([6, 9], 1., 1., false),
            0xa4 => ([8, 9], 1. - p.life, 0.5, false),
            0xa6 => ([6, 4], 1. - p.life, 1., false),
            0xaa => ([11, 9], 1., 1., false),
            0xc0 => ([7 + u32::from((2..6).contains(&p.frame)), 10], p.value, p.value2, true),
            0xc8 => ([3, 1], 1., p.value, false),
            0xc9 => ([12, 10], 1., 1., false),
            0xca => ([15, 10], p.value, 1., true),
            0xcb => ([6, 1], 1., p.value, false),
            // Two frames, 100 ms each.
            0xcf => ([1 + (self.clock as u32 / 100 & 1), 2], 1., 1., false),
            0xd1 | 0xd2 => ([p.kind as u32 - 0xcd, 11], 1., p.value, false),
            0xd9 => ([7, 11], 1., p.value, false),
            0xda => ([8, 11], 1., p.value, false),
            0xe2 => {
                let second = u32::from(p.frame % 15 >= 7);
                let cracker = p.start[0] == f32::from(CRACKER_WHIP);
                (if cracker { [6 + second, 0] } else { [11 + second, 11] }, p.value2, 1., cracker)
            }
            0xe5 => ([10, 11], p.value, p.value2, true),
            0xf1 => ([3, 4], 1., p.value, false),
            0xf3 => ([5, 1], p.value, p.value2, false),
            0xf6 => ([8 + (frame & 1), 1], p.value, p.value2, true),
            0xfa => ([0, 2], 1., 1., true),
            0xfb => ([14, 1], p.value, p.value2, true),
            0xfc => ([15, 1], 1., p.value, true),
            0xfe => ([2, 3], p.value, p.value2, true),
            0x103 => ([13, 2], p.value, p.value2, true),
            0x104 => ([7, 5], 1., 1., false),
            0x105 => ([8, 5], p.value, p.value2, false),
            0x10a => ([8, 9], 1., 1., false),
            0x113 => {
                let plain = p.frame == 0x1f46;
                let column = match p.frame {
                    0x1f48 => 2,
                    0x1f4a => 1,
                    0x1f4c => 3,
                    _ => 0,
                };
                ([column, 14], p.value, if plain { p.value2 * 0.7 } else { p.value2 }, !plain)
            }
            0x115 => ([9, 14], 1., 1., false),
            0x116 => ([11, 14], 1., 1., false),
            0x117 | 0x170 => ([10, 14], 1., 1., false),
            0x122 => ([11, 15], 1., 1., false),
            0x123 | 0x12c => ([1, 15], p.value, p.value2, false),
            0x12a => ([1, 0], p.value, p.value2, true),
            0x12b => ([12 + p.value2 as u32, 1], 1., 1., false),
            0x12d => ([15, 0], p.value, p.value2, false),
            0x143 => ([13, 3], 1., 1., false),
            0x144 => ([13, 3], p.value, p.life, false),
            0x14d => ([0, 5], p.value, p.value2, true),
            0x153 => ([10, 5], 1. - p.life, 1., false),
            0x158 => ([10, 7], 1., p.value, false),
            0x15b => ([13 + frame, 10], p.value, p.value2, false),
            0x16a => ([14, 11], 1., p.value, false),
            0x17b => ([8, 3], 1., p.value, true),
            0x17c if p.frame <= 0 => ([2, 1], p.value, p.value2, true),
            0x17d if p.frame <= 0 => ([9, 3], 1., p.value, true),
            0x17f => ([13 + frame, 15], 1., 1., false),
            0x182 => ([6, 4], p.value, p.value2, false),
            0x187 | 0x188 => ([14, 0], p.value, 1., true),
            0x189 => ([13, 0], p.value, 1., true),
            0x5c | 0xe3 => {
                let &(_, _, cell) = BOMB_CELLS.iter().find(|b| b.0 == p.kind)?;
                (cell, p.value, 1., false)
            }
            _ => return None,
        };
        let mut look = Look {
            sheet: match p.kind {
                0xe4 | 0x114 | 0xf3 | 0xf6 | 0xfa..=0xfc | 0xfe | 0x104 | 0x105 | 0x10a | 0x113 | 0x115..=0x117 | 0x122
                | 0x123 | 0x12c | 0x170 => Sheet::Number(2),
                0x12a | 0x12b | 0x12d | 0x135 | 0x143 | 0x144 | 0x14d | 0x152 | 0x153 | 0x158 | 0x15b | 0x16a
                | 0x17f => Sheet::Number(4),
                0x17b | 0x17d => Sheet::Number(5),
                0x182 => Sheet::Number(6),
                0x187..=0x189 => Sheet::Number(8),
                0xe2 if p.start[0] == f32::from(CRACKER_WHIP) => Sheet::Number(2),
                0xc8 => Sheet::Item(0x101e),
                0xcb => Sheet::Item(0x104a),
                0xcf => Sheet::Item(0x10b6),
                0xf1 => Sheet::Item(0x17de),
                0x5c => Sheet::Item(BOMB_CELLS[0].1),
                0xe3 => Sheet::Item(BOMB_CELLS[1].1),
                0x4f => Sheet::Item(0x106),
                0x8f => Sheet::Item(2),
                0xb3 => Sheet::Item(0x3e2),
                0xbe => Sheet::Item(0xf2),
                0xe6 => Sheet::Item(0x4d6),
                _ => Sheet::Main,
            },
            cell,
            size: [size; 2],
            tint: [255, 255, 255, alpha(opacity)],
            angle: p.angle,
            flipped: false,
            additive,
        };
        let rgb = match p.kind {
            0x60 => {
                let seed = items.records.get(p.hit as usize)?;
                let colour = if p.start[0] == 1. { seed.seed_overlay_color } else { seed.seed_color };
                let [r, g, b, _] = crate::tile_visuals::item_color(colour);
                Some([r, g, b])
            }
            0x75 | 0xd5 | 0x46 | 0xb7 => Some(unpack(p.frame)),
            0x55 => Some([128; 3]),
            0xbe | 0xa0 => Some([0, 255, 0]),
            0xa1 => Some([150; 3]),
            0x3e => Some([0; 3]),
            0xa6 => Some(unpack(p.frame)),
            0xc0 if p.start[0] == f32::from(DOOM_CANNON) => Some([200, 255, 64]),
            0x17f if p.frame == 0 => Some([0, 128, 255]),
            // CalculateRainbowShift(400).
            0x103 => {
                let clock = std::time::Duration::from_millis(self.clock as u64 * 2);
                let [r, g, b, _] = crate::tile_visuals::rainbow_color(0, 0, clock);
                Some([r, g, b])
            }
            0xa7 => Some(unpack(p.value2 as i64 as u32 as i32)),
            0xc3 => Some([40, 255, 255]),
            0xe1 => Some([100, 255, 100]),
            0x4a | 0x184 => Some([0; 3]),
            0x4b => Some([0, 255, 0]),
            0xe0 | 0x107 => Some([255, 255, 0]),
            0x172 | 0x173 => Some(if p.hit == 1 { [255, 0, 255] } else { [0, 255, 255] }),
            _ => None,
        };
        if let Some([r, g, b]) = rgb {
            look.tint = [r, g, b, look.tint[3]];
        }
        match p.kind {
            0xd => look.angle -= 90.,
            0x11 | 0xdc => {
                look.size = [p.value.abs(), p.value2];
                look.flipped = p.value < 0.;
                look.angle = 0.;
            }
            // The coin turns: its width swings through zero.
            0x1b => {
                let mut turn = pulse(300., self.clock) + p.value + 1.;
                if turn > 2. {
                    turn -= 1.;
                }
                look.size[0] = turn * 0.5 * p.value2;
                look.flipped = look.size[0] < 0.;
                look.size[0] = look.size[0].abs();
                look.angle = 0.;
            }
            0x31 => {
                if p.value <= 0. {
                    return None;
                }
                look.size[0] = ((10. - p.value) / 3.).clamp(0.01, 1.);
            }
            0x32 => {
                let sway = pulse(600., self.clock) * 0.07;
                look.size = if p.value >= 1. { [1. + sway, 1. - sway] } else { [p.value; 2] };
                look.angle = pulse(1000., self.clock) * 6.;
            }
            0x84 | 0x94 | 0xc1 | 0xef | 0xc6 => {
                look.angle = 0.;
                look.flipped = matches!(p.kind, 0x84 | 0x94) && p.frame == 1;
            }
            0xc2 | 0xf0 => look.angle = 270.,
            // Upside down, which is a mirror image turned by half a circle.
            0xbf | 0xce | 0xd0 if p.frame != 0 => {
                look.angle += 180.;
                look.flipped = true;
            }
            0xc5 => {
                look.angle = 0.;
                look.flipped = p.vel[0] < 0.;
            }
            0x9a => {
                look.angle -= 90.;
                look.flipped = p.vel[0] < 0.;
            }
            0xd4 | 0x114 | 0xbe => look.angle += 90.,
            // Beams are as long as their target is far.
            kind if BEAMS.contains(&kind) => {
                look.size[1] = match kind {
                    0x3f | 0x67 => p.value2,
                    0x83 => 2.,
                    _ => 1.,
                };
                look.flipped = matches!(kind, 0x34 | 0x3d | 0x8b | 0x81 | 0x12a | 0xc0) && p.frame & 1 == 0;
                if kind == 0xf6 {
                    look.size[0] = p.value.max(0.5);
                }
            }
            0x3c | 0x89 | 0xc | 0xf | 0x10 | 0x68 | 0xaa => look.angle -= 90.,
            0x1e if p.frame == 0 => look.angle -= 90.,
            0xe2 => look.size[1] = 1.,
            0xfe => look.size[0] = 1.,
            0xa6 => look.angle += (self.clock % 360.) as f32,
            0x64 => look.flipped = p.frame == 1,
            0x6a => {
                look.angle = 0.;
                look.flipped = p.vel[0] < 0.;
            }
            0x86 => look.size[1] = p.value * 0.5 + 0.5,
            0x93 => look.flipped = p.vel[0] < 0.,
            0xb9 => {
                // 1.4 to 1.6, new every frame.
                let shake = |seed: f64| pulse(37. + seed, self.clock) * 0.1 + 1.5;
                look.size = [shake(0.), shake(11.)];
                look.angle = 0.;
            }
            0xbd => {
                look.angle = 0.;
                look.flipped = p.frame == 0;
            }
            0xd3 => look.angle = p.value,
            0x4f | 0xb0..=0xb4 | 0xba | 0xc7 | 0xe6 | 0x1f | 0x17f | 0x4d | 0x56 | 0x8e | 0x12d | 0xe5 => look.angle = 0.,
            _ => {}
        }
        Some(look)
    }
}

/// Where a particle is drawn, which for some is not where it is.
fn place(p: &Particle) -> [f32; 2] {
    let along = |angle: f32, far: f32| {
        let aim = direction(angle);
        [p.pos[0] + aim[0] * far, p.pos[1] + aim[1] * far]
    };
    match p.kind {
        // Both reach out from their start.
        kind if BEAMS.contains(&kind) => along(p.angle, p.value * 16.),
        0xae => along(p.angle, p.value * 16.),
        0xe2 => along(p.angle, p.value2 * 16.),
        0xfe => [p.pos[0], p.pos[1] - p.value * 16.],
        0x9f => {
            let lift = p.vel[0].abs() / 20. * (p.life * std::f32::consts::PI * 4.).sin();
            [p.pos[0], p.pos[1] - lift]
        }
        0xb0 => [p.pos[0] + direction(p.value)[0] * 16., p.pos[1]],
        0xb3 => [p.pos[0], p.pos[1] - 16.],
        0xba => [p.pos[0], p.pos[1] - p.value],
        0xbd | 0xd3 => along(p.angle, 16.),
        _ => p.pos,
    }
}

enum Sheet {
    Main,
    /// `particlesN.rttex`.
    Number(u8),
    Item(u16),
}
struct Look {
    sheet: Sheet,
    cell: [u32; 2],
    size: [f32; 2],
    tint: [u8; 4],
    angle: f32,
    flipped: bool,
    additive: bool,
}

/// `WorldCamera::RenderWithCameraAnim` for a 32 px cell, centred on a world position.
#[allow(clippy::too_many_arguments)]
pub fn sprite(
    canvas: &mut Canvas,
    texture: &TextureData,
    camera: &Camera,
    cell: [u32; 2],
    at: [f32; 2],
    scale: [f32; 2],
    tint: [u8; 4],
    angle: f32,
    flipped: bool,
) {
    let centre = camera.project(at);
    let [w, h] = scale.map(|s| s * 32. * camera.zoom);
    if w <= 0. || h <= 0. || tint[3] == 0 {
        return;
    }
    canvas.blit_rotated(
        texture,
        Rect { x: cell[0] as f32 * 32., y: cell[1] as f32 * 32., w: 32., h: 32. },
        Rect { x: centre[0] - w * 0.5, y: centre[1] - h * 0.5, w, h },
        tint,
        flipped,
        angle,
        centre,
    );
}

#[cfg(test)]
#[path = "particle_tests.rs"]
mod tests;
