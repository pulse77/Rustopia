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
const SHEET2: &str = "game/particles2.rttex";
const LIMIT: usize = 512;

/// The item sheets the two leaf bombs are drawn from: (type, item, cell).
const BOMB_CELLS: [(i32, u16, [u32; 2]); 2] = [(0x5c, 0x722, [7, 5]), (0xe3, 0xaae, [9, 2])];
/// Textures these particles need beside the main sheet.
pub const ASSETS: [&str; 1] = [SHEET2];
pub const ITEMS: [u16; 2] = [0x722, 0xaae];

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
    priority: u8,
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
    /// Width and height of the camera in world pixels.
    pub camera: [f32; 2],

}

#[derive(Clone, Debug)]
pub struct Particles {
    slots: Vec<Option<Particle>>,
    rand: Rand,
    pub sounds: Vec<(&'static str, [f32; 2])>,
    /// Milliseconds, for the sine pulses.
    clock: f64,
    /// The camera size of the last update.
    camera: [f32; 2],
}
impl Default for Particles {
    fn default() -> Self {
        Self { slots: Vec::new(), rand: Rand::default(), sounds: Vec::new(), clock: 0., camera: [1024., 768.] }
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
fn pulse(period: f64, ms: f64) -> f32 {
    ((ms % period) / period * std::f64::consts::TAU).sin() as f32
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
    0xc1, 0xc2, 0xc3, 0xc5, 0xcd, 0xd4, 0xd5, 0xd8, 0xe1, 0xe3, 0xe4, 0xeb, 0x114,
];

impl Particles {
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
            _ if SINGLE.contains(&kind) => self.single(kind, at, arg),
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
            0x11 => {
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
            0x2b => {
                let aim = direction(arg.angle + rand.float(-5., 5.));
                let push = if arg.value == -1. { 0. } else { arg.value / 0.2 };
                p.vel = aim.map(|v| rand.float(-20., 20.) + v * push);
                p.angle = 0.;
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
            0xc1 => {
                // The dot starts up to 96 px above and is sucked back down.
                p.frame = rand.int(0, 2);
                p.life = 0.5;
                let distance = rand.float(32., 96.);
                let width = distance * 64. / 96.;
                p.pos = [at[0] + rand.float(-width * 0.5, width * 0.5), at[1] - distance];
                let gap = [at[0] - p.pos[0], at[1] - p.pos[1]];
                p.angle = gap[1].atan2(gap[0]).to_degrees();
                p.vel = gap.map(|v| v / p.life);
                p.value = gap[0].hypot(gap[1]);
                p.value2 = 0.1;
            }
            0xc2 => {
                p.life = 0.25;
                p.value = 0.1;
                p.value2 = 2.;
                p.pos[1] -= 96.;
                p.vel[1] = 384.;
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
        for i in 0..self.slots.len() {
            let Some(mut p) = self.slots[i].take() else { continue };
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
            kind => kind == 0x1c,
        };
        if !waits {
            for i in 0..2 {
                p.pos[i] += p.vel[i] * dt;
            }
        }
        p.life -= dt;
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
            0x11 => {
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
            0x2b => {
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
                p.pos = [centre[0] + if left { -1. } else { 1. }, centre[1] + 2.];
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
            0xc1 => p.value2 = (p.value2 + dt * 2.).min(1.),
            0xc2 => {
                p.value = (p.value + dt * 4.).min(1.);
                p.value2 = 1.25 * p.life * 4. + 0.75;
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
            let Some(look) = self.look(p, items) else { continue };
            let item_sheet;
            let sheet = match look.sheet {
                Sheet::Main => SHEET,
                Sheet::Second => SHEET2,
                Sheet::Item(id) => {
                    let Some(item) = items.records.get(id as usize) else { continue };
                    item_sheet = format!("game/{}", String::from_utf8_lossy(&item.texture));
                    &item_sheet
                }
            };
            let Some(texture) = textures.get(sheet) else { continue };
            canvas.additive = look.additive;
            sprite(canvas, texture, camera, look.cell, p.pos, look.size, look.tint, look.angle, look.flipped);
            canvas.additive = false;
        }
    }

    fn look(&self, p: &Particle, items: &crate::items::ItemDatabase) -> Option<Look> {
        let frame = p.frame.max(0) as u32;
        let (cell, size, opacity, additive): ([u32; 2], f32, f32, bool) = match p.kind {
            1 => ([(8 - (p.life * 16.) as i32).clamp(0, 8) as u32, 0], p.value, 1., false),
            2 => ([0, 10], p.value2, p.life * 2., true),
            7 => ([15, 0], p.value2, p.life, false),
            0xb => ([3, 1], 1., p.value, true),
            0xd => ([15, 0], 1., p.life.min(2. - p.life) * 10., false),
            0x11 => ([4, 1], 1., p.life.min(0.7), false),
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
            0xc1 => ([2 + frame, 6], p.life * 2., p.value2, false),
            0xc2 => ([7, 9], p.value2, p.value, false),
            0xc5 => ([9 + frame, 10], p.value, 1., false),
            0xcd if p.frame > 0 => ([7 + frame, 2], p.value, 1., true),
            0xd4 => ([0, 2], p.value, p.value, false),
            0xd5 if p.value <= 0. => ([6, 11], p.value2, 1., false),
            0xd8 => ([2, 8], p.value, 1., false),
            0xe4 => ([7 + u32::from(pulse(100., self.clock) > 0.), 7], p.value, 1., true),
            0x114 => ([8, 14], p.value, p.value, false),
            0x5c | 0xe3 => {
                let &(_, _, cell) = BOMB_CELLS.iter().find(|b| b.0 == p.kind)?;
                (cell, p.value, 1., false)
            }
            _ => return None,
        };
        let mut look = Look {
            sheet: match p.kind {
                0xe4 | 0x114 => Sheet::Second,
                0x5c => Sheet::Item(BOMB_CELLS[0].1),
                0xe3 => Sheet::Item(BOMB_CELLS[1].1),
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
            0x75 | 0xd5 => Some(unpack(p.frame)),
            0xa7 => Some(unpack(p.value2 as i64 as u32 as i32)),
            0xc3 => Some([40, 255, 255]),
            0xe1 => Some([100, 255, 100]),
            _ => None,
        };
        if let Some([r, g, b]) = rgb {
            look.tint = [r, g, b, look.tint[3]];
        }
        match p.kind {
            0xd => look.angle -= 90.,
            0x11 => {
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
            0x84 | 0x94 | 0xc1 => {
                look.angle = 0.;
                look.flipped = matches!(p.kind, 0x84 | 0x94) && p.frame == 1;
            }
            0xc2 => look.angle = 270.,
            0xc5 => {
                look.angle = 0.;
                look.flipped = p.vel[0] < 0.;
            }
            0x9a => {
                look.angle -= 90.;
                look.flipped = p.vel[0] < 0.;
            }
            0xd4 | 0x114 => look.angle += 90.,
            _ => {}
        }
        Some(look)
    }
}

enum Sheet {
    Main,
    Second,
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
