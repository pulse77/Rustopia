// SPDX-License-Identifier: MIT
//! The particles that worn items give off all the time or while the wearer moves: smoke from
//! pipes, sparkles from capes and rings, flames from crowns, dust behind cars. The ones that
//! belong to jumps, wings and jetpacks are in `clothing::effects`.
//!
//! 5.63 `AvatarRenderData::AddClothingParticles` 1403a90f0, its `_Check` functions and the
//! overrides of the clothing classes. Items, kinds, places, rates and conditions were recorded by
//! running that code for every wearable item. So were the kinds drawn here (`Particle::Init`
//! 1408416b0, `Update` 140858220, `Render` 1408467a0). What was only read in the 5.43 client says so.
use crate::{
    assets::TextureData,
    avatar::{Camera, Player},
    clothing::effects::{Motion, Spawn},
    emotes::Rand,
    particles::{self, Add},
    render::Canvas,
};
use std::{collections::HashMap, f32::consts::TAU};

const HAT: usize = 0;
const SHIRT: usize = 1;
const PANTS: usize = 2;
const SHOES: usize = 3;
const FACE: usize = 4;
const HAND: usize = 5;
const BACK: usize = 6;
const HAIR: usize = 7;
const CHEST: usize = 8;

/// The person wearing the clothes, as far as their particles need to know.
#[derive(Clone, Copy, Debug, Default)]
pub struct Wearer {
    pub worn: [u16; 9],
    pub motion: Motion,
    /// The middle of the bottom edge of the box, and the box.
    pub feet: [f32; 2],
    pub size: [f32; 2],
    /// The back and the front arm, in degrees.
    pub arms: [f32; 2],
    /// The middle of the pet, when there is one.
    pub pet: Option<[f32; 2]>,
    /// How fast a pet goes that flies after its wearer by itself.
    pub pet_speed: [f32; 2],
    pub net_id: i32,
}
impl Wearer {
    pub fn of(player: &Player) -> Self {
        let ([x, y], size) = (player.position, player.size);
        let shift = crate::clothing::look_changes::particle_offset(player, [0.; 2]);
        Self {
            worn: player.looks(),
            motion: Motion::of(player),
            feet: [x + size[0] * 0.5 + shift[0], y + size[1] + shift[1]],
            size,
            arms: player.pose.angles,
            pet: (player.pet.item != 0).then(|| player.pet.centre()),
            pet_speed: player.pet.vel,
            net_id: player.net_id,
        }
    }
    fn dir(&self) -> f32 {
        if self.motion.left { -1. } else { 1. }
    }
    /// `GetHandSpot` 1403bb750: down the front arm, then forward from the fist.
    pub fn hand(&self, forward: f32) -> [f32; 2] {
        let dir = self.dir();
        let shoulder = [self.feet[0] - 7. * dir, self.feet[1] - 12.];
        let down = dir * self.arms[1] + 90.;
        along(along(shoulder, down, 6.), down - 90. * dir, 4. + forward)
    }
}

fn along(at: [f32; 2], degrees: f32, by: f32) -> [f32; 2] {
    let (sin, cos) = degrees.to_radians().sin_cos();
    [at[0] + cos * by, at[1] + sin * by]
}

/// How often a rule is tried.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Every {
    /// Each update, taken as 60 a second.
    Frame,
    Fast,
    Slow,
    TwoSeconds,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum When {
    Always,
    /// Not as a ghost.
    Solid,
    Moving,
    MovingSolid,
    /// Moving sideways.
    Rolling,
    RollingSolid,
    /// Moving sideways on the ground.
    Walking,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Turn {
    To(f32),
    Between(f32, f32),
    /// Away from where the wearer looks.
    Behind,
}
/// A place beside the wearer. `Ahead` is mirrored when they look left.
#[derive(Clone, Copy, Debug, PartialEq)]
enum X {
    Ahead(f32, f32),
    Fixed(f32, f32),
}
use {Every::*, Turn::*, When::*, X::*};

/// The item whose seed colours the foam behind Neptune's Chariot.
const FOAM_SEED: i32 = 0x1390;

struct Rule {
    slot: usize,
    items: &'static [u16],
    every: Every,
    when: When,
    /// One try in this many.
    odds: i32,
    kind: i32,
    x: X,
    /// Above the feet, so negative.
    y: [f32; 2],
    turn: Turn,
    value: f32,
    value2: f32,
}
#[allow(clippy::too_many_arguments)]
const fn rule(
    slot: usize,
    items: &'static [u16],
    every: Every,
    when: When,
    odds: i32,
    kind: i32,
    x: X,
    y: [f32; 2],
    turn: Turn,
    value: [f32; 2],
) -> Rule {
    Rule { slot, items, every, when, odds, kind, x, y, turn, value: value[0], value2: value[1] }
}

const NONE: [f32; 2] = [0.; 2];
const ONE: [f32; 2] = [1., 0.];
const UP: Turn = To(0.);
const MID: X = Fixed(0., 0.);
/// Everything that is one particle at a place that does not depend on more than the wearer's box.
/// The numbers are for the avatar's box of 20 by 30.
const RULES: &[Rule] = &[
    // `FlyingPairsRenderObject`: the Diamond shield sparkles on both sides.
    // Smoke.
    rule(FACE, &[470], Slow, Always, 1, 0x11, Ahead(-4., -4.), [-20.; 2], UP, NONE),
    rule(FACE, &[792, 2406, 8720], TwoSeconds, Always, 1, 0x11, Ahead(13., 13.), [-23.; 2], UP, NONE),
    rule(HAT, &[9608], Slow, Always, 1, 0x11, Fixed(-15., 15.), [-43.; 2], UP, NONE),
    rule(HAT, &[9608], Frame, Walking, 1, 0x174, Ahead(-18., -18.), [-38.; 2], Behind, [1., 1.]),
    rule(FACE, &[3076], Fast, Always, 8, 0x14, Ahead(-10., -10.), [-46.; 2], Between(260., 280.), NONE),
    rule(SHOES, &[2220], Slow, Moving, 1, 0x14, Ahead(-14., -14.), [-8.; 2], To(270.), NONE),
    rule(SHOES, &[2220], TwoSeconds, Always, 1, 0x14, Ahead(-14., -14.), [-8.; 2], To(270.), NONE),
    rule(SHOES, &[4262], Slow, Moving, 1, 0x14, Ahead(6., 6.), [-14.; 2], To(270.), NONE),
    // Music, confetti, bubbles.
    rule(HAT, &[710], Slow, Always, 1, 0x18, Fixed(-10., 10.), [-40.; 2], UP, ONE),
    rule(SHOES, &[4662], Slow, Moving, 1, 0x18, MID, [0.; 2], UP, NONE),
    rule(HAIR, &[1518], TwoSeconds, Always, 1, 8, Ahead(5., 5.), [-22.; 2], UP, NONE),
    rule(FACE, &[4260], Slow, Always, 1, 0x75, Fixed(-16., 16.), [-31., 1.], UP, [0., 1.]),
    rule(HAT, &[3462], TwoSeconds, Always, 1, 0x41, MID, [-46.; 2], UP, NONE),
    rule(HAIR, &[1186], Slow, Always, 1, 0x1f, Fixed(-13., 13.), [-30., -24.], UP, ONE),
    rule(CHEST, &[8924], Frame, Moving, 3, 0x5b, MID, [-32., 0.], UP, [2., 0.]),
    // Flames.
    rule(SHIRT, &[814], Slow, Always, 1, 0x1c, Fixed(-10., 10.), [-14.; 2], UP, ONE),
    rule(HAT, &[1442], Fast, Always, 1, 0x3a, Fixed(-8., 8.), [-38., -26.], To(270.), [30., 0.]),
    rule(HAT, &[2486], Fast, Always, 1, 0x57, MID, [-47.; 2], To(270.), [10., 0.]),
    rule(SHOES, &[1176], Fast, Moving, 1, 0x2b, Ahead(-8., -8.), [0.; 2], UP, [-1., 0.]),
    rule(SHOES, &[1176], Fast, Moving, 1, 0x2b, Ahead(5., 5.), [0.; 2], UP, [-1., 0.]),
    rule(SHOES, &[2214, 2868, 3118], Fast, MovingSolid, 3, 0x5d, Ahead(-8., -8.), [0.; 2], UP, NONE),
    rule(SHOES, &[2214, 2868, 3118], Fast, MovingSolid, 3, 0x5d, Ahead(5., 5.), [0.; 2], UP, NONE),
    rule(HAND, &[7940], Fast, Solid, 1, 0x110, Fixed(-13., -5.), [-2.; 2], UP, ONE),
    rule(HAND, &[7940], Fast, Solid, 1, 0x110, Fixed(5., 13.), [-2.; 2], UP, ONE),
    // Frost, sparkles and stars.
    rule(HAIR, &[1444], Slow, Always, 1, 0x3b, Fixed(-8., 8.), [-38., -30.], UP, NONE),
    rule(SHOES, &[760], Fast, MovingSolid, 1, 0x19, MID, [0.; 2], UP, ONE),
    rule(SHOES, &[1496], Fast, Always, 4, 0x19, Fixed(-8., -8.), [0.; 2], UP, ONE),
    rule(SHOES, &[1496], Fast, Always, 4, 0x19, Fixed(8., 8.), [0.; 2], UP, ONE),
    rule(SHOES, &[1740], Fast, Always, 3, 0x50, Fixed(-8., -8.), [0.; 2], UP, NONE),
    rule(SHOES, &[1740], Fast, Always, 3, 0x50, Fixed(8., 8.), [0.; 2], UP, NONE),
    rule(SHOES, &[1822, 1978], Slow, Moving, 2, 0x12, Ahead(-8., -8.), [0.; 2], UP, NONE),
    rule(SHOES, &[1822, 1978], Slow, Moving, 2, 0x12, Ahead(5., 5.), [0.; 2], UP, NONE),
    rule(PANTS, &[1944], TwoSeconds, Always, 1, 0x66, Fixed(-6., 6.), [-8.; 2], UP, NONE),
    rule(BACK, &[1958], Fast, Solid, 8, 0x66, Fixed(-20., 20.), [-20., -10.], UP, ONE),
    rule(BACK, &[3144, 7502], Slow, Always, 1, 0x66, Ahead(-10., 0.), [-15., 0.], UP, ONE),
    rule(SHOES, &[4536], Slow, Rolling, 1, 0x66, Ahead(-10., 0.), [-15., 0.], UP, ONE),
    rule(HAT, &[4626], Fast, Always, 4, 0xdf, Fixed(-14., 14.), [-43., -35.], UP, NONE),
    rule(BACK, &[10168], Slow, Always, 1, 0x12, Fixed(-30., -10.), [-25., -10.], UP, NONE),
    rule(BACK, &[10168], Slow, Always, 1, 0x12, Fixed(10., 30.), [-25., -10.], UP, NONE),
    rule(BACK, &[13418], Slow, Always, 1, 0x12, Fixed(-36., -16.), [-25., -10.], UP, NONE),
    rule(BACK, &[13418], Slow, Always, 1, 0x12, Fixed(16., 36.), [-25., -10.], UP, NONE),
    // Hearts, rainbows and leaves.
    rule(SHIRT, &[4518], Fast, MovingSolid, 1, 6, Fixed(-10., 10.), [-30., 0.], UP, NONE),
    rule(BACK, &[1672], Fast, MovingSolid, 1, 0x46, Fixed(-10., 10.), [-30., 0.], UP, [0., 1.]),
    rule(SHOES, &[3074], Slow, Always, 1, 0x98, Fixed(-14., 14.), [0.; 2], Between(0., 360.), NONE),
    // What a ride or a pair of shoes throws up.
    rule(SHOES, &[2048], Fast, Always, 1, 0x70, Ahead(4., 14.), [-6., 1.], Behind, [30., 0.]),
    rule(SHOES, &[2064], Fast, Always, 1, 0x71, Ahead(4., 14.), [-6., 1.], Behind, [30., 0.]),
    rule(SHOES, &[2216], Fast, Always, 2, 0x74, MID, [-10.; 2], UP, ONE),
    rule(SHOES, &[8370], Frame, Walking, 1, 0x126, Ahead(-15., -15.), [0.; 2], Behind, [1., 1.]),
    rule(SHOES, &[8512], Frame, Walking, 1, 0x128, Ahead(-15., -15.), [0.; 2], Behind, [1., 1.]),
    rule(SHOES, &[11012], Fast, Walking, 1, 0xe8, Ahead(-15., -15.), [0.; 2], Behind, [1., 1.]),
    rule(SHOES, CARS, Fast, MovingSolid, 1, 0x14, Ahead(-10., -10.), [0.; 2], Behind, NONE),
    // `RidingToiletRenderObject::AddClothingParticles`, 5.43 14076ebd0: to the left either way.
    rule(SHOES, &[13684], Fast, MovingSolid, 1, 0x14, Ahead(-10., -10.), [0.; 2], Between(180., 180.), NONE),
];

/// `GetCarItemTypes` 14065df90 with the two items added and the ones left out at 1403b04f2,
/// the Enchanted Broomstick among them.
const CARS: &[u16] = &[
    0x2fe, 0x382, 0x4f8, 0x4fa, 0x62e, 0x726, 0x79e, 0x7ae, 0x8ac, 0x8b6, 0x950, 0x95a, 0xbfc, 0x1048, 0x1214, 0x126a,
    0x1354, 0x137e, 0x139e, 0x145c, 0x152e, 0x17e0, 0x18e8, 0x1b46, 0x1c80, 0x1c82, 0x1cd8, 0x1ee4, 0x1f0e, 0x1f52,
    0x22f8, 0x22fc, 0x22fe, 0x234a, 0x24d2, 0x24e2, 0x25b2, 0x2908,
    // Classes that are cars (5.63 slot 0x230) and smoke (0x2b8).
    11306, 11308, 13258, 13260,
];
/// Sparkles around the pet: slot, item, kind.
const PET_SPARKS: &[(usize, u16, i32)] = &[
    (HAND, 2450, 0x4e),
    (HAND, 7574, 0x12),
    (HAND, 7760, 0x6b),
    (HAND, 7998, 0x66),
    (CHEST, 9048, 0x14c),
    (HAND, 10600, 0x12),
    (HAND, 10602, 0x12),
    (HAND, 10604, 0x12),
    (HAND, 10606, 0x12),
    (HAND, 10608, 0x12),
    (HAND, 10610, 0x12),
    (HAND, 10612, 0x12),
    (HAND, 10614, 0x12),
    (HAND, 11620, 0x12),
    (HAND, 13064, 0x12),
    (HAND, 14188, 0x12),
    (HAND, 15148, 0x12),
];

/// Seconds between the ticks of `Every`, and of the Snorkel's bubbles (5.43).
const PERIODS: [f32; 5] = [1. / 60., 0.1, 0.3, 2., 0.8];
const MAX_SPAWNS: usize = 64;

/// The timers of one player's clothes.
#[derive(Clone, Debug, Default)]
pub struct Gear {
    clocks: [f32; 5],
    seconds: f64,
    /// Seconds without any movement.
    idle: f32,
    pet: Option<[f32; 2]>,
    rand: Rand,
    spawns: Vec<Spawn>,
}
impl Gear {
    /// The particles asked for since the last call.
    pub fn take(&mut self) -> Vec<Spawn> {
        std::mem::take(&mut self.spawns)
    }
    pub(crate) fn put(&mut self, kind: i32, at: [f32; 2], angle: f32, value: f32, value2: f32, hit: i32) {
        if self.spawns.len() < MAX_SPAWNS {
            self.spawns.push(Spawn { kind, at, add: Add { angle, value, value2, hit } });
        }
    }
    fn near(&mut self, at: [f32; 2], reach: f32) -> [f32; 2] {
        [at[0] + self.rand.float(-reach, reach), at[1] + self.rand.float(-reach, reach)]
    }
    fn chance(&mut self, odds: i32) -> bool {
        odds <= 1 || self.rand.int(0, odds) == 0
    }
    /// A sine wave with the given period in seconds.
    fn wave(&self, period: f64) -> f32 {
        ((self.seconds / period).fract() as f32 * TAU).sin()
    }

    pub fn update(&mut self, w: &Wearer, dt: f32) {
        let dt = if dt.is_finite() { dt.clamp(0., 0.25) } else { 0. };
        self.seconds += f64::from(dt);
        // Frames add up; a longer timer ticks once however long the frame was.
        self.clocks[0] += dt;
        let frames = (self.clocks[0] / PERIODS[0]) as i32;
        self.clocks[0] -= frames as f32 * PERIODS[0];
        let mut ticks = [false; 5];
        for i in 1..5 {
            self.clocks[i] += dt;
            ticks[i] = self.clocks[i] >= PERIODS[i];
            self.clocks[i] %= PERIODS[i];
        }
        self.idle = if w.motion.velocity == [0.; 2] { (self.idle + dt).min(3600.) } else { 0. };
        let pet_speed = match (self.pet, w.pet) {
            (Some(old), Some(new)) if dt > 0. => (new[0] - old[0]) / dt,
            _ => 0.,
        };
        self.pet = w.pet;
        let m = w.motion;
        let numbers = [w.feet, w.size, w.arms, m.velocity, w.pet.unwrap_or_default()];
        if m.hidden || !numbers.iter().flatten().all(|v| v.is_finite()) {
            return;
        }
        for rule in RULES {
            let times = match rule.every {
                Frame => frames,
                Fast => i32::from(ticks[1]),
                Slow => i32::from(ticks[2]),
                TwoSeconds => i32::from(ticks[3]),
            };
            // 7384 over the trousers 3464 is no car.
            let off = !rule.items.contains(&w.worn[rule.slot])
                || !holds(rule.when, m)
                || rule.kind == 0x14 && w.worn[SHOES] == 0x1cd8 && w.worn[PANTS] == 0xd88;
            for _ in 0..if off { 0 } else { times } {
                // These two miss one tick in three.
                let skip = rule.kind == 0x57 && self.rand.int(0, 3) == 0;
                if !skip && self.chance(rule.odds) {
                    self.follow(rule, w);
                }
            }
        }
        for _ in 0..frames {
            self.each_frame(w);
        }
        if ticks[1] {
            self.fast(w, pet_speed);
        }
        if ticks[2] {
            self.slow(w);
        }
        if ticks[3] {
            if matches!(w.worn[HAND], 1438 | 4956) {
                let at = self.near(w.hand(4.), 6.);
                self.put(0x12, at, 0., 0., 0., 0);
            }
            if w.worn[FACE] == 576 {
                let at = [w.feet[0] + 5. * w.dir(), w.feet[1] - 20.];
                self.put(0x14, at, if m.left { 180. } else { 0. }, 0., 0., 0);
            }
        }
        // Snorkel, 5.43 only.
        if ticks[4] && w.worn[FACE] == 288 {
            self.put(8, [w.feet[0] + 14. * w.dir(), w.feet[1] - 34.], 0., 0., 0., 0);
        }
    }

    fn follow(&mut self, rule: &Rule, w: &Wearer) {
        let x = match rule.x {
            Ahead(a, b) => w.dir() * self.rand.float(a, b),
            Fixed(a, b) => self.rand.float(a, b),
        };
        let y = self.rand.float(rule.y[0], rule.y[1]);
        let angle = match rule.turn {
            To(angle) => angle,
            Between(a, b) => self.rand.float(a, b),
            Behind => behind(w),
        };
        self.put(rule.kind, [w.feet[0] + x, w.feet[1] + y], angle, rule.value, rule.value2, if rule.kind == 0xe8 { FOAM_SEED } else { 0 });
    }

    fn each_frame(&mut self, w: &Wearer) {
        let ([x, y], dir) = (w.feet, w.dir());
        let left = f32::from(u8::from(w.motion.left));
        if w.worn[HAND] == 6756 {
            let at = self.near(w.hand(5.), 2.);
            self.put(0x100, at, 270., 0., 0., 0x14);
        }
        // Legendary Comet Hair: a tail of eight points, and now and then a small star.
        if w.worn[HAIR] == 8306 {
            for i in 0..8 {
                if self.chance(60) {
                    self.put(0x11a, [x + (i as f32 * 4. - 18.) * dir, y - 34.], 180., 0., left, 0);
                }
            }
            for (value, right) in [(1., 15.), (2., 5.)] {
                if self.chance(150) {
                    self.put(0x11a, [x - 16. * dir + right, y - 36.], 180., value, left, 0);
                }
            }
        }
        if w.worn[BACK] == 7682 && self.chance(20) {
            for side in [-23., 23.] {
                self.put(0x66, [x + side, y - 16.], 0., 0., 0., 0);
            }
        }
        if w.worn[BACK] == 10168 && !w.motion.on_ground && self.chance(4) {
            for side in [-1., 1.] {
                let out = self.rand.float(25., 36.);
                self.put(0x12, [x + side * out, y], 0., 0., 0., 0);
            }
        }
    }

    fn fast(&mut self, w: &Wearer, pet_speed: f32) {
        let ([x, y], dir, m) = (w.feet, w.dir(), w.motion);
        let [vx, vy] = m.velocity;
        // Bubbles from the shell, and from the pet of 8614.
        if w.worn[HAT] == 574 {
            self.bubble([x, y - 38.], vx);
        }
        if let Some(pet) = w.pet.filter(|_| w.worn[CHEST] == 0x21a6) {
            let at = self.near(pet, 10.);
            self.bubble(at, pet_speed);
        }
        let orbs = match w.worn[BACK] {
            820 => Some((0x20, -26.)),
            1934 => Some((0x62, -26.)),
            7670 => Some((0x16, -40.)),
            _ => None,
        };
        if let Some((kind, height)) = orbs {
            let (sway, bob) = (self.wave(1.8) * 2., self.wave(1.) * 4.);
            for side in [-20., 15.] {
                if self.chance(4) {
                    let at = [x + side + sway + self.rand.float(-4., 4.), y + height + bob];
                    self.put(kind, at, 0., 1., 0., 0);
                }
            }
        }
        match w.worn[HAND] {
            1836 if self.chance(2) => {
                let at = self.near(w.hand(5.), 2.);
                self.put(0x5d, at, 270., 0., 0., 0x14);
            }
            3578 => {
                let ([hx, hy], angle) = (w.hand(11.), self.rand.float(0., 360.));
                self.put(0x2b, [hx, hy - 4.], angle, -1., 0., 0);
            }
            4996 => {
                let front = along([x - 7. * dir, y - 12.], dir * w.arms[1] + 90., 6.);
                self.put(0xe7, front, 0., 1., 0., 0);
                if !m.punching {
                    let back = along([x + 8. * dir, y - 12.], dir * w.arms[0] + 90., 6.);
                    self.put(0xe7, back, 0., 1., 0., 0);
                }
            }
            _ => {}
        }
        if w.worn[SHOES] == 5012 && !m.ghost {
            for side in [-9., 9.] {
                let at = [x + side + self.rand.float(-4., 4.), y + self.rand.float(-2., 2.)];
                self.put(0xe7, at, 0., 1., 0., 0);
            }
        }
        if matches!(w.worn[SHOES], 1758 | 4152) && holds(RollingSolid, m) {
            let angle = behind(w) + self.rand.float(-20., 20.);
            self.put(0x2b, [x - 15. * dir, y - 7.], angle, vx.abs() * 0.1, 0., 0);
        }
        if w.worn[SHOES] == 3696 && self.rand.int(0, 3) != 0 {
            let at = [x + self.rand.float(-16., 16.), y + self.rand.float(-7., -1.)];
            let speed = self.rand.float(0., 10.);
            self.put(0x57, at, 270., speed, 0., 0);
        }
        // The burning crowns: kind, item colour, height, how far forward.
        let crown = match w.worn[HAT] {
            4820 => Some((0xe7, 0., 0., 0.)),
            7102 => Some((0x102, 0., 0., 0.)),
            8496 => Some((0x102, 0., -5., 0.)),
            id @ (8006 | 8008 | 8010 | 8012) => Some((0x112, f32::from(id), 0., 5. * dir)),
            _ => None,
        };
        if let Some((kind, item, up, ahead)) = crown {
            for (from, to, top) in [(-13., -5., -36.), (-4., 0., -38.)] {
                let step = if from == -4. { 8. } else { 16. };
                for add in [0., step] {
                    let at =
                        [x + ahead + add + self.rand.float(from, to), y + up + self.rand.float(top, top + 4.)];
                    self.put(kind, at, 0., 1., item, 0);
                }
            }
        }
        // Streaks along the way the wearer moves.
        if holds(MovingSolid, m) {
            let mut streak = |on: bool, kind: i32, low: f32, high: f32| {
                if on {
                    let at = [x + self.rand.float(-10., 10.), y + self.rand.float(low, high)];
                    self.put(kind, at, vy.atan2(vx).to_degrees(), vx.hypot(vy) / 200., 0., 0);
                }
            };
            streak(w.worn[CHEST] == 4988, 0xec, -30., 0.);
            streak(w.worn[HAT] == 6782, 0x101, -45., -22.5);
        }
        if w.worn[CHEST] == 2420 && self.chance(2) {
            self.put(0x7e, [x, y - w.size[1] * 0.5], 0., 0., 0., w.net_id);
        }
        if w.worn[BACK] == 3512 && m.dancing {
            self.lightning(w, 0., 360.); // 5.43
        }
    }

    fn slow(&mut self, w: &Wearer) {
        let ([x, y], dir, m) = (w.feet, w.dir(), w.motion);
        let [vx, vy] = m.velocity;
        // `NoodleBowlHatRenderObject::AddClothingParticles`, 5.43 1407dadc0: the soup smells good
        // once its wearer has stood for two seconds.
        if w.worn[HAT] == 11132 && self.idle > 2. && !m.ghost {
            let side = self.rand.float(-16., 16.);
            self.put(0x186, [x + side, y - 45.], 0., 0., 0., w.net_id);
        }
        match w.worn[HAND] {
            1804 => {
                let along_bolt = self.rand.float(-16., 16.);
                let at = self.near(w.hand(along_bolt), 3.);
                let angle = self.rand.float(0., 360.);
                self.put(0x35, at, angle, 0., 0., 0);
            }
            3214 => {
                let at = self.near(w.hand(9.), 6.);
                self.put(0x3b, at, 0., 0., 0., 0);
            }
            _ => {}
        }
        if w.worn[BACK] == 3512 && !m.dancing {
            self.lightning(w, 80., 100.);
        }
        if w.worn[SHOES] == 2574 && holds(RollingSolid, m) {
            let at = [x + self.rand.float(-15., 15.), y - 12.];
            let angle = self.rand.float(-20., 20.) + (270. - vx * 0.1).clamp(181., 359.);
            self.put(0x82, at, angle, vx.abs() * 0.1, 0., 0);
        }
        if w.worn[SHOES] == 1954 && holds(Moving, m) {
            for ahead in [-8., 5.] {
                if self.chance(2) {
                    let speed = vx.hypot(vy) / 10.;
                    self.put(0x50, [x + ahead * dir, y], vy.atan2(vx).to_degrees(), speed, 0., 0);
                }
            }
        }
        // GrowBeats Headphones, 5.43 only.
        if w.worn[FACE] == 602 && m.dancing {
            let ahead = if self.chance(2) { -4. } else { 17. };
            self.put(0x16, [x + ahead * dir, y - 23.], f32::from(u8::from(m.left)), 0., 0., 0);
        }
        if let Some(pet) = w.pet {
            for &(slot, item, kind) in PET_SPARKS {
                if w.worn[slot] == item {
                    let at = self.near(pet, 10.);
                    self.put(kind, at, 0., 1., 0., 0);
                }
            }
        }
    }

    fn lightning(&mut self, w: &Wearer, from: f32, to: f32) {
        let at = [w.feet[0] + self.rand.float(-10., 10.), w.feet[1] + self.rand.float(-15., 0.)];
        let angle = self.rand.float(from, to);
        self.put(0x35, at, angle, 0., 0., 0);
    }
    /// A bubble left behind something that moves sideways faster than 20.
    fn bubble(&mut self, at: [f32; 2], speed: f32) {
        if speed.abs() > 20. {
            let side = -12. * speed.signum() + self.rand.float(-10., 10.);
            let at = [at[0] + side, at[1] + self.rand.float(-10., 10.)];
            self.put(8, at, if speed > 0. { 180. } else { 0. }, 1., 0., 0);
        }
    }
}

fn behind(w: &Wearer) -> f32 {
    if w.motion.left { 0. } else { 180. }
}
fn holds(when: When, m: Motion) -> bool {
    let rolling = m.velocity[0] != 0.;
    let moving = rolling || m.velocity[1] != 0.;
    match when {
        Always => true,
        Solid => !m.ghost,
        Moving => moving,
        MovingSolid => moving && !m.ghost,
        Rolling => rolling,
        RollingSolid => rolling && !m.ghost,
        Walking => rolling && m.on_ground,
    }
}

/// Kinds `Sparks` moves and draws.
pub const KINDS: [i32; 25] = [
    6, 0x20, 0x3a, 0x50, 0x62, 0x71, 0x74, 0x7e, 0x82, 0x98, 0xdf, 0xe7, 0xec, 0x100, 0x101, 0x102, 0x110,
    0x112, 0x11a, 0x125, 0x126, 0x127, 0x128, 0x14c, 0x174,
];
const MAX_SPARKS: usize = 512;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Spark {
    kind: i32,
    at: [f32; 2],
    vel: [f32; 2],
    angle: f32,
    value: f32,
    value2: f32,
    life: f32,
    start: [f32; 2],
    frame: i32,
    hit: i32,
}
/// The clothing particles of everybody in the world, of the kinds only clothes give off.
#[derive(Clone, Debug, Default)]
pub struct Sparks {
    list: Vec<Spark>,
    rand: Rand,
}
impl Sparks {
    #[cfg(test)]
    fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    /// The kind and the place of each.
    pub fn alive(&self) -> impl Iterator<Item = (i32, [f32; 2])> {
        self.list.iter().map(|s| (s.kind, s.at))
    }

    /// Adds a particle. False when its kind lives elsewhere.
    pub fn spawn(&mut self, s: Spawn) -> bool {
        let Add { angle, value, value2, .. } = s.add;
        if !KINDS.contains(&s.kind) || ![s.at[0], s.at[1], angle, value, value2].iter().all(|v| v.is_finite()) {
            return false;
        }
        // Splashes of mud and juice come from one call in four.
        let (drop, reach) = match s.kind {
            0x126 => (0x125, 8.),
            0x128 => (0x127, 8.),
            0x174 => (0x125, 1.),
            _ => {
                self.add(s);
                return true;
            }
        };
        if self.rand.int(0, 4) == 0 {
            let at = [s.at[0] + self.rand.float(-reach, reach), s.at[1] + self.rand.float(-reach, reach)];
            let angle = (angle + self.rand.float(-80., 80.)).rem_euclid(360.);
            self.add(Spawn { kind: drop, at, add: Add { angle, ..Add::default() } });
        }
        true
    }

    fn add(&mut self, s: Spawn) {
        if self.list.len() >= MAX_SPARKS {
            return;
        }
        let Add { angle, value, value2, hit } = s.add;
        let rand = &mut self.rand;
        let mut p =
            Spark { kind: s.kind, at: s.at, vel: [0.; 2], angle, value: 1., value2: 0., life: 1., start: s.at, frame: 0, hit };
        let thrown = |degrees: f32, speed: f32| along([0.; 2], degrees, speed);
        match s.kind {
            6 => (p.value2, p.life) = (0.1, 0.3),
            0x20 | 0x62 => {
                p.vel = [0., -20.];
                p.frame = rand.int(0, 2);
                (p.value, p.value2) = (rand.float(0.9, 1.5), rand.float(0.3, 0.6));
            }
            0xe7 | 0x102 | 0x110 | 0x112 => {
                p.vel = [0., -20.];
                p.frame = rand.int(0, 2);
                (p.value, p.value2) = (rand.float(0.54, 0.9), rand.float(0.15, 0.3));
                p.life = 0.75;
                if s.kind == 0x112 {
                    p.hit = value2 as i32;
                }
            }
            0x3a => {
                p.vel = thrown(angle + rand.float(-5., 5.), 30.);
                (p.angle, p.value, p.value2) = (0., 2.5, 1.);
            }
            0x100 => {
                p.vel = thrown(angle + rand.float(-5., 5.), 20.);
                (p.angle, p.value, p.value2) = (0., rand.float(0.5, 0.8), 1.);
            }
            0x50 => {
                p.vel = if value == 0. { [rand.float(-30., 30.), 40.] } else { thrown(angle, value) };
                (p.angle, p.value2, p.life) = (rand.float(0., 360.), 0.25, 0.5);
            }
            0x71 => {
                p.vel = thrown(angle, value);
                (p.angle, p.value) = (rand.float(0., 360.), 2.);
            }
            0x74 => {
                p.vel = [0., 10.];
                (p.angle, p.value, p.value2, p.life) = (rand.float(0., 360.), 60., 1., 2.);
            }
            0x7e => {
                (p.angle, p.value2) = (rand.float(0., 360.), rand.float(1., 1.5));
                p.frame = rand.int(0, 4);
            }
            0x82 => {
                p.vel = thrown(angle, value);
                p.vel[1] -= 50.;
                (p.angle, p.value, p.value2) = (rand.float(0., 360.), rand.float(-720., 720.), 0.3);
            }
            0x98 => {
                p.vel = thrown(angle, 10.);
                (p.angle, p.life) = (rand.float(0., 360.), 2.);
                p.frame = rand.int(0, 8);
            }
            0xdf => (p.angle, p.value, p.life) = (rand.float(0., 360.), 0.01, 0.5),
            0xec | 0x101 => {
                p.at = along(s.at, angle, -10.);
                (p.value2, p.life) = (value, 0.5);
            }
            0x11a => {
                p.vel = thrown(angle, 12.);
                p.vel = [p.vel[0] + rand.float(-1.5, 1.5), p.vel[1] + rand.float(-4.5, -2.5)];
                if value2 != 0. {
                    p.vel[0] = -p.vel[0];
                }
                p.frame = value as i32;
                (p.angle, p.life) = (rand.float(0., 360.), if value == 0. { 2.5 } else { 1.75 });
            }
            0x14c => (p.angle, p.value, p.life) = (rand.float(0., 360.), 1., 2.),
            // Drops of water, mud and juice.
            _ => p.vel = thrown(angle, 60.),
        }
        self.list.push(p);
    }

    /// `player` gives the middle of a player by net ID.
    pub fn tick(&mut self, dt: f32, player: impl Fn(i32) -> Option<[f32; 2]>) {
        let dt = if dt.is_finite() { dt.clamp(0., 0.25) } else { 0. };
        let rand = &mut self.rand;
        rand.next(); // so that a flicker changes from frame to frame
        for p in &mut self.list {
            p.life -= dt;
            p.at = [p.at[0] + p.vel[0] * dt, p.at[1] + p.vel[1] * dt];
            match p.kind {
                6 => {
                    p.value2 += 5. * dt;
                    if p.life < 0.09 {
                        p.value -= 5. * dt;
                    }
                }
                0x20 | 0x62 => (p.value, p.value2) = (p.value - dt, p.value2 + dt),
                0xe7 | 0x102 | 0x110 | 0x112 => {
                    (p.value, p.value2) = ((p.value - dt / 0.75).max(0.), p.value2 + dt / 0.75);
                }
                0x3a | 0x100 => {
                    p.value -= if p.kind == 0x3a { 3. * dt } else { dt };
                    p.value2 -= 1.5 * dt;
                    if p.value <= 0. || p.value2 <= 0. {
                        p.life = 0.;
                    }
                }
                0x50 => {
                    p.angle += 360. * dt;
                    (p.value, p.value2) = (p.value - 2. * dt, p.value2 - 0.5 * dt);
                }
                0x71 => {
                    p.angle -= 720. * dt;
                    p.value = rand.float(0., p.life.max(0.) * 2.);
                }
                0x74 => {
                    p.angle += p.value * dt;
                    p.value += 360. * dt;
                    p.value2 -= 0.5 * dt;
                    p.at[0] = p.start[0] + p.angle.to_radians().cos() * 16. * p.value2;
                    if p.at[1] - p.start[1] > 16. {
                        p.life = 0.;
                    }
                }
                0x7e => {
                    p.value -= dt;
                    match player(p.hit) {
                        Some(at) => p.at = at,
                        None => p.life = 0.,
                    }
                }
                0x82 => {
                    p.vel[1] += 200. * dt;
                    p.angle += p.value * dt;
                    p.value2 -= 0.25 * dt;
                }
                0x98 => {
                    p.angle += 480. * dt;
                    p.value2 = (p.value2 + 1.5 * dt).min(0.5).min(p.life);
                }
                0xdf => {
                    p.angle -= 720. * dt;
                    p.value += if p.life > 0.29 { 3. * dt } else { -3. * dt };
                }
                0xec | 0x101 => p.value -= 2. * dt,
                0x11a => p.angle -= 720. * dt,
                0x14c => {
                    p.angle -= 720. * dt;
                    p.value = if p.life > 0.02 { rand.float(0.01, p.life * 0.5) } else { 0. };
                }
                _ => {
                    p.vel[1] += 120. * dt;
                    p.angle = p.vel[1].atan2(p.vel[0]).to_degrees();
                }
            }
        }
        self.list.retain(|p| p.life > 0. && (p.kind != 0xdf || p.value > 0.));
    }

    /// Some kinds flicker, so drawing uses random numbers too.
    pub fn draw(&self, canvas: &mut Canvas, textures: &HashMap<String, TextureData>, camera: &Camera) {
        let before = canvas.additive;
        let mut rand = self.rand.clone();
        for p in &self.list {
            let look = p.look(&mut rand);
            let Some(texture) = textures.get(look.sheet) else { continue };
            canvas.additive = look.additive;
            let [r, g, b] = look.colour;
            let alpha = (look.alpha.clamp(0., 1.) * 255.) as u8;
            particles::sprite(
                canvas,
                texture,
                camera,
                look.cell,
                look.at,
                look.scale,
                [r, g, b, alpha],
                look.angle,
                look.flipped,
            );
        }
        canvas.additive = before;
    }
}

struct Look {
    sheet: &'static str,
    cell: [u32; 2],
    at: [f32; 2],
    scale: [f32; 2],
    colour: [u8; 3],
    alpha: f32,
    angle: f32,
    additive: bool,
    flipped: bool,
}
impl Spark {
    fn look(&self, rand: &mut Rand) -> Look {
        const SECOND: &str = "game/particles2.rttex";
        const FOURTH: &str = "game/particles4.rttex";
        let (v, v2, life) = (self.value, self.value2, self.life);
        let mut look = Look {
            sheet: "game/particles.rttex",
            cell: [0; 2],
            at: self.at,
            scale: [v; 2],
            colour: [255; 3],
            alpha: 1.,
            angle: self.angle,
            additive: true,
            flipped: false,
        };
        // Hazes come up quickly and fade with their life.
        let haze = |full: f32| if life > full - 0.1 { (full - life) * 5. } else { life / full * 0.5 };
        match self.kind {
            6 => {
                (look.cell, look.scale, look.alpha) = ([15, 0], [v2; 2], v);
                look.additive = false;
            }
            0x20 | 0x62 => {
                look.cell = if self.kind == 0x20 { [5, 2] } else { [11, 5] };
                (look.scale, look.alpha, look.angle) = ([v, v2], haze(1.), 0.);
                look.flipped = self.frame != 0;
            }
            0x3a => (look.cell, look.alpha) = ([0, 4], v2),
            0x50 => (look.cell, look.scale, look.alpha) = ([15, 2], [v2; 2], v),
            0x71 => look.cell = [3, 6],
            0x74 => {
                (look.cell, look.scale, look.alpha) = ([4, 2], [v2; 2], (2.5 - life) * 0.5);
                (look.angle, look.flipped) = (0., true);
            }
            // Its picture was read in 5.43.
            0x7e => {
                look.cell = [12 + self.frame as u32, 6];
                (look.scale, look.alpha) = ([v2; 2], rand.float(0., v.max(0.) * 0.5));
            }
            0x82 => {
                (look.cell, look.scale) = ([2, 2], [v2; 2]);
                (look.additive, look.flipped) = (false, true);
            }
            // The leaf hangs from its point.
            0x98 => {
                (look.cell, look.scale, look.alpha) = ([self.frame as u32 % 4 + 1, 5], [v2; 2], life);
                look.at = along(self.at, self.angle + 90., 16. * v2);
                (look.additive, look.flipped) = (false, self.frame > 3);
            }
            0xdf => look.cell = [1, 1],
            0xe7 | 0x102 | 0x112 => {
                (look.sheet, look.cell) = match (self.kind, self.hit) {
                    (0xe7, _) => (look.sheet, [13, 2]),
                    (0x102, _) => (SECOND, [0, 5]),
                    (_, 8008) => (SECOND, [2, 14]),
                    (_, 8010) => (SECOND, [1, 14]),
                    (_, 8012) => (SECOND, [3, 14]),
                    _ => (SECOND, [0, 14]),
                };
                (look.scale, look.alpha, look.angle) = ([v, v2], haze(0.75) * 0.5, 0.);
                look.colour[1] = rand.int(0xbf, 0x100) as u8;
                // The black horns cannot shine.
                (look.additive, look.flipped) = (look.cell != [0, 14], self.frame != 0);
            }
            0x110 => {
                (look.sheet, look.cell) = (SECOND, [rand.int(5, 7) as u32, 12]);
                (look.scale, look.alpha, look.angle) = ([0.5; 2], haze(0.75), self.frame as f32);
            }
            // Turned half round and mirrored is upside down.
            0xec | 0x101 => {
                let n = rand.int(0, 2) as u32;
                (look.sheet, look.cell) = if self.kind == 0xec { (look.sheet, [n, 12]) } else { (SECOND, [8 + n, 2]) };
                (look.scale, look.alpha) = ([v2, 1.], rand.float(0., v.max(0.)));
                look.flipped = rand.int(0, 2) == 0;
                look.angle += if look.flipped { 180. } else { 0. };
            }
            0x100 => (look.sheet, look.cell, look.alpha) = (SECOND, [7, 2], v2),
            0x11a if self.frame == 0 => {
                (look.sheet, look.cell) = (SECOND, [rand.int(12, 15) as u32, 14]);
                (look.scale, look.alpha) = ([0.05 + 0.6 * (2.5 - life); 2], life * 0.18);
            }
            0x11a => {
                look.cell = if self.frame == 1 { [8, 13] } else { [15, 3] };
                (look.scale, look.alpha, look.additive) = ([0.1; 2], 100. / 255., false);
            }
            0x14c => (look.sheet, look.cell, look.additive) = (FOURTH, [12, 4], false),
            _ => {
                (look.cell, look.scale, look.additive) = ([15, 11], [life; 2], false);
                (look.colour, look.alpha) = match self.kind {
                    0x125 => ([0xe8, 0xe8, 0x32], 0.5 + life * 0.5),
                    0x127 => ([0xed, 0xb1, 0x23], 0.5 + life * 0.5),
                    _ => ([255; 3], life),
                };
            }
        }
        look
    }
}

#[cfg(test)]
#[path = "particles_tests.rs"]
mod tests;
